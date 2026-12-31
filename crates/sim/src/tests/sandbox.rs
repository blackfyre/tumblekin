//! `sandbox-level`: contents, limits, time without end and reset.

use super::*;
use crate::simulation::{CrateKind, MAX_CRATES, MAX_PARTICLES, MAX_WALKERS, Refusal};

fn sandbox() -> Simulation {
    let level = Level::find("sandbox").expect("the level is known by its name");
    Simulation::new(&level, 0, THREADS)
}

/// "Sandbox contents".
#[test]
fn contents() {
    let level = Level::find("sandbox").expect("the level is known by its name");
    assert!(level.hatch.is_some() && level.exit.is_some());
    let mut sim = sandbox();
    assert!(sim.catapult().is_some_and(|c| c.is_ready()));
    assert!(sim.crates().len() >= 2);
    for material in [Earth, Rock] {
        assert!(sim.terrain().cells().contains(&material), "{material:?}");
    }
    // The pool: it stays where it is, and leaves room to pour.
    let particles = sim.liquid().positions().len();
    assert!((900..=1600).contains(&particles), "{particles} particles");
    run(&mut sim, 300);
    let positions = sim.liquid().positions();
    assert_eq!(positions.len(), particles);
    assert!(positions.iter().all(|p| (570.0..634.0).contains(&p.x)));
}

/// Walkers on the meadow reach the arm by themselves. A normal shot with a filled bucket carries
/// most of them over the pool, and nobody dies.
#[test]
fn normal_shot_is_worth_trying() {
    let mut level = Level::find("sandbox").expect("the level is known by its name");
    level.walkers = (0..10)
        .map(|i| Vector::new(260.0 + 7.5 * i as f32, 230.0))
        .collect();
    let mut sim = Simulation::new(&level, 0, THREADS);
    let on_arm = |sim: &Simulation| {
        let feet = sim.walkers().iter().map(|w| w.feet);
        feet.filter(|f| (462.0..495.0).contains(&f.x) && f.y == 212.0)
            .count()
    };
    let mut ticks = 0;
    while on_arm(&sim) < 4 {
        run(&mut sim, 1);
        ticks += 1;
        assert!(ticks < 1800, "nobody reached the arm");
    }
    act(&mut sim, Action::Fire);
    let thrown: Vec<u32> = sim
        .walkers()
        .iter()
        .filter(|w| is_body(w))
        .map(|w| w.id)
        .collect();
    run(&mut sim, 200);
    let over = |id: &&u32| (626.0..810.0).contains(&walker(&sim, **id).feet.x);
    assert!(thrown.iter().filter(over).count() >= 4, "{thrown:?}");
    assert_eq!(sim.lost(), 0);
}

/// "A normal shot": 10 walkers in the bucket. Nobody dies of the shot, and whoever falls into the
/// pool is lost there by tiring, unless it can swim.
#[test]
fn a_shot_into_the_pool_tires() {
    let mut fell = 0;
    for shift in 0..4 {
        let mut level = Level::find("sandbox").expect("the level is known by its name");
        level.walkers = (0..10)
            .map(|i| Vector::new(461.5 + 2.8 * i as f32 + 0.5 * shift as f32, 212.0))
            .collect();
        let mut sim = Simulation::new(&level, 0, THREADS);
        run(&mut sim, 1);
        act(&mut sim, Action::Fire);
        run(&mut sim, 200);
        assert_eq!(sim.lost(), 0);
        let in_pool = |x: f32| (572.0..640.0).contains(&x);
        let afloat = sim.walkers().iter().filter(|w| in_pool(w.feet.x));
        assert!(afloat.count() < 5);
        for loss in run(&mut sim, 1100).into_iter().flat_map(|r| r.lost) {
            if loss.cause == crate::Cause::Tired {
                assert!(in_pool(loss.feet.x), "{loss:?}");
                fell += 1;
            } else {
                // Those that landed walk on, and the gap before the exit is deadly.
                assert!(loss.feet.x > 800.0, "{loss:?}");
            }
        }
        assert!(!sim.walkers().iter().any(|w| in_pool(w.feet.x)));
    }
    assert!(fell > 0);
}

/// Spawns 5 walkers after these actions, and lets them walk. Returns how many were lost.
fn lost_below_the_ledge(actions: &[(u32, Action)]) -> u32 {
    let mut sim = sandbox();
    for tick in 0..1500 {
        let due = actions.iter().filter(|(at, _)| *at == tick);
        let mut now: Vec<Action> = due.map(|(_, action)| *action).collect();
        if tick >= 600 && tick % 30 == 0 && sim.spawned() < 5 {
            now.push(Action::Spawn);
        }
        // Water that is poured faster than it falls has no room for a moment.
        let refused = step(&mut sim, &now).refused;
        let pours = |(i, _): &(usize, Refusal)| matches!(now[*i], Action::Pour { .. });
        assert!(refused.iter().all(pours), "tick {tick}: {refused:?}");
    }
    assert_eq!(sim.spawned(), 5);
    sim.lost()
}

