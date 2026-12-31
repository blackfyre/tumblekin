//! `launch-mechanics`.

use super::*;
use crate::simulation::Refusal;

/// Flat ground at 64, the catapult's hinge 8 cells above it, and walkers in the arm's bucket.
fn loaded(count: usize) -> Simulation {
    let mut level = flat(1024, 512, 64);
    level.catapult = Some((200, 72));
    level.walkers = in_bucket((200, 72), count, 0.5);
    let mut sim = start(&level);
    run(&mut sim, 1);
    sim
}

/// "Group throw", "Recovery on flat ground" and "Handover keeps position". The code that turns
/// a walker into a body checks the way there itself, in every test.
#[test]
fn group_throw_and_recovery() {
    let mut sim = loaded(10);
    let mut touched = [None; 10];
    act(&mut sim, Action::Fire);
    assert!(sim.walkers().iter().all(is_body));
    let mut before: Vec<Walker> = sim.walkers().to_vec();
    for tick in 1..600 {
        run(&mut sim, 1);
        assert_eq!(sim.lost(), 0, "lost a walker in tick {tick}");
        for (old, new) in before.iter().zip(sim.walkers()) {
            let first = &mut touched[new.id as usize];
            if first.is_none() && new.feet.y < 64.5 {
                *first = Some((new.feet.x - 200.0).abs());
            }
            if is_body(old) && !is_body(new) {
                let moved = (new.feet - old.feet).length();
                // One tick at less than 8 cells per second, and the handover itself.
                assert!(
                    moved <= 1.0 + 8.0 / 60.0,
                    "handover moved the feet by {moved}"
                );
                assert_eq!(new.feet.y, 64.0);
            }
        }
        before = sim.walkers().to_vec();
    }
    for (id, distance) in touched.iter().enumerate() {
        assert!(distance.is_some_and(|d| d >= 100.0), "{id}: {distance:?}");
        assert!(!is_body(walker(&sim, id as u32)), "{id} did not get up");
    }
}

#[test]
fn catapult_winds_itself_again() {
    let mut sim = loaded(0);
    assert_eq!(sim.catapult().map(|c| c.tension()), Some(1.0));
    act(&mut sim, Action::Fire);
    let refused = step(&mut sim, &[Action::Fire]).refused;
    assert_eq!(refused, vec![(0, Refusal::NotReady)]);
    run(&mut sim, 54); // the arm has bounced off the crossbar and is back at it
    assert!(sim.catapult_angle() > 0.95, "{}", sim.catapult_angle());
    assert_eq!(sim.catapult().map(|c| c.tension()), Some(0.0));
    run(&mut sim, 300);
    assert!(sim.catapult_angle() < 0.02, "{}", sim.catapult_angle());
    assert_eq!(sim.catapult().map(|c| c.tension()), Some(1.0));
    act(&mut sim, Action::Fire);
}

/// "Swing and bounce".
#[test]
fn arm_stops_at_the_crossbar_and_bounces() {
    let mut sim = loaded(10);
    let angle = |sim: &Simulation| sim.catapult_angle() * crate::catapult::RAISED;
    act(&mut sim, Action::Fire);
    let mut hit = None;
    let (mut before, mut lowest, mut ready) = (angle(&sim), f32::MAX, 0);
    for tick in 1..300u32 {
        run(&mut sim, 1);
        let now = sim.catapult().unwrap();
        let exact = now.angle(&sim.world);
        assert!(exact <= 1.16, "tick {tick}: {exact}");
        if hit.is_none() && exact > 1.13 {
            hit = Some(tick + 1); // the shot was fired in the tick before the first of these
        }
        if let Some(hit) = hit {
            if tick < hit + 14 {
                lowest = lowest.min(exact);
            }
            if tick + 1 == hit + 28 {
                assert!((exact - 1.15).abs() <= 0.01, "{exact}");
            }
        } else {
            assert!(exact > before, "tick {tick}: the arm pauses at {exact}");
        }
        before = exact;
        if ready == 0 && now.is_ready() {
            ready = tick + 1;
        }
    }
    let hit = hit.expect("the arm reaches the crossbar");
    println!("hit after {hit} ticks, back to {lowest}, ready after {ready}");
    assert!((25..=35).contains(&hit), "{hit}");
    assert!((0.08..=0.14).contains(&(1.15 - lowest)), "{lowest}");
    assert!((1..=210).contains(&ready), "{ready}");
}

