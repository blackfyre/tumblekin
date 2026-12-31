//! `clear-all`: the countdown, and how everybody winds down after it. The two presses belong to the
//! game, so their tests are in `crates/game`.

use super::*;
use crate::simulation::{Clearing, CrateKind, Loss, Refusal};
use crate::walker::{Cause, Skill};

const COUNTDOWN: u32 = 180;

/// Starts Clear all and advances to the tick before the countdown ends. Nobody is lost by it so far.
fn count_down(sim: &mut Simulation) {
    act(sim, Action::Clear);
    for left in (1..COUNTDOWN - 1).rev() {
        assert_eq!(run(sim, 1)[0].lost, vec![]);
        assert_eq!(sim.clearing(), Some(Clearing::Countdown(left)));
    }
}

/// Advances until nobody is active, and returns the losses with the tick of each.
fn wind_down(sim: &mut Simulation, most: u32) -> Vec<(u32, Loss)> {
    let mut lost = vec![];
    for tick in 0..most {
        lost.extend(run(sim, 1)[0].lost.iter().map(|loss| (tick, *loss)));
        if sim.walkers().is_empty() {
            assert_eq!(sim.clearing(), None);
            return lost;
        }
    }
    panic!("still active after {most} ticks: {:?}", sim.walkers());
}

/// "Blockers that are left" and "Count adds up", which `run` checks after every tick.
#[test]
fn blockers_that_are_left() {
    let mut level = flat(256, 256, 64);
    level.ground.push((0..6, 64..100, Rock));
    level.ground.push((250..256, 64..100, Rock));
    level.walkers = (0..8)
        .map(|k| Vector::new(20.0 + 25.0 * k as f32, 64.0))
        .collect();
    let mut sim = start(&level);
    run(&mut sim, 1);
    for walker in 0..5 {
        let skill = Skill::Block;
        act(&mut sim, Action::Assign { walker, skill });
    }
    count_down(&mut sim);
    let ground = sim.terrain().cells().to_vec();
    assert_eq!((sim.walkers().len(), sim.lost()), (8, 0));
    let lost = wind_down(&mut sim, 1);
    assert_eq!(lost.len(), 8);
    for (_, loss) in lost {
        assert_eq!(loss.cause, Cause::Cleared { afloat: false });
        assert_eq!(loss.feet.y, 64.0);
    }
    assert_eq!(sim.terrain().cells(), ground);
    assert_eq!((sim.lost(), sim.rescued()), (8, 0));
}

/// "Called off", and a spawn during the countdown.
#[test]
fn called_off() {
    let mut level = flat(256, 256, 64);
    level.ground.push((250..256, 64..100, Rock));
    level.walkers = vec![Vector::new(60.0, 64.0)];
    level.hatch = Some(Vector::new(30.0, 80.0));
    let mut sim = start(&level);
    act(&mut sim, Action::Clear);
    let report = step(&mut sim, &[Action::Spawn]);
    assert_eq!(report.refused, [(0, Refusal::Clearing)]);
    run(&mut sim, 168);
    assert_eq!(sim.clearing(), Some(Clearing::Countdown(10)));
    act(&mut sim, Action::Clear);
    assert_eq!(sim.clearing(), None);
    act(&mut sim, Action::Spawn);
    run(&mut sim, 100);
    assert_eq!((sim.walkers().len(), sim.lost()), (2, 0));
    // Another one counts from the start again.
    count_down(&mut sim);
    assert_eq!(sim.walkers().len(), 2);
}

/// "Nobody there", in the simulation. The game refuses it at the first press.
#[test]
fn nobody_there() {
    let mut sim = start(&flat(256, 256, 64));
    let report = step(&mut sim, &[Action::Clear]);
    assert_eq!(report.refused, [(0, Refusal::NobodyThere)]);
    assert_eq!(sim.clearing(), None);
}

/// "Rescued at the last moment": also in the tick in which the countdown ends.
#[test]
fn rescued_at_the_last_moment() {
    let mut rescued = vec![];
    for x in 45..75 {
        let mut level = flat(256, 256, 64);
        level.walkers = vec![Vector::new(x as f32, 64.0)];
        level.exit = Some(Vector::new(150.0, 64.0));
        let mut sim = start(&level);
        act(&mut sim, Action::Clear);
        for tick in 1..=COUNTDOWN {
            run(&mut sim, 1);
            if sim.walkers().is_empty() {
                rescued.push((sim.rescued() == 1).then_some(tick));
                break;
            }
        }
        assert_eq!(sim.rescued() + sim.lost(), 1);
        // Without walkers the countdown runs on and then ends by itself.
        run(&mut sim, COUNTDOWN);
        assert_eq!(sim.clearing(), None);
    }
    assert!(rescued.iter().any(|tick| tick.is_some()), "{rescued:?}");
    assert!(rescued.contains(&None), "{rescued:?}");
}