/// "Drop from the ledge": it kills, unless the impact is softer.
#[test]
fn ledge_is_deadly_until_the_impact_is_softer() {
    assert_eq!(lost_below_the_ledge(&[]), 5);
    let place = |y| Action::Crate {
        kind: CrateKind::Heavy,
        x: 188,
        y,
    };
    assert_eq!(
        lost_below_the_ledge(&[(0, place(200)), (90, place(214))]),
        0
    );
    let pour = |tick| (tick, Action::Pour { x: 192, y: 242 });
    let water: Vec<_> = (0..300).map(pour).collect();
    assert_eq!(lost_below_the_ledge(&water), 0);
    let dig = Action::Assign {
        walker: 0,
        skill: crate::Skill::Dig,
    };
    assert_eq!(lost_below_the_ledge(&[(715, dig)]), 0);
    // Soft landing for each, while it still walks on the ledge.
    let learn = |walker| Action::Assign {
        walker,
        skill: crate::Skill::SoftLanding,
    };
    let learn: Vec<_> = (0..5).map(|i| (631 + 30 * i, learn(i))).collect();
    assert_eq!(lost_below_the_ledge(&learn), 0);
}

/// "Deadly drop": the gap kills whoever walks into it. A bridge laid from its edge spans it, and
/// the walkers behind the builder reach the exit.
#[test]
fn gap_is_deadly_until_it_is_bridged() {
    let mut level = Level::find("sandbox").expect("the level is known by its name");
    level.walkers = vec![Vector::new(780.0, 230.0)];
    let mut sim = start(&level);
    let causes: Vec<_> = run(&mut sim, 400)
        .into_iter()
        .flat_map(|r| r.lost)
        .map(|l| l.cause)
        .collect();
    assert_eq!(causes, [crate::Cause::Impact]);

    // "Bridge over the gap": it can start anywhere on the level ground before the edge.
    for from in [785.0, 795.0, 804.0] {
        level.walkers = vec![Vector::new(760.0, 230.0), Vector::new(690.0, 230.0)];
        let mut sim = start(&level);
        while walker(&sim, 0).feet.x < from {
            run(&mut sim, 1);
        }
        let assign = |walker, skill| Action::Assign { walker, skill };
        act(&mut sim, assign(0, crate::Skill::Bridge));
        act(&mut sim, assign(1, crate::Skill::Block));
        run(&mut sim, 600);
        act(&mut sim, Action::Release { walker: 1 });
        run(&mut sim, 1100);
        let count = (sim.rescued(), sim.lost());
        assert_eq!(count, (2, 0), "from {from}: {:?}", sim.walkers());
    }
}

/// "All walkers gone", for the ones that are rescued.
#[test]
fn goes_on_without_walkers() {
    let mut level = Level::find("sandbox").expect("the level is known by its name");
    level.walkers = vec![Vector::new(940.0, 270.0)];
    let mut sim = start(&level);
    run(&mut sim, 200);
    assert_eq!((sim.rescued(), sim.walkers().len()), (1, 0));
    let tick = sim.tick();
    act(&mut sim, Action::Spawn);
    assert_eq!((sim.walkers().len(), sim.tick()), (1, tick + 1));
}

/// "Population limits": exactly as many as allowed, and the next one is refused with its reason.
#[test]
fn limits() {
    let mut sim = sandbox();
    let spawned = step(&mut sim, &[Action::Spawn; MAX_WALKERS + 1]);
    assert_eq!(spawned.refused, vec![(MAX_WALKERS, Refusal::WalkerLimit)]);
    assert_eq!(sim.walkers().len(), MAX_WALKERS);

    let room = MAX_CRATES - sim.crates().len();
    let place = |i: usize| Action::Crate {
        kind: CrateKind::Light,
        x: 200 + 14 * (i % 10) as i32,
        y: 400 + 14 * (i / 10) as i32,
    };
    let actions: Vec<Action> = (0..=room).map(place).collect();
    assert_eq!(
        step(&mut sim, &actions).refused,
        vec![(room, Refusal::CrateLimit)]
    );
    assert_eq!(sim.crates().len(), MAX_CRATES);

    let mut last = vec![];
    for i in 0..400 {
        let pour = Action::Pour {
            x: 360 + 14 * (i % 32),
            y: 400,
        };
        last = step(&mut sim, &[pour]).refused;
        assert!(sim.liquid().positions().len() <= MAX_PARTICLES);
        if !last.is_empty() {
            break;
        }
    }
    assert_eq!(last, vec![(0, Refusal::LiquidLimit)]);
}

/// "Reset": the game starts the level anew, whatever happened before.
#[test]
fn reset_equals_a_new_level() {
    let new = sandbox().hash();
    let mut played = sandbox();
    act(&mut played, Action::Spawn);
    act(
        &mut played,
        Action::Carve {
            x: 580,
            y: 150,
            radius: 20,
        },
    );
    run(&mut played, 60);
    assert_ne!(played.hash(), new);
    played = sandbox();
    assert_eq!(played.hash(), new);
    let mut other = sandbox();
    let actions = [Action::Spawn, Action::Fire];
    for _ in 0..30 {
        step(&mut played, &actions);
        step(&mut other, &actions);
    }
    assert_eq!(played.hash(), other.hash());
}