/// "Paused in the bounce": the count since the hit belongs to the state.
#[test]
fn pause_in_the_bounce_changes_nothing() {
    let mut level = flat(1024, 512, 64);
    level.catapult = Some((200, 72));
    level.walkers = in_bucket((200, 72), 10, 0.5);
    let mut sims = [1, 4].map(|threads| Simulation::new(&level, 0, threads));
    for tick in 0..300 {
        let actions = if tick == 1 {
            vec![Action::Fire]
        } else {
            vec![]
        };
        for sim in &mut sims {
            step(sim, &actions);
        }
        if tick == 36 {
            // The pause: the game draws and asks, and simulates nothing.
            let looks: Vec<u64> = (0..100).map(|_| sims[1].hash()).collect();
            assert!(looks.iter().all(|hash| *hash == sims[1].hash()));
            // The hash covers the count of the bounce, so the comparison below does as well.
            for sim in &mut sims {
                let before = sim.hash();
                let struck = |sim: &mut Simulation, by: i32| {
                    let count = sim.catapult.as_mut().unwrap().struck();
                    assert!(*count > 0, "the arm has not hit the crossbar yet");
                    *count = count.strict_add_signed(by);
                };
                struck(sim, 1);
                assert_ne!(sim.hash(), before);
                struck(sim, -1);
                assert_eq!(sim.hash(), before);
            }
        }
        assert_eq!(sims[0].hash(), sims[1].hash(), "tick {tick}");
    }
}

/// Walkers get onto the arm by walking, and wait before it while it is raised.
#[test]
fn walkers_step_onto_the_resting_arm_only() {
    let mut level = flat(512, 256, 64);
    level.ground.push((80..140, 64..74, Earth)); // a ledge beside the arm's end
    level.catapult = Some((200, 72));
    level.walkers = vec![Vector::new(100.0, 74.0)];
    let mut sim = start(&level);
    run(&mut sim, 150);
    let feet = walker(&sim, 0).feet;
    assert!(feet.x > 144.0 && feet.y == 74.0, "at {feet}");
    act(&mut sim, Action::Fire);
    assert!(is_body(walker(&sim, 0)));

    let mut sim = start(&level);
    act(&mut sim, Action::Fire);
    run(&mut sim, 80);
    let feet = walker(&sim, 0).feet;
    assert!(feet.x < 140.0 && feet.y == 74.0, "at {feet}");
}

/// "No passage through ground", in both directions and with different phases of the substep.
/// The hit kills the walker, so the test also looks at where it was lost.
#[test]
fn no_passage_through_ground() {
    for at in [128usize, 129, 131] {
        for phase in 0..8 {
            for down in [false, true] {
                let mut level = Level::empty("wall", 256, 256);
                let wall = at..at + 4;
                let back = 40.0 + phase as f32 * 0.27;
                let edge = at as f32;
                let (feet, velocity) = if down {
                    level.ground = vec![(0..256, wall, Earth)];
                    let feet = Vector::new(128.0, edge + 4.0 + back);
                    (feet, Vector::new(0.0, -960.0))
                } else {
                    level.ground = vec![(wall, 0..256, Earth)];
                    (Vector::new(edge - back, 200.0), Vector::new(960.0, 0.0))
                };
                level.walkers = vec![feet];
                let mut sim = start(&level);
                sim.throw(0, velocity);
                for report in run(&mut sim, 60) {
                    for loss in report.lost {
                        let p = loss.feet;
                        let passed = if down { p.y < edge } else { p.x > edge + 4.0 };
                        assert!(!passed, "passed to {p}");
                        assert_eq!(loss.cause, crate::Cause::Impact);
                    }
                }
                assert_eq!(sim.lost(), 1);
            }
        }
    }
}

