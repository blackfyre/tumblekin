//! `input-replay`, "Automated level check": the stored solution of the sandbox level. Also
//! `trial-levels`, "Trial levels": the stored solution and a wrong attempt of each trial level.
//!
//! In the sandbox the first walker digs through the ledge, is thrown over the pool alone and
//! bridges the gap. The others gather in the bucket meanwhile, and one shot brings them after it.
//! When a change of the rules breaks a solution, find out first whether the level can still be
//! solved.

use sim::replay::Recording;
use sim::{Action, Cause, Level, Material, Simulation, Skill, trial_soft_landing, trial_swim};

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

/// Walkers that enter a trial level, and how many of them have to be rescued.
const ENTER: u32 = 10;
const GOAL: u32 = 8;

/// Plays a recording of this trial level. The level enforces its supply, so nothing may be refused.
/// Returns how many walkers learnt the skill that it shows and how many were rescued.
fn trial(level: &Level, skill: Skill, recording: &[u8]) -> (usize, u32) {
    let recording = Recording::parse(recording).expect("a whole recording");
    assert_eq!(recording.level, level.name);
    let mut sim = Simulation::new(level, recording.seed, 4);
    let mut used = vec![];
    for actions in recording.play() {
        assert_eq!(sim.step(&actions).refused, vec![], "{actions:?}");
        used.extend(actions);
    }
    let learns = |a: &&Action| matches!(a, Action::Assign { skill: s, .. } if *s == skill);
    let learnt = used.iter().filter(learns).count();
    assert_eq!(sim.spawned(), ENTER);
    (learnt, sim.rescued())
}

/// "Intended solution": every walker learns to swim.
#[test]
fn trial_swim_solution_reaches_the_goal() {
    let recording = include_bytes!("trial-swim.replay");
    let (_, rescued) = trial(&trial_swim::level(), Skill::Swim, recording);
    assert!(rescued >= GOAL, "{rescued}");
}

/// "Likely wrong attempt": one bridge from the bank and one from the room, and nobody swims.
#[test]
fn trial_swim_bridges_miss_the_goal() {
    let recording = include_bytes!("trial-swim-wrong.replay");
    let (swim, rescued) = trial(&trial_swim::level(), Skill::Swim, recording);
    assert_eq!((swim, rescued), (0, 0));
}

/// "Without the skill". The crowd drifts in the pool, so it enters in several rhythms.
#[test]
fn trial_swim_without_the_skill_rescues_nobody() {
    for gap in [6, 30, 60, 120] {
        let mut sim = Simulation::new(&trial_swim::level(), 0, 4);
        let mut causes = vec![];
        for tick in 0..2400 {
            let enters = tick % gap == 0 && tick / gap < ENTER;
            let actions = if enters { vec![Action::Spawn] } else { vec![] };
            let report = sim.step(&actions);
            causes.extend(report.lost.iter().map(|loss| loss.cause));
        }
        assert_eq!(sim.rescued(), 0, "every {gap} ticks");
        assert_eq!(causes, [Cause::Tired; ENTER as usize], "every {gap} ticks");
    }
}

/// "Intended solution": every walker gets Soft landing, half of them only while they fall.
#[test]
fn trial_soft_landing_solution_reaches_the_goal() {
    let recording = include_bytes!("trial-soft-landing.replay");
    let level = trial_soft_landing::level();
    let (learnt, rescued) = trial(&level, Skill::SoftLanding, recording);
    assert_eq!((learnt, rescued), (10, 10));
}

/// "Likely wrong attempt": all walk off a bridge from the ledge, which only makes the fall longer.
#[test]
fn trial_soft_landing_bridge_misses_the_goal() {
    let recording = include_bytes!("trial-soft-landing-wrong.replay");
    let level = trial_soft_landing::level();
    let (learnt, rescued) = trial(&level, Skill::SoftLanding, recording);
    assert_eq!((learnt, rescued), (0, 0));
}

/// "Without the skill".
#[test]
fn trial_soft_landing_without_the_skill_rescues_nobody() {
    let mut sim = Simulation::new(&trial_soft_landing::level(), 0, 4);
    let mut causes = vec![];
    for tick in 0..1200 {
        let enters = tick % 30 == 0 && tick / 30 < ENTER;
        let actions = if enters { vec![Action::Spawn] } else { vec![] };
        let report = sim.step(&actions);
        causes.extend(report.lost.iter().map(|loss| loss.cause));
    }
    assert_eq!(sim.rescued(), 0);
    assert_eq!(causes, [Cause::Impact; ENTER as usize]);
}
