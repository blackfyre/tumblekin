//! `input-replay`, "Automated level check": the stored solution of the sandbox level.
//!
//! It digs through the ledge, throws the walkers over the pool and bridges the gap. When a change
//! of the rules breaks it, find out first whether the level can still be solved.

use sim::replay::Recording;
use sim::{Level, Material, Simulation};

/// Plays the stored inputs on this level. The recording belongs to an older build, so only its
/// inputs count.
fn rescued(level: &Level) -> u32 {
    let solution = Recording::parse(include_bytes!("sandbox.replay")).expect("a whole recording");
    assert_eq!(solution.level, level.name);
    let mut sim = Simulation::new(level, solution.seed, 4);
    for actions in solution.play() {
        sim.step(&actions);
    }
    sim.rescued()
}

/// "Known solution".
#[test]
fn stored_solution_rescues_walkers() {
    let rescued = rescued(&Level::sandbox());
    assert!(rescued >= 10, "{rescued}");
}

/// "Level made unsolvable".
#[test]
fn enclosed_exit_rescues_nobody() {
    let mut level = Level::sandbox();
    let exit = level.exit.expect("the level has an exit");
    let (x, y) = (exit.x as usize, exit.y as usize);
    level
        .ground
        .push((x - 16..x - 12, y..y + 40, Material::Rock));
    level
        .ground
        .push((x - 16..x + 16, y + 36..y + 40, Material::Rock));
    assert_eq!(rescued(&level), 0);
}