/// "Thrown walkers are physics bodies": they collide with crates and liquid.
#[test]
fn thrown_walker_meets_crates_and_liquid() {
    let mut level = flat(512, 256, 64);
    level.walkers = vec![Vector::new(200.0, 80.0)];
    let mut sim = start(&level);
    sim.add_crate(Vector::new(300.0, 84.0), 40.0, 2.0);
    sim.throw(0, Vector::new(190.0, 0.0));
    let from = crate_middle(&sim, 0).x;
    for _ in 0..90 {
        run(&mut sim, 1);
        assert!(walker(&sim, 0).feet.x < crate_middle(&sim, 0).x);
    }
    assert!(
        crate_middle(&sim, 0).x > from,
        "the walker did not push the crate"
    );

    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(160.0, 150.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    sim.throw(0, Vector::new(0.0, -400.0));
    run(&mut sim, 15);
    let State::Body { body, .. } = walker(&sim, 0).state else {
        panic!("not a body any more");
    };
    let speed = sim.world.bodies[body].linvel().length();
    assert!(speed <= 200.0, "still {speed} cells per second");
}

#[test]
fn recovery_in_a_crater() {
    let mut level = flat(256, 256, 128);
    level.walkers = (0..10)
        .map(|i| Vector::new(104.0 + 5.0 * i as f32, 140.0))
        .collect();
    let mut sim = start(&level);
    let carve = Action::Carve {
        x: 128,
        y: 128,
        radius: 32,
    };
    for i in 0..10 {
        sim.throw(i, Vector::ZERO);
    }
    act(&mut sim, carve);
    run(&mut sim, 600);
    let lying = sim.walkers().iter().filter(|w| is_body(w)).count();
    assert_eq!((lying, sim.lost()), (0, 0));
}

/// "Alone and in a group" and "Landing far below": walkers alone and in groups, at several places
/// in the bucket, over flat ground and over ground that lies 100 cells lower.
#[test]
fn every_load_flies_alike() {
    for (count, places) in [(1, 28), (5, 7), (10, 7), (20, 7)] {
        let (mut nearest, mut farthest) = (f32::MAX, 0f32);
        for (place, drop) in (0..places).flat_map(|place| [(place, 0), (place, 100)]) {
            let mut level = flat(1024, 512, 64);
            level.ground.push((0..230, 0..64 + drop, Earth));
            level.catapult = Some((200, 72 + drop as i32));
            let shift = place as f32 / places as f32;
            level.walkers = in_bucket((200, 72 + drop as i32), count, shift);
            let mut sim = start(&level);
            run(&mut sim, 1);
            act(&mut sim, Action::Fire);
            let mut landed = vec![None; count];
            for _ in 0..240 {
                run(&mut sim, 1);
                for walker in sim.walkers() {
                    let first = &mut landed[walker.id as usize];
                    if first.is_none() && walker.feet.y < 64.5 {
                        *first = Some((walker.feet.x - 200.0).abs());
                    }
                }
            }
            let case = format!("{count} walkers, shifted by {shift}, ground {drop} lower");
            if drop > 0 {
                assert_eq!(sim.lost(), count as u32, "{case}");
                continue;
            }
            assert_eq!(sim.lost(), 0, "{case}");
            for distance in landed {
                let distance = distance.unwrap_or_else(|| panic!("{case}: not down"));
                assert!((120.0..=215.0).contains(&distance), "{case}: {distance}");
                (nearest, farthest) = (nearest.min(distance), farthest.max(distance));
            }
        }
        println!("{count} walkers land {nearest:.0} to {farthest:.0} cells from the hinge");
    }
}

/// "Crate below the raised arm": it would stop the arm for good.
#[test]
fn no_crate_near_the_moving_arm() {
    let mut sim = loaded(0);
    let place = |x, y| Action::Crate {
        kind: crate::CrateKind::Heavy,
        x,
        y,
    };
    act(&mut sim, Action::Fire);
    run(&mut sim, 30);
    for (x, y) in [(140, 70), (180, 70), (205, 70), (150, 300)] {
        let refused = step(&mut sim, &[place(x, y)]).refused;
        assert_eq!(refused, vec![(0, Refusal::NotFree)], "at {x}, {y}");
    }
    act(&mut sim, place(210, 70)); // beside the arm's columns
    run(&mut sim, 200);
    assert!(sim.catapult().is_some_and(|c| c.is_ready()));
    act(&mut sim, place(150, 300)); // above the resting arm
}

/// "Crate that falls below the arm": placed above the resting arm, it lands below the raised one.
/// The arm breaks it, and the catapult becomes ready again.
#[test]
fn falling_crate_does_not_stop_the_catapult() {
    let mut broken = 0;
    for kind in [crate::CrateKind::Light, crate::CrateKind::Heavy] {
        for x in [140, 150, 170, 190, 206] {
            for wait in [10, 30, 50] {
                let mut sim = loaded(0);
                act(&mut sim, Action::Crate { kind, x, y: 260 });
                run(&mut sim, wait);
                act(&mut sim, Action::Fire);
                let reports = run(&mut sim, 600);
                let ready = sim.catapult().is_some_and(|c| c.is_ready());
                assert!(ready, "{kind:?} at {x}, fired after {wait}");
                let parts = reports.iter().map(|r| r.broken.len()).sum::<usize>();
                assert_eq!(parts + sim.crates().len(), 1);
                broken += parts;
            }
        }
    }
    assert!(broken >= 6, "{broken}");
    // A stack that falls together.
    let mut sim = loaded(0);
    for k in 0..12 {
        let x = [142, 155, 168, 181][k % 4];
        let y = 180 + 14 * (k / 4) as i32;
        let kind = crate::CrateKind::Heavy;
        act(&mut sim, Action::Crate { kind, x, y });
    }
    act(&mut sim, Action::Fire);
    run(&mut sim, 1800);
    assert!(sim.catapult().is_some_and(|c| c.is_ready()));
}

/// "Water below the arm": the player pours until the sandbox's pool overflows, and the water
/// carries the arm. The winch pulls harder.
#[test]
fn poured_water_does_not_stop_the_catapult() {
    let mut sim = Simulation::new(&Level::sandbox(), 0, THREADS);
    for k in 0..900 {
        let x = 565 + k % 5 * 12;
        step(&mut sim, &[Action::Pour { x, y: 260 }]);
    }
    for shot in 0..2 {
        while !sim.catapult().is_some_and(|c| c.is_ready()) {
            run(&mut sim, 1);
        }
        act(&mut sim, Action::Fire);
        let mut ticks = 0;
        while !sim.catapult().is_some_and(|c| c.is_ready()) {
            run(&mut sim, 1);
            ticks += 1;
            assert!(ticks < 1500, "shot {shot}: {}", sim.catapult_angle());
        }
    }
}

/// Fires, and returns the ticks until the catapult is ready again. Near the arm nobody is lost for
/// another reason than tiring.
fn shoot(sim: &mut Simulation, most: u32) -> u32 {
    act(sim, Action::Fire);
    let hinge = sim.catapult().unwrap().pivot();
    let mut ticks = 0;
    while !sim.catapult().is_some_and(|c| c.is_ready()) {
        for loss in step(sim, &[]).lost {
            let away = hinge - loss.feet;
            let near = (-10.0..90.0).contains(&away.x) && away.y > -12.0;
            assert!(!near || loss.cause == crate::Cause::Tired, "{loss:?}");
        }
        ticks += 1;
        assert!(ticks < most, "stays at {}", sim.catapult_angle());
    }
    ticks
}

/// "Walkers afloat below the arm": the third review's session that held the arm for good. Water
/// fills the sandbox round the catapult, and a crowd floats in it.
#[test]
fn floating_walkers_do_not_stop_the_catapult() {
    let mut r = 8u64.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut random = move |below: u32| {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        (r % u64::from(below)) as i32
    };
    let mut sim = Simulation::new(&Level::sandbox(), 0, THREADS);
    let walkers = 30 + random(50);
    for k in 0..220 + random(200) {
        let (x, y) = (440 + random(90), 260 + random(60));
        let mut actions = vec![Action::Pour { x, y }];
        if k % 6 == 0 && k / 6 < walkers {
            actions.push(Action::Spawn);
        }
        step(&mut sim, &actions);
    }
    run(&mut sim, 900);
    for _ in 0..8 {
        shoot(&mut sim, 1500);
        run(&mut sim, 60 + random(240) as u32);
    }
}

/// "Walkers afloat below the arm": one that floats up below the resting arm comes to the surface.
#[test]
fn resting_arm_holds_nobody_under_water() {
    let mut level = flat(512, 256, 64);
    level.ground.push((90..100, 64..140, Rock));
    level.ground.push((240..250, 64..140, Rock));
    level.liquid = lattice(Vector::new(100.0, 64.0), 70, 20);
    level.catapult = Some((200, 88));
    level.liquid.retain(|p| (p.y - 88.0).abs() > 6.0);
    level.walkers = [150.0, 165.0, 180.0].map(|x| Vector::new(x, 66.0)).to_vec();
    let mut sim = start(&level);
    for tick in 0..600 {
        run(&mut sim, 1);
        for walker in sim.walkers() {
            assert!(walker.under < 100, "in tick {tick}: {walker:?}");
        }
    }
    for walker in sim.walkers() {
        let middle = sim.walker_pose(walker).translation;
        assert!(middle.y > 88.0, "still below the arm: {walker:?}");
    }
    // The arm has passed them, and it throws whoever lies on it.
    for _ in 0..3 {
        shoot(&mut sim, 1500);
    }
}

/// A crate that the arm moves aside or that lies on it stays whole.
#[test]
fn arm_breaks_only_what_stops_it() {
    let mut sim = loaded(0);
    let place = |x, y| Action::Crate {
        kind: crate::CrateKind::Light,
        x,
        y,
    };
    act(&mut sim, place(150, 90));
    act(&mut sim, place(212, 71));
    run(&mut sim, 60);
    for _ in 0..3 {
        act(&mut sim, Action::Fire);
        let reports = run(&mut sim, 300);
        assert!(reports.iter().all(|r| r.broken.is_empty()));
        assert!(sim.catapult().is_some_and(|c| c.is_ready()));
    }
    assert_eq!(sim.crates().len(), 2);
}

/// A walker that has passed the arm and is clear of it lands on it like any other.
#[test]
fn arm_carries_a_walker_that_passed_it_before() {
    let mut sim = loaded(0);
    sim.add_walker(Vector::new(150.0, 64.0));
    sim.throw(0, Vector::ZERO);
    run(&mut sim, 1);
    let State::Body { body, passes, .. } = sim.walkers[0].state else {
        panic!("not a body");
    };
    assert!(passes);
    let above = Pose::from_translation(Vector::new(150.0, 100.0));
    sim.world.bodies[body].set_position(above, true);
    for _ in 0..120 {
        run(&mut sim, 1);
        let feet = walker(&sim, 0).feet;
        assert!(feet.y > 73.0, "fell through the arm to {feet}");
    }
}

/// Of two crates that touch the stopped arm, only the one below it breaks.
#[test]
fn crate_on_the_arm_stays_whole() {
    let mut sim = loaded(0);
    act(&mut sim, Action::Fire);
    run(&mut sim, 70);
    sim.add_crate(Vector::new(150.0, 70.0), 12.0, 3.0);
    let mut broken = vec![];
    for tick in 0..900 {
        broken.extend(step(&mut sim, &[]).broken);
        // The upper crate comes when the lower one has stopped the arm.
        if tick == 40 {
            let arm = sim.catapult().unwrap().arm;
            let above = Vector::new(6.0, 9.0);
            let above = sim.world.bodies[arm].position().transform_point(above);
            sim.add_crate(above, 12.0, 0.3);
        }
    }
    assert_eq!(broken.len(), 1);
    assert_eq!((broken[0].density, sim.crates().len()), (3.0, 1));
    assert!(sim.catapult().is_some_and(|c| c.is_ready()));
}

/// The arm breaks a crate, and in the same tick a walker below that crate looks for what lies on
/// it. The physics world still names the contact with the crate then.
#[test]
fn crate_breaks_on_a_walker() {
    let mut level = flat(1024, 512, 64);
    // The walker lies in a hollow below the crate, so that it cannot crawl out.
    level
        .ground
        .push((180..192, 59..64, crate::Material::Empty));
    level.catapult = Some((200, 72));
    let mut sim = start(&level);
    act(&mut sim, Action::Fire);
    run(&mut sim, 70);
    sim.add_walker(Vector::new(186.0, 64.0));
    lay_down(&mut sim, Vector::new(186.0, 62.0));
    sim.add_crate(Vector::new(186.0, 72.0), 12.0, 3.0);
    let State::Body { body, .. } = sim.walkers[0].state else {
        panic!("not a body");
    };
    for _ in 0..900 {
        let lies_on_it = !sim.loads(body).is_empty();
        let crawls = matches!(
            sim.walkers[0].state,
            State::Body {
                pushed: Some(_),
                ..
            }
        );
        if !step(&mut sim, &[]).broken.is_empty() {
            assert!(lies_on_it && crawls);
            assert!(sim.loads(body).is_empty());
            return;
        }
    }
    panic!("the crate is whole");
}

/// "Below the arm": a walker that lands under the returning arm gets up and walks out.
#[test]
fn walks_out_from_under_the_arm() {
    for wait in [40, 80, 120, 160] {
        for x in [140.0, 170.0] {
            let mut sim = loaded(0);
            act(&mut sim, Action::Fire);
            run(&mut sim, wait);
            sim.add_walker(Vector::new(x, 66.0));
            sim.throw(0, Vector::ZERO);
            run(&mut sim, 600);
            let walker = walker(&sim, 0);
            assert!(!is_body(walker), "after {wait}, from {x}: {walker:?}");
            assert!(walker.feet.x > 206.0, "after {wait}, from {x}: {walker:?}");
            assert!(sim.catapult().is_some_and(|c| c.is_ready()));
        }
    }
}

/// Lays a walker down as a body with its middle here.
fn lay_down(sim: &mut Simulation, middle: Vector) {
    sim.throw(0, Vector::ZERO);
    let State::Body { body, .. } = sim.walkers[0].state else {
        panic!("not a body");
    };
    let lying = Pose::new(middle, std::f32::consts::FRAC_PI_2);
    sim.world.bodies[body].set_position(lying, true);
}

/// The state hash covers everything that decides how a lying walker goes on.
#[test]
fn hash_covers_a_lying_walker() {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(100.0, 64.0)];
    let mut sim = start(&level);
    sim.throw(0, Vector::ZERO);
    let State::Body { body, .. } = sim.walkers[0].state else {
        panic!("not a body");
    };
    let hashes = [
        (0, false, None, false),
        (1, false, None, false),
        (0, true, None, false),
        (0, false, Some(0.0), false),
        (0, false, Some(9.0), false),
        (0, false, None, true),
    ]
    .map(|(calm, afloat, pushed, passes)| {
        sim.walkers[0].state = State::Body {
            body,
            calm,
            afloat,
            pushed,
            passes,
        };
        sim.hash()
    });
    for (i, one) in hashes.iter().enumerate() {
        assert!(!hashes[..i].contains(one), "{i}");
    }
    // Below a crate it slides without friction.
    let before = sim.hash();
    sim.set_slippery(body, true);
    assert_ne!(sim.hash(), before);
    sim.set_slippery(body, false);
    assert_eq!(sim.hash(), before);
}

