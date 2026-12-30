//! Measurements without a window: repeatability and tick cost.
//!
//! - `measure trace <threads> <ticks> [late]` runs the reference scene and prints the state
//!   hash of every tick. With `late`, one action happens a tick later, which a comparison must
//!   notice.
//! - `measure cost <threads> [sandbox]` runs the reference scene and prints the time that ticks
//!   took. With `sandbox`, it runs 30 seconds of the practice level with 36 walkers instead.
//! - `measure cost <threads> lake <walkers>` does the same for a lake with so many swimmers.
//! - `measure play <file> [threads]` plays a recording and prints the state hash of every tick.
//!
//! `cost` calls the program that `SCREEN` names about every two seconds, always between two
//! measured ticks, so that a device can show how far it is: see `packaging/trimui/screen.rs`.

use sim::replay::Recording;
use sim::{Action, CrateKind, Level, Simulation, Skill, reference};
use std::error::Error;
use std::io::{BufWriter, Write};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words[..] {
        ["trace", threads, ticks] => trace(threads.parse()?, ticks.parse()?, false),
        ["trace", threads, ticks, "late"] => trace(threads.parse()?, ticks.parse()?, true),
        ["cost", threads] => {
            let ticks = (0..reference::TICKS).map(reference::actions);
            cost(threads.parse()?, &reference::level(), ticks)
        }
        ["cost", threads, "sandbox"] => cost(threads.parse()?, &Level::sandbox(), sandbox()),
        ["cost", threads, "lake", walkers] => {
            let walkers = walkers.parse()?;
            let ticks = (0..reference::TICKS).map(|tick| swim(tick, walkers));
            cost(threads.parse()?, &reference::lake(walkers), ticks)
        }
        ["play", file] => play(file, 4),
        ["play", file, threads] => play(file, threads.parse()?),
        _ => Err(
            "usage: measure trace <threads> <ticks> [late] | cost <threads> [sandbox | lake <walkers>] | play <file> [threads]"
                .into(),
        ),
    }
}

fn trace(threads: usize, ticks: u32, late: bool) -> Result<(), Box<dyn Error>> {
    let mut sim = Simulation::new(&reference::level(), 0, threads);
    let ticks = (0..ticks).map(|tick| {
        // The first circle is removed in tick 299.
        let mut actions = reference::actions(tick);
        if late && tick == 299 {
            actions.retain(|action| !matches!(action, Action::Carve { .. }));
        } else if late && tick == 300 {
            actions.extend(reference::actions(299));
        }
        actions
    });
    print_hashes(&mut sim, ticks)
}

fn play(file: &str, threads: usize) -> Result<(), Box<dyn Error>> {
    let recording = Recording::parse(&std::fs::read(file)?)?;
    let level = recording.suitable_level()?;
    let mut sim = Simulation::new(&level, recording.seed, threads);
    print_hashes(&mut sim, recording.play())
}

fn print_hashes(
    sim: &mut Simulation,
    ticks: impl Iterator<Item = Vec<Action>>,
) -> Result<(), Box<dyn Error>> {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for actions in ticks {
        sim.step(&actions);
        writeln!(out, "{:016x}", sim.hash())?;
    }
    Ok(())
}

/// Two crates that break the fall from the ledge, a walker every half a second until there are 36,
/// and one shot of the catapult.
fn sandbox() -> impl Iterator<Item = Vec<Action>> {
    let place = |y| Action::Crate {
        kind: CrateKind::Heavy,
        x: 188,
        y,
    };
    (0..1800).map(move |tick| match tick {
        0 => vec![Action::Spawn, place(200)],
        90 => vec![Action::Spawn, place(214)],
        1500 => vec![Action::Fire],
        _ if tick < 36 * 30 && tick % 30 == 0 => vec![Action::Spawn],
        _ => vec![],
    })
}

/// In the first tick, every walker learns to swim.
fn swim(tick: u32, walkers: usize) -> Vec<Action> {
    let learn = |walker| Action::Assign {
        walker,
        skill: Skill::Swim,
    };
    let learners = if tick == 0 { 0..walkers as u32 } else { 0..0 };
    learners.map(learn).collect()
}

// Only this program reads the clock, and only from outside the simulation.
#[allow(clippy::disallowed_methods)]
fn cost(
    threads: usize,
    level: &Level,
    ticks: impl Iterator<Item = Vec<Action>>,
) -> Result<(), Box<dyn Error>> {
    let mut sim = Simulation::new(level, 0, threads);
    let (mut times, mut walkers, mut fewest) = (vec![], 0, usize::MAX);
    let total = ticks.size_hint().0;
    let mut screen = std::env::var_os("SCREEN");
    let mut shown: Option<std::time::Instant> = None;
    for (tick, actions) in ticks.enumerate() {
        if let Some(program) = &screen
            && shown.is_none_or(|shown| shown.elapsed().as_secs() >= 2)
        {
            let line = format!("Threads: {threads}, step {tick} of {total}.");
            let percent = (tick * 100 / total.max(1)).to_string();
            let mut call = std::process::Command::new(program);
            // It has said why in its own words, and it is not asked again.
            if !call
                .args(["line", &line, &percent])
                .status()
                .is_ok_and(|s| s.success())
            {
                screen = None;
            }
            shown = Some(std::time::Instant::now());
        }
        let start = std::time::Instant::now();
        sim.step(&actions);
        times.push((start.elapsed().as_secs_f64() * 1000.0, tick));
        walkers += sim.walkers().len();
        fewest = fewest.min(sim.walkers().len());
    }
    // What a display at 26 pictures per second may have to wait for.
    let three = times
        .windows(3)
        .map(|t| t.iter().map(|(time, _)| time).sum());
    let three = three.fold(0.0, f64::max);
    times.sort_by(|a, b| a.0.total_cmp(&b.0));
    let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize].0;
    let (longest, tick) = times[times.len() - 1];
    println!(
        "{threads} threads: median {:.2} ms, 99th percentile {:.2} ms, maximum {longest:.2} ms in tick {tick}",
        at(0.5),
        at(0.99),
    );
    println!(
        "{} particles at the end, {:.1} walkers on average, at least {fewest}, {} crates at the end",
        sim.liquid().positions().len(),
        walkers as f64 / times.len() as f64,
        sim.crates().len(),
    );
    println!("slowest three ticks in a row: {three:.2} ms");
    // In runs of the same scene, a slow tick that repeats is ours. Another one is not.
    let slowest = times.iter().rev().take(10);
    let slowest: Vec<String> = slowest
        .map(|(ms, tick)| format!("{tick} ({ms:.2})"))
        .collect();
    println!("slowest ticks, with their ms: {}", slowest.join(", "));
    println!("spawned {}, lost {}", sim.spawned(), sim.lost());
    Ok(())
}
