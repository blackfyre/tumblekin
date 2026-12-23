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
    assert!((3000..=4200).contains(&particles), "{particles} particles");
    run(&mut sim, 300);
    let positions = sim.liquid().positions();
    assert_eq!(positions.len(), particles);
    assert!(positions.iter().all(|p| (425.0..640.0).contains(&p.x)));
}

/// A walker reaches the main ground alive by itself, steps onto the arm and flies over the pool.
#[test]
fn way_from_the_hatch_onto_the_catapult() {
    let mut sim = sandbox();
    act(&mut sim, Action::Spawn);
    let mut ticks = 0;
    while walker(&sim, 0).feet.x < 310.0 {
        run(&mut sim, 1);
        ticks += 1;
        assert!(ticks < 1800, "stuck at {}", walker(&sim, 0).feet);
    }
    assert_eq!(walker(&sim, 0).feet.y, 212.0, "not on the arm");
    act(&mut sim, Action::Fire);
    assert!(is_body(walker(&sim, 0)));
    let mut furthest: f32 = 0.0;
    while let Some(walker) = sim.walkers().first().filter(|_| ticks < 2100) {
        furthest = furthest.max(walker.feet.x);
        run(&mut sim, 1);
        ticks += 1;
    }
    assert!(furthest > 634.0, "thrown to {furthest} only, into the pool");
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
            x: 440 + 16 * (i % 32),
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
            x: 436,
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