/// "Lying across a gap" and "No room to get up".
#[test]
fn gets_up_wherever_it_lies() {
    for width in 4..=8 {
        for off in [0.0, 0.5, 1.0] {
            let mut level = flat(256, 256, 100);
            level
                .ground
                .push((100..100 + width, 40..100, crate::Material::Empty));
            let middle = Vector::new(100.0 + width as f32 / 2.0 + off, 103.0);
            level.walkers = vec![middle];
            let mut sim = start(&level);
            lay_down(&mut sim, middle);
            run(&mut sim, 200);
            assert!(!is_body(walker(&sim, 0)), "width {width}, off {off}");
        }
    }
    // A tunnel 8 cells high, open at one end.
    let mut level = flat(256, 256, 64);
    level.ground.push((0..10, 64..90, Earth)); // it stays in the level
    level.ground.push((60..256, 72..90, Earth));
    level.ground.push((160..256, 64..90, Earth));
    level.walkers = vec![Vector::new(120.0, 64.0)];
    let mut sim = start(&level);
    lay_down(&mut sim, Vector::new(120.0, 67.0));
    run(&mut sim, 1800);
    let walker = walker(&sim, 0);
    assert!(!is_body(walker) && walker.feet.x < 60.0, "{walker:?}");
}

/// "Low step before the way out": a lying walker slides below the low end of a bridge. The wall
/// that stops it there is lower than its middle or above it.
#[test]
fn crawls_back_from_a_low_step() {
    let mut lying = vec![];
    for speed in [80.0, 104.0, 128.0, 152.0, 176.0, 212.0] {
        let mut level = flat(512, 256, 64);
        level.ground.push((0..6, 64..140, Rock));
        level.ground.push((506..512, 64..140, Rock));
        level.walkers = vec![Vector::new(200.0, 64.0)];
        let mut sim = start(&level);
        run(&mut sim, 2);
        let skill = crate::Skill::Bridge;
        act(&mut sim, Action::Assign { walker: 0, skill });
        run(&mut sim, 700);
        for k in 0..6 {
            sim.add_walker(Vector::new(270.0 + 5.0 * k as f32, 64.0));
            let last = sim.walkers.len() - 1;
            sim.walkers[last].facing = crate::Facing::Left;
            sim.throw(last, Vector::new(-speed, 0.0));
        }
        run(&mut sim, 1800);
        let down = sim.walkers().iter().filter(|w| is_body(w));
        lying.extend(down.map(|w| (speed, w.feet)));
    }
    assert!(lying.is_empty(), "{} lie: {lying:?}", lying.len());
}

