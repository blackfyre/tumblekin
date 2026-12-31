//! `simulation-timestep`, "Repeatable results", and `input-replay`, "Exact playback". Each run
//! is a process of its own.

use sim::replay::Recording;
use sim::{Action, CrateKind, Level, Refusal, Simulation, Skill, State, reference};
use std::process::{Child, Command, Stdio};

/// Ticks of the shorter runs. The dam breaks in tick 899.
const SHORT: u32 = 1000;

fn start(arguments: &[&str]) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_measure"));
    let command = command.args(arguments).stdout(Stdio::piped());
    command.spawn().expect("starting a process")
}

/// The state hash of every tick that the process printed.
fn hashes(process: Child) -> Vec<String> {
    let output = process.wait_with_output().expect("waiting for a process");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("reading the hashes");
    let hashes: Vec<String> = text.lines().map(String::from).collect();
    assert!(!hashes.is_empty());
    hashes
}

fn trace(threads: &str, ticks: u32) -> Child {
    start(&["trace", threads, &ticks.to_string()])
}

/// The first tick with different hashes. The runs may differ in length.
fn first_difference(a: &[String], b: &[String]) -> Option<usize> {
    a.iter().zip(b).position(|(x, y)| x != y)
}

/// "Compare with the original" for all 3,600 ticks. "Different thread counts" and "The check
/// detects a difference" for the ticks up to and after the dam breach.
#[test]
fn processes_threads_and_playback_agree() {
    let mut recording = Recording::new(&reference::level(), 0);
    for tick in 0..reference::TICKS {
        recording.note(&reference::actions(tick));
    }
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("reference.replay");
    std::fs::write(&file, recording.to_text().unwrap()).unwrap();

    let original = trace("4", reference::TICKS);
    let played = start(&["play", file.to_str().unwrap()]);
    let one = trace("1", SHORT);
    let expected = hashes(original);
    let played = hashes(played);
    assert_eq!((expected.len(), played.len()), (3600, 3600));
    assert_eq!(first_difference(&expected, &played), None);

    let sixteen = trace("16", SHORT);
    for run in [hashes(one), hashes(sixteen)] {
        assert_eq!((run.len(), first_difference(&expected, &run)), (1000, None));
    }
    let late = hashes(start(&["trace", "4", "400", "late"]));
    assert_eq!(first_difference(&expected, &late), Some(299));
}

/// The stored solution of the practice level, with an open bucket now and then, among them while it
/// is wound, with a crate and water in it, and at shots that close it.
fn with_an_open_bucket(name: &str) -> std::path::PathBuf {
    let solution = Recording::parse(include_bytes!("sandbox.replay")).unwrap();
    let mut recording = Recording::new(&Level::sandbox(), solution.seed);
    for (tick, mut actions) in solution.play().enumerate() {
        actions.extend(match tick {
            // The arm comes to rest about 140 ticks after the shot in tick 1135.
            1300 | 1500 | 1650 | 1800 | 1850 | 2000 | 2300 | 2380 | 2700 | 2900 => {
                vec![Action::Bucket]
            }
            1660 => vec![Action::Crate {
                kind: CrateKind::Light,
                x: 466,
                y: 250,
            }],
            1700..1720 => vec![Action::Pour { x: 474, y: 236 }],
            1720 => vec![Action::Fire],
            _ => vec![],
        });
        recording.note(&actions);
    }
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&file, recording.to_text().unwrap()).unwrap();
    file
}

/// Plays the file in a process for each of these thread counts, three at a time.
fn agree(file: &std::path::Path, threads: &[&str]) {
    let mut expected: Option<Vec<String>> = None;
    for some in threads.chunks(3) {
        let runs: Vec<Child> = some
            .iter()
            .map(|threads| start(&["play", file.to_str().unwrap(), threads]))
            .collect();
        for run in runs.into_iter().map(hashes) {
            let expected = expected.get_or_insert_with(|| run.clone());
            assert_eq!(run.len(), expected.len());
            assert_eq!(first_difference(expected, &run), None);
        }
    }
}

/// `launch-mechanics`, "Recorded".
#[test]
fn open_bucket_is_played_back_exactly() {
    let file = with_an_open_bucket("bucket.replay");
    agree(&file, &["1", "4", "16"]);
}