/// "In the air".
#[test]
fn in_the_air() {
    let mut level = flat(1024, 512, 64);
    level.walkers = vec![Vector::new(100.0, 64.0), Vector::new(500.0, 64.0)];
    level.hatch = Some(Vector::new(30.0, 80.0));
    let mut sim = start(&level);
    count_down(&mut sim);
    sim.throw(0, Vector::new(60.0, 100.0));
    let first = run(&mut sim, 1);
    assert_eq!(first[0].lost.len(), 1, "the one on the ground");
    assert!(matches!(sim.clearing(), Some(Clearing::WindingDown(_))));
    let report = step(&mut sim, &[Action::Spawn, Action::Clear]);
    let clearing = Refusal::Clearing;
    assert_eq!(report.refused, [(0, clearing), (1, clearing)]);
    let lost = wind_down(&mut sim, 200);
    let [(tick, loss)] = lost[..] else {
        panic!("{lost:?}");
    };
    assert!(tick > 60, "lost in the air after {tick} ticks");
    assert_eq!(loss.cause, Cause::Cleared { afloat: false });
    assert!((loss.feet.y - 64.0).abs() < 1.0, "{}", loss.feet);
    act(&mut sim, Action::Spawn);
}

/// "Against a cliff": it slides down first, and is lost at the foot.
#[test]
fn against_a_cliff() {
    for speed in [60.0, 100.0, 140.0] {
        let mut level = flat(512, 512, 64);
        level.ground.push((300..512, 64..512, Rock));
        level.walkers = vec![Vector::new(280.0, 160.0)];
        let mut sim = start(&level);
        act(&mut sim, Action::Clear);
        // So late that the walker meets the cliff after the countdown.
        sim.clearing = Some(Clearing::Countdown(5));
        sim.throw(0, Vector::new(speed, 40.0));
        let mut touched = 0;
        let mut lost = vec![];
        for _ in 0..400 {
            lost.extend(run(&mut sim, 1)[0].lost.clone());
            let ended = matches!(sim.clearing(), Some(Clearing::WindingDown(_)));
            let State::Body { body, .. } = sim.walkers().first().map_or(State::Walk, |w| w.state)
            else {
                break;
            };
            let own = sim.world.bodies[body].colliders()[0];
            touched += u32::from(ended && crate::simulation::contacts(&sim.world, own).count() > 0);
        }
        assert!(touched > 0, "it never touched the cliff at {speed}");
        assert_eq!(lost.len(), 1);
        assert_eq!(lost[0].cause, Cause::Cleared { afloat: false });
        assert!((lost[0].feet.y - 64.0).abs() < 1.0, "{}", lost[0].feet);
    }
}

/// "Against a cliff" that is not smooth: walls with ledges of one cell, and with a step in every 8
/// rows. Each edge touches a walker from below, and none of them carries it.
#[test]
fn against_a_rough_cliff() {
    let mut lost = 0;
    for steep in [false, true] {
        for gap in (40..200).step_by(16) {
            let wall = 80 + gap;
            let mut level = flat(512, 512, 64);
            for (i, y) in (64..400).step_by(if steep { 8 } else { 12 }).enumerate() {
                let from = if steep { wall + i } else { wall - i % 2 };
                let to = y + if steep { 8 } else { 12 };
                level.ground.push((from..512, y..to, Rock));
            }
            level.catapult = Some((80, 72));
            level.walkers = in_bucket((80, 72), 6, 0.5);
            let mut sim = start(&level);
            act(&mut sim, Action::Clear);
            run(&mut sim, 158);
            act(&mut sim, Action::Fire);
            for (_, loss) in wind_down(&mut sim, 400) {
                lost += 1;
                let height = loss.feet.y - 64.0;
                assert!(height < 8.0, "{height} above the foot, {steep}, {gap}");
            }
        }
    }
    assert!(lost > 100, "{lost}");
}

/// "Against a cliff": who lies slowly on the end of a ledge and tips off it is not at rest.
#[test]
fn tipping_off_a_ledge() {
    let mut level = flat(256, 512, 64);
    level.ground.push((0..100, 64..300, Rock));
    level.ground.push((100..103, 200..204, Rock));
    level.walkers = vec![Vector::new(103.5, 230.0)];
    let mut sim = start(&level);
    sim.throw(0, Vector::new(-120.0, 0.0));
    sim.clearing = Some(Clearing::Countdown(1));
    let lost = wind_down(&mut sim, 400);
    assert_eq!(lost.len(), 1);
    let at = lost[0].1.feet;
    assert!(at.y < 72.0, "lost at {at}");
}

/// Stuck between two steep walls, nothing is below the middle of a walker. It is lost once it lies
/// still, long before the last limit.
#[test]
fn stuck_in_a_cleft() {
    let mut level = flat(256, 256, 40);
    for (i, y) in (40..200).step_by(8).enumerate() {
        level.ground.push((0..125 - i, y..y + 8, Rock));
        level.ground.push((126 + i..256, y..y + 8, Rock));
    }
    level.walkers = vec![Vector::new(125.5, 120.0)];
    let mut sim = start(&level);
    sim.throw(0, Vector::ZERO);
    act(&mut sim, Action::Clear);
    sim.clearing = Some(Clearing::Countdown(1));
    let lost = wind_down(&mut sim, 400);
    assert_eq!(lost.len(), 1);
    assert!(lost[0].1.feet.y > 45.0, "it fell to the ground");
}

