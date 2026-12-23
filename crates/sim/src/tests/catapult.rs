//! `launch-mechanics`.

use super::*;
use crate::simulation::Refusal;

/// Flat ground at 64, the catapult's hinge 8 cells above it, and walkers in the arm's bucket.
fn loaded(count: usize) -> Simulation {
    let mut level = flat(1024, 512, 64);
    level.catapult = Some((200, 72));
    level.walkers = (0..count)
        .map(|k| Vector::new(133.5 + 2.9 * k as f32, 74.0))
        .collect();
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
    run(&mut sim, 40);
    assert!(sim.catapult_angle() > 0.95, "{}", sim.catapult_angle());
    assert_eq!(sim.catapult().map(|c| c.tension()), Some(0.0));
    run(&mut sim, 300);
    assert!(sim.catapult_angle() < 0.02, "{}", sim.catapult_angle());
    assert_eq!(sim.catapult().map(|c| c.tension()), Some(1.0));
    act(&mut sim, Action::Fire);
}

/// Walkers get onto the arm by walking, and wait before it while it is raised.
#[test]
fn walkers_step_onto_the_resting_arm_only() {
    let mut level = flat(512, 256, 64);
    level.ground.push((80..128, 64..74, Earth)); // a ledge beside the arm's end
    level.catapult = Some((200, 72));
    level.walkers = vec![Vector::new(100.0, 74.0)];
    let mut sim = start(&level);
    run(&mut sim, 120);
    let feet = walker(&sim, 0).feet;
    assert!(feet.x > 135.0 && feet.y == 74.0, "at {feet}");
    act(&mut sim, Action::Fire);
    assert!(is_body(walker(&sim, 0)));

    let mut sim = start(&level);
    act(&mut sim, Action::Fire);
    run(&mut sim, 80);
    let feet = walker(&sim, 0).feet;
    assert!(feet.x < 128.0 && feet.y == 74.0, "at {feet}");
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

/// "Load does not change the throw" and "Landing below the catapult": a walker alone and a group
/// of ten, over flat ground and over ground that lies 60 cells lower.
#[test]
fn every_load_flies_alike_and_survives() {
    for (count, low) in [(1, 64), (10, 64), (1, 4), (10, 4)] {
        let mut level = flat(1024, 512, low);
        level.ground.push((0..230, 0..64, Earth));
        level.catapult = Some((200, 72));
        level.walkers = (0..count)
            .map(|k| Vector::new(136.0 + 2.4 * k as f32, 74.0))
            .collect();
        let mut sim = start(&level);
        run(&mut sim, 1);
        act(&mut sim, Action::Fire);
        let mut landed = vec![None; count];
        for _ in 0..240 {
            run(&mut sim, 1);
            for walker in sim.walkers() {
                let first = &mut landed[walker.id as usize];
                if first.is_none() && walker.feet.x > 230.0 && walker.feet.y < low as f32 + 0.5 {
                    *first = Some(walker.feet.x - 200.0);
                }
            }
        }
        assert_eq!(sim.lost(), 0, "{count} walkers, ground at {low}");
        for distance in landed {
            let distance = distance.expect("a walker did not land");
            let far = if low == 64 {
                90.0..=250.0
            } else {
                90.0..=300.0
            };
            assert!(far.contains(&distance), "{count} walkers: {distance}");
        }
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
        level.walkers = (0..10)
            .map(|k| Vector::new(133.5 + 2.9 * k as f32, 74.0))
            .collect();
        let mut sim = start(&level);
        run(&mut sim, 1);
        act(&mut sim, Action::Fire);
        run(&mut sim, 1200);
        let lying = sim.walkers().iter().filter(|w| is_body(w)).count();
        assert_eq!(lying, 0, "shift {shift}");
    }
}