/// "Playback" of `skill-supply` and "Played back" of `clear-all`: a supply that runs out, one
/// countdown that is called off, and one that ends.
#[test]
fn supply_and_clear_all_are_played_back_exactly() {
    let solution = Recording::parse(include_bytes!("trial-swim.replay")).unwrap();
    let level = Level::find("trial-swim").unwrap();
    let mut recording = Recording::new(&level, solution.seed);
    let mut sim = Simulation::new(&level, solution.seed, 4);
    let mut used_up = 0;
    for (tick, mut actions) in solution.play().enumerate() {
        match tick {
            610 | 690 | 1000 => actions.push(Action::Clear),
            700 => actions.push(Action::Spawn),
            _ => {}
        }
        let refused = sim.step(&actions).refused;
        used_up += refused.iter().filter(|r| r.1 == Refusal::UsedUp).count();
        recording.note(&actions);
        let runs = (611..691).contains(&sim.tick()) || (1001..1180).contains(&sim.tick());
        assert_eq!(sim.clearing().is_some(), runs, "tick {tick}");
    }
    assert!(used_up > 0, "nothing ran out");
    assert!(
        sim.lost() > 0 && sim.walkers().is_empty(),
        "nobody wound down"
    );
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("clear.replay");
    std::fs::write(&file, recording.to_text().unwrap()).unwrap();
    agree(&file, &["1", "4", "16"]);
}

/// Soft landing, given on the ground, in a fall and in the bucket, over a whole shot.
#[test]
fn soft_landing_is_played_back_exactly() {
    let level = Level::sandbox();
    let learn = |walker| Action::Assign {
        walker,
        skill: Skill::SoftLanding,
    };
    let mut recording = Recording::new(&level, 7);
    let mut sim = Simulation::new(&level, 7, 4);
    let (mut fell, mut flew) = (0, 0);
    for tick in 0..1500 {
        let mut actions = vec![];
        if tick % 25 == 0 && sim.spawned() < 20 {
            actions.push(Action::Spawn);
        }
        let without = sim.walkers().iter().filter(|w| !w.can_land_softly());
        actions.extend(
            without
                .filter(|w| w.id % 4 != 3)
                .map(|w| learn(w.id))
                .take(1),
        );
        if tick % 400 == 399 {
            actions.push(Action::Fire);
        }
        sim.step(&actions);
        recording.note(&actions);
        for walker in sim.walkers().iter().filter(|w| w.aid_is_open()) {
            match walker.state {
                State::Body { .. } => flew += 1,
                _ => fell += 1,
            }
        }
    }
    assert!(fell > 0 && flew > 0, "{fell} and {flew} ticks");
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("soft-landing.replay");
    std::fs::write(&file, recording.to_text().unwrap()).unwrap();
    agree(&file, &["1", "4", "16"]);
}

/// Tunnel in the practice level, given again and again to every other walker, in steep holes in the ledge and with
/// some water.
#[test]
fn tunnel_is_played_back_exactly() {
    let level = Level::sandbox();
    let mut recording = Recording::new(&level, 5);
    let mut sim = Simulation::new(&level, 5, 4);
    let mut removed = 0;
    for tick in 0..1500 {
        let mut actions = vec![];
        if tick % 25 == 0 && sim.spawned() < 20 {
            actions.push(Action::Spawn);
        }
        if tick % 150 == 50 {
            let (x, y) = (130 - tick / 15, 332);
            actions.push(Action::Carve { x, y, radius: 12 });
        }
        if tick % 100 < 10 {
            actions.push(Action::Pour { x: 110, y: 350 });
        }
        let skill = Skill::Tunnel;
        let walkers = sim.walkers().iter().filter(|w| w.id % 2 == 0);
        actions.extend(walkers.filter(|_| tick % 10 == 0).map(|w| Action::Assign {
            walker: w.id,
            skill,
        }));
        sim.step(&actions);
        recording.note(&actions);
        let tunnels = |w: &&sim::Walker| matches!(w.state, State::Tunnel { floor: Some(_), .. });
        removed += sim.walkers().iter().filter(tunnels).count();
    }
    assert!(removed > 100, "{removed} ticks");
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tunnel.replay");
    std::fs::write(&file, recording.to_text().unwrap()).unwrap();
    agree(&file, &["1", "4", "16"]);
}

/// [`open_bucket_is_played_back_exactly`] in 10 processes.
#[test]
#[ignore = "takes minutes"]
fn open_bucket_in_ten_processes() {
    let file = with_an_open_bucket("bucket-ten.replay");
    agree(&file, &["1", "4", "16", "4", "1", "4", "16", "4", "4", "4"]);
}

/// "Separate processes" and "Different thread counts" in full. Takes minutes, so it runs on
/// request: `cargo test --locked --release -p sim -- --ignored`.
#[test]
#[ignore = "takes minutes"]
fn ten_processes_and_all_thread_counts() {
    let expected = hashes(trace("4", reference::TICKS));
    assert_eq!(expected.len(), 3600);
    for threads in [
        ["1", "4", "4"],
        ["4", "4", "4"],
        ["4", "4", "4"],
        ["16", "4", "4"],
    ] {
        for run in threads
            .map(|threads| trace(threads, reference::TICKS))
            .map(hashes)
        {
            assert_eq!((run.len(), first_difference(&expected, &run)), (3600, None));
        }
    }
}