/// Ten shots onto ground full of shafts leave nobody lying.
#[test]
fn shots_onto_shafts() {
    for shift in [0, 5] {
        let mut level = flat(1024, 512, 64);
        level.ground.push((0..1024, 0..8, Rock));
        for k in 0..40 {
            let x = 300 + 18 * k + shift;
            level
                .ground
                .push((x..x + 8, 30..64, crate::Material::Empty));
        }
        level.catapult = Some((200, 72));
        level.walkers = in_bucket((200, 72), 10, 0.5);
        let mut sim = start(&level);
        run(&mut sim, 1);
        act(&mut sim, Action::Fire);
        run(&mut sim, 1200);
        let lying = sim.walkers().iter().filter(|w| is_body(w)).count();
        assert_eq!(lying, 0, "shift {shift}");
    }
}

/// Water round the arm, between two walls. A step of a bridge below the arm, if there is one, shuts
/// in the water between itself and the bank.
fn wet(step: Option<usize>, rows: usize) -> Level {
    let mut level = flat(512, 256, 64);
    level.ground = vec![
        (0..512, 0..64, Earth),
        (0..200, 64..74, Rock), // the bank
        (120..130, 74..130, Rock),
        (280..290, 64..130, Rock),
    ];
    let up_to_the_arm = |x| (x..x + 6, 64..70, Rock);
    level.ground.extend(step.map(up_to_the_arm));
    level.catapult = Some((260, 72));
    level.liquid = lattice(Vector::new(130.0, 76.0), 74, rows);
    level
}

