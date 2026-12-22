//! Gate F1 at a shorter length. The `gates f1` program runs all 3,600 ticks.

use sim::gates::{first_difference, trace};
use sim::pacer::Pacer;
use sim::scenes;
use std::process::Command;

/// Long enough to include throws, terrain removal and the dam breach at tick 899.
const TICKS: u32 = 1000;

#[test]
fn separate_processes_and_thread_counts_agree() {
    let output = Command::new(env!("CARGO_BIN_EXE_gates"))
        .arg("f1")
        .env("F1_TICKS", TICKS.to_string())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn an_input_moved_by_one_tick_is_reported_at_the_first_differing_tick() {
    // The first shot belongs to tick 120.
    assert_eq!(
        first_difference(&trace(4, 150, false), &trace(4, 150, true)),
        Some(120)
    );
}

#[test]
fn a_slow_frame_changes_no_tick() {
    let expected = trace(4, 200, false);
    let (mut sim, script) = scenes::reference(4);
    let mut pacer = Pacer::default();
    let mut hashes = vec![];
    let mut most = 0;
    for frame in 0.. {
        let seconds = if frame == 60 { 0.2 } else { 1.0 / 59.973 };
        let ticks = pacer.ticks(seconds);
        most = most.max(ticks);
        for _ in 0..ticks {
            let tick = sim.tick;
            sim.step(&scenes::actions_at(&script, tick));
            hashes.extend(sim.hash().to_le_bytes());
        }
        if sim.tick >= 200 {
            break;
        }
    }
    hashes.truncate(expected.len());
    assert_eq!(first_difference(&expected, &hashes), None);
    assert_eq!(most, 3, "the slow frame runs a limited number of ticks");
}

#[test]
fn a_trapped_particle_does_not_blow_up_the_liquid() {
    // Crates pin particles against the ground after the breach at tick 899. A solver without a
    // lower limit on its diagonal threw liquid out of the level here.
    let (mut sim, script) = scenes::reference(4);
    let mut fastest = 0f32;
    for tick in 0..1300 {
        sim.step(&scenes::actions_at(&script, tick));
        fastest = sim
            .liquid
            .velocities
            .iter()
            .map(|v| v.length())
            .fold(fastest, f32::max);
    }
    assert_eq!(sim.liquid.len(), 5000);
    assert!(
        fastest < 500.0,
        "a particle reached {fastest} cells per second"
    );
}

#[test]
fn small_differences_between_frames_do_not_bunch_ticks() {
    // One minute at 59.973 Hz, where frames differ by up to 0.3 ms either way.
    let mut pacer = Pacer::default();
    let ticks: Vec<u32> = (0..3600)
        .map(|frame| pacer.ticks(1.0 / 59.973 + [0.0, 0.0003, -0.0003, 0.0001, -0.0001][frame % 5]))
        .collect();
    let uneven = ticks.iter().filter(|t| **t != 1).count();
    assert!(uneven <= 3, "{uneven} frames did not run exactly one tick");
    let total: u32 = ticks.iter().sum();
    assert!(
        (3600..=3602).contains(&total),
        "{total} ticks in 3,600 frames"
    );
}
