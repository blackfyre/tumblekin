//! `simulation-timestep`, "Repeatable results", and `input-replay`, "Exact playback". Each run
//! is a process of its own.

use sim::reference;
use sim::replay::Recording;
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