fn passes_liquid(sim: &Simulation) -> bool {
    sim.catapult().is_some_and(|c| c.passes_liquid())
}

/// Fires, and waits until the arm is ready again.
fn fire_and_wait(sim: &mut Simulation, case: &str) {
    act(sim, Action::Fire);
    assert!(!passes_liquid(sim), "{case}: Fire did not end it");
    let ready = (0..1500).any(|_| {
        run(sim, 1);
        sim.catapult().is_some_and(|c| c.is_ready())
    });
    assert!(ready, "{case}: {}", sim.catapult_angle());
}

/// Lets ten walk up to the bucket. Whatever `change` does, all come aboard, and nobody is lost.
fn all_come_aboard(sim: &mut Simulation, case: &str, change: impl Fn(u32) -> Option<Action>) {
    let lost = sim.lost();
    let first = sim.spawned();
    for k in 0..10 {
        sim.add_walker(Vector::new(140.0 + 5.0 * k as f32, 74.0));
    }
    for tick in 0..900 {
        step(sim, &Vec::from_iter(change(tick)));
        let angle = sim.catapult().unwrap().angle(&sim.world);
        assert!(angle.abs() < 0.01, "{case}: lifted to {angle}");
    }
    let kept = |w: &&Walker| w.id >= first && sim.is_kept(w);
    let aboard = sim.walkers().iter().filter(kept).count();
    assert_eq!((aboard, sim.lost() - lost), (10, 0), "{case}");
}