/// Whoever lands at the exit after the countdown is lost there: only the countdown leaves time.
#[test]
fn too_late_for_the_exit() {
    let mut level = flat(512, 256, 20);
    level.ground.push((0..200, 20..70, Rock));
    level.exit = Some(Vector::new(204.0, 20.0));
    level.walkers = vec![Vector::new(112.0, 70.0)];
    let mut sim = start(&level);
    count_down(&mut sim);
    let lost = wind_down(&mut sim, 200);
    assert_eq!((lost.len(), sim.rescued()), (1, 0));
    assert!(lost[0].0 > 0, "it was in the air");
}

/// The countdown is part of the state, before it has any effect.
#[test]
fn state_hash_holds_the_countdown() {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(60.0, 64.0)];
    let mut both = [0, 1].map(|_| start(&level));
    act(&mut both[0], Action::Clear);
    run(&mut both[1], 1);
    assert_ne!(both[0].hash(), both[1].hash());
    act(&mut both[0], Action::Clear);
    run(&mut both[1], 1);
    assert_eq!(both[0].hash(), both[1].hash());
}

/// "Always ends": in flowing liquid, on a crate that rocks in it, and on the catapult.
#[test]
fn always_ends() {
    let mut level = pool_level(16);
    let on_pool = |x: f32| Vector::new(x, FLOOR + 108.0);
    level.walkers = (0..12).map(|k| on_pool(75.0 + 14.0 * k as f32)).collect();
    level.catapult = Some((400, 16));
    level.walkers.extend(in_bucket((400, 16), 3, 0.5));
    let mut sim = Simulation::new(&level, 0, THREADS);
    for x in [100.0, 160.0, 220.0] {
        sim.add_crate(Vector::new(x, 170.0), 30.0, 0.5);
    }
    act(&mut sim, Action::Clear);
    for tick in 1..COUNTDOWN {
        // The dam breaks shortly before the end, so the liquid flows out with everybody in it.
        let breaks = Action::Carve {
            x: RIGHT as i32 + 8,
            y: 60,
            radius: 30,
        };
        let actions = [breaks, Action::Fire];
        step(&mut sim, if tick == 150 { &actions } else { &[] });
    }
    let active = sim.walkers().len();
    assert!(active >= 10, "{active}");
    let lost = wind_down(&mut sim, 600);
    assert_eq!(lost.len(), active);
    let afloat = |(_, loss): &&(u32, Loss)| loss.cause == Cause::Cleared { afloat: true };
    let floating = lost.iter().filter(afloat).count();
    assert!(floating > 0 && floating < active, "{floating} of {active}");
}

/// "Always ends", if nothing at all ever carries a walker.
#[test]
fn ends_even_in_the_air() {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(128.0, 64.0)];
    let mut sim = start(&level);
    act(&mut sim, Action::Clear);
    sim.clearing = Some(Clearing::Countdown(1));
    sim.throw(0, Vector::new(0.0, 60.0));
    let State::Body { body, .. } = sim.walkers()[0].state else {
        panic!("not a body");
    };
    let mut ticks = 0;
    while !sim.walkers().is_empty() {
        // Something throws it up again and again before it can land.
        if sim.world.bodies[body].translation().y < 90.0 {
            sim.world.bodies[body].set_linvel(Vector::new(0.0, 100.0), true);
        }
        run(&mut sim, 1);
        ticks += 1;
        assert!(ticks <= 601, "it does not end");
    }
    assert_eq!((ticks, sim.lost()), (601, 1));
}

/// A walker that floats gets the picture of a loss in liquid, also one that swims.
#[test]
fn afloat() {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(130.0, 145.0), Vector::new(190.0, 145.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    let skill = Skill::Swim;
    act(&mut sim, Action::Assign { walker: 0, skill });
    run(&mut sim, 100);
    count_down(&mut sim);
    let lost = wind_down(&mut sim, 1);
    let causes: Vec<Cause> = lost.iter().map(|(_, loss)| loss.cause).collect();
    assert_eq!(causes, [Cause::Cleared { afloat: true }; 2]);
}

/// "Clear all moves nothing": crates and liquid go on exactly as without it.
#[test]
fn moves_nothing() {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(20.0, 8.0)];
    let mut both = [0, 1].map(|_| Simulation::new(&level, 0, THREADS));
    let (x, y) = (160, 200);
    let kind = CrateKind::Light;
    for sim in &mut both {
        act(sim, Action::Crate { kind, x, y });
    }
    act(&mut both[0], Action::Clear);
    run(&mut both[1], 1);
    for _ in 0..300 {
        for sim in &mut both {
            run(sim, 1);
        }
        let [a, b] = &both;
        assert_eq!(crate_middle(a, 0), crate_middle(b, 0));
        assert_eq!(a.liquid().positions(), b.liquid().positions());
    }
    assert_eq!((both[0].lost(), both[1].lost()), (1, 0));
}
