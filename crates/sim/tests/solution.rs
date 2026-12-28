//! `input-replay`, "Automated level check": the stored solution of the sandbox level. Also
//! `trial-levels`, "Trial levels": the stored solution and a wrong attempt of each trial level.
//!
//! In the sandbox the solution digs through the ledge, throws the walkers over the pool and
//! bridges the gap. When a change of the rules breaks a solution, find out first whether the level
//! can still be solved.

use sim::replay::Recording;
use sim::{Action, Cause, Level, Material, Simulation, Skill, trial_swim};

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
#[ignore = "recorded for the arm before rebuild-catapult: task 2.4 records a new one"]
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

/// Plays a recording of `trial-swim`, which has to keep to the supply that the level is to have.
/// Returns how many walkers learnt to swim and how many were rescued.
fn trial_swim(recording: &[u8]) -> (usize, u32) {
    let recording = Recording::parse(recording).expect("a whole recording");
    let level = trial_swim::level();
    assert_eq!(recording.level, level.name);
    let mut sim = Simulation::new(&level, recording.seed, 4);
    let mut used = vec![];
    for actions in recording.play() {
        assert_eq!(sim.step(&actions).refused, vec![], "{actions:?}");
        used.extend(actions);
    }
    let count = |is: fn(&Action) -> bool| used.iter().filter(|action| is(action)).count();
    let given = |skill: Skill| {
        let is =
            |action: &&Action| matches!(action, Action::Assign { skill: s, .. } if *s == skill);
        used.iter().filter(is).count()
    };
    let spawned = count(|action| matches!(action, Action::Spawn));
    let [swim, bridge, block] = [Skill::Swim, Skill::Bridge, Skill::Block].map(given);
    let releases = count(|action| matches!(action, Action::Release { .. }));
    assert_eq!(
        spawned + swim + bridge + block + releases,
        used.len(),
        "the level is to offer nothing else"
    );
    assert_eq!((spawned, sim.spawned()), (ENTER as usize, ENTER));
    assert!(swim <= 10 && bridge <= 2 && block <= 1);
    (swim, sim.rescued())
}

/// "Intended solution": every walker learns to swim.
#[test]
fn trial_swim_solution_reaches_the_goal() {
    let (_, rescued) = trial_swim(include_bytes!("trial-swim.replay"));
    assert!(rescued >= GOAL, "{rescued}");
}

/// "Likely wrong attempt": one bridge from the bank and one from the room, and nobody swims.
#[test]
fn trial_swim_bridges_miss_the_goal() {
    let (swim, rescued) = trial_swim(include_bytes!("trial-swim-wrong.replay"));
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