/// "Water shut in below the arm": the arm cannot press it out, however hard the winch pulls.
#[test]
fn water_shut_in_below_the_arm_does_not_stop_the_catapult() {
    for at in [208, 228, 248] {
        for rows in [4, 8] {
            let mut sim = start(&wet(Some(at), rows));
            run(&mut sim, 200);
            for shot in 0..2 {
                fire_and_wait(&mut sim, &format!("step at {at}, {rows} rows, shot {shot}"));
            }
        }
    }
}

/// The open arm has pictures for the first two steps of 23 only. Water, also high water that flows
/// in, lifts it no further.
#[test]
fn water_lifts_an_open_arm_no_further_than_its_pictures() {
    for (step, rows) in [(None, 9), (None, 22), (Some(208), 22)] {
        let mut sim = start(&wet(step, rows));
        act(&mut sim, Action::Bucket);
        let mut highest = 0.0_f32;
        for _ in 0..400 {
            run(&mut sim, 1);
            highest = highest.max(sim.catapult_angle() * 23.0);
        }
        assert!(highest < 2.5, "{step:?}, {rows} rows: {highest}");
        assert!(step.is_some() || highest > 0.5, "{rows} rows: {highest}");
    }
}

/// "Boarding after water was shut in": in two of these scenes the water lifted the ready arm again,
/// and walkers went past the bank below it and drowned.
#[test]
fn walkers_board_after_water_was_shut_in() {
    for at in [228, 248] {
        let case = format!("step at {at}");
        let mut sim = start(&wet(Some(at), 4));
        run(&mut sim, 200);
        fire_and_wait(&mut sim, &case);
        assert!(passes_liquid(&sim), "{case}: another case than meant");
        all_come_aboard(&mut sim, &case, |_| None);
        fire_and_wait(&mut sim, &case);
    }
}

/// "Pool filled or drained afterwards": the ground is dug away on either side of the step, or more
/// water is poured in, but too little to wash walkers over the bucket.
#[test]
fn pool_changes_after_water_was_shut_in() {
    let dig = |x| {
        move |tick: u32| {
            let y = 62 - 4 * i32::try_from(tick).unwrap();
            (y > 0).then_some(Action::Carve { x, y, radius: 4 })
        }
    };
    let pour = |tick: u32| {
        let x = 207 + 4 * i32::try_from(tick % 5).unwrap();
        (tick < 2).then_some(Action::Pour { x, y: 110 })
    };
    type Change<'a> = (&'a str, &'a dyn Fn(u32) -> Option<Action>);
    let changes: [Change; 3] = [("left", &dig(215)), ("right", &dig(262)), ("filled", &pour)];
    for (case, change) in changes {
        let mut sim = start(&wet(Some(228), 4));
        run(&mut sim, 200);
        fire_and_wait(&mut sim, case);
        assert!(passes_liquid(&sim), "{case}: another case than meant");
        let before = sim.liquid().positions().len();
        all_come_aboard(&mut sim, case, change);
        let after = sim.liquid().positions().len();
        assert_eq!(
            after > before,
            case == "filled",
            "{case}: {before} to {after}"
        );
    }
}

/// In every other case liquid acts on the arm as before: it slows the arm down and lifts it a little.
#[test]
fn plain_water_acts_on_the_arm() {
    let ready_after = |rows| {
        let mut sim = start(&wet(None, rows));
        run(&mut sim, 200);
        act(&mut sim, Action::Fire);
        let mut ticks = 0;
        while !sim.catapult().unwrap().is_ready() {
            run(&mut sim, 1);
            ticks += 1;
            assert!(!passes_liquid(&sim), "{rows} rows, tick {ticks}");
        }
        ticks
    };
    let (dry, wet) = (ready_after(0), ready_after(9));
    assert!(wet > dry + 60, "{dry} and {wet} ticks");
}

/// The state hash covers it, and starting the level again ends it.
#[test]
fn passing_liquid_is_part_of_the_state() {
    let level = wet(Some(228), 4);
    let mut sim = start(&level);
    run(&mut sim, 200);
    fire_and_wait(&mut sim, "shut in");
    assert!(passes_liquid(&sim));
    let with = sim.hash();
    sim.catapult.as_mut().unwrap().set_passes_liquid(false);
    assert_ne!(sim.hash(), with);
    assert!(!passes_liquid(&start(&level)));
}
