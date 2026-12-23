//! Runs the gates of the feasibility spike and prints every measured value.
//!
//! `gates f1|f2|f4|f5|f6|f7|f8|trace ...`, see `README.md`.

use sim::gates::{self, Check};
use sim::scenes;
use std::fs;
use std::process::{Command, ExitCode, Stdio};
use std::time::Instant;

const TICKS: u32 = 3600;
const THREADS: usize = 4;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |i: usize, default: usize| args.get(i).map_or(default, |a| a.parse().unwrap());
    let pass = match args.first().copied() {
        Some("f1") => f1(args.get(1).copied()),
        Some("f2") => f2(number(1, 3), number(2, THREADS)),
        Some("f4") => {
            let mut checks = gates::floating(THREADS).0;
            checks.extend([
                gates::sinking(40.0, 2.0, THREADS),
                gates::sinking(12.0, 2.0, THREADS),
            ]);
            checks.extend(gates::slight_differences(THREADS));
            checks.push(gates::current(THREADS));
            report("F4", checks)
        }
        Some("f5") => report("F5", gates::floating(THREADS).1),
        Some("f6") => {
            let mut checks = gates::containment(THREADS);
            checks.push(gates::depth_kept(THREADS));
            report("F6", checks)
        }
        Some("f7") => report("F7", gates::terrain(THREADS)),
        Some("f8") => {
            let mut checks = gates::group_throw();
            checks.extend([gates::crater_recovery(), gates::impacts()]);
            checks.extend(gates::walker_collisions());
            report("F8", checks)
        }
        // trace <file> <threads> <ticks> [late]: writes the state hash of every tick.
        Some("trace") => {
            let late = args.get(4) == Some(&"late");
            let hashes = gates::trace(number(2, THREADS), number(3, TICKS as usize) as u32, late);
            fs::write(args[1], hashes).expect("writing the trace");
            true
        }
        _ => {
            eprintln!(
                "usage: gates f1 [viewer trace] | f2 [runs] [threads] | f4 | f5 | f6 | f7 | f8"
            );
            return ExitCode::from(2);
        }
    };
    if pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn report(gate: &str, checks: Vec<Check>) -> bool {
    for c in &checks {
        let verdict = if c.pass { "PASS" } else { "FAIL" };
        println!(
            "{gate} {verdict}  {}: {}  (limit: {})",
            c.name, c.value, c.limit
        );
    }
    checks.iter().all(|c| c.pass)
}

/// Repeatability across processes, thread counts and, with a trace from the viewer, a window.
fn f1(viewer: Option<&str>) -> bool {
    let ticks: usize = std::env::var("F1_TICKS").map_or(TICKS as usize, |v| v.parse().unwrap());
    let folder = std::env::temp_dir().join(format!("physics-f1-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("creating a temporary folder");
    let mut runs: Vec<(String, usize, bool)> = (1..=10)
        .map(|i| (format!("process {i} of 10, 4 threads"), 4, false))
        .collect();
    runs.extend([1, 16].map(|t| (format!("{t} threads"), t, false)));
    runs.push(("one action one tick late".into(), 4, true));
    let exe = std::env::current_exe().expect("own path");
    let mut traces = vec![];
    for (batch, group) in runs.chunks(3).enumerate() {
        let children: Vec<_> = group
            .iter()
            .enumerate()
            .map(|(k, (_, threads, late))| {
                let file = folder.join(format!("{batch}-{k}"));
                let mut command = Command::new(&exe);
                command
                    .arg("trace")
                    .arg(&file)
                    .args([threads.to_string(), ticks.to_string()]);
                if *late {
                    command.arg("late");
                }
                (
                    file,
                    command
                        .stdin(Stdio::null())
                        .spawn()
                        .expect("starting a process"),
                )
            })
            .collect();
        for (file, mut child) in children {
            assert!(
                child.wait().expect("waiting").success(),
                "a traced process failed"
            );
            traces.push(fs::read(file).expect("reading a trace"));
        }
    }
    fs::remove_dir_all(&folder).expect("removing the temporary folder");
    let first = &traces[0];
    assert_eq!(first.len(), ticks * 8);
    let last = u64::from_le_bytes(first[first.len() - 8..].try_into().unwrap());
    println!("F1 reference: {ticks} ticks, hash of the last tick {last:016x}");
    let mut pass = true;
    let mut compare = |name: &str, trace: &[u8], expect_equal: bool| {
        let difference = gates::first_difference(first, trace);
        let good = difference.is_none() == expect_equal;
        pass &= good;
        let verdict = if good { "PASS" } else { "FAIL" };
        let text = difference.map_or("equal at every tick".into(), |t| {
            format!("differs at tick {t}")
        });
        println!("F1 {verdict}  {name}: {text}");
    };
    for ((name, _, late), trace) in runs.iter().zip(&traces).skip(1) {
        compare(name, trace, !late);
    }
    match viewer {
        Some(path) => compare(
            "viewer window",
            &fs::read(path).expect("reading the trace"),
            true,
        ),
        None => println!("F1 ----  viewer window: not compared, no trace given"),
    }
    pass
}

/// Cost of a tick in the reference scene.
fn f2(runs: usize, threads: usize) -> bool {
    let mut pass = true;
    for run in 1..=runs {
        let (mut sim, script) = scenes::reference(threads);
        let mut times = Vec::with_capacity(TICKS as usize);
        let mut most_thrown = 0;
        for tick in 0..TICKS {
            let actions = scenes::actions_at(&script, tick);
            let start = Instant::now();
            sim.step(&actions);
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            let thrown =
                |w: &&sim::simulation::Walker| matches!(w, sim::simulation::Walker::Thrown { .. });
            most_thrown = most_thrown.max(sim.walkers.iter().filter(thrown).count());
        }
        let slowest = (0..times.len())
            .max_by(|a, b| times[*a].total_cmp(&times[*b]))
            .unwrap();
        times.sort_by(f64::total_cmp);
        let at = |share: f64| times[((times.len() as f64 * share).ceil() as usize).max(1) - 1];
        let (p99, max) = (at(0.99), at(1.0));
        let good = p99 <= 8.0 && max <= 16.0;
        pass &= good;
        println!(
            "F2 {}  run {run}, {threads} threads: p50 {:.2} ms, p99 {p99:.2} ms, max {max:.2} ms at \
             tick {slowest}  (limit: p99 8.0 ms, max 16.0 ms)  particles {}, crates {}, walkers {}, \
             most thrown at once {most_thrown}",
            if good { "PASS" } else { "FAIL" },
            at(0.5),
            sim.liquid.len(),
            sim.crates.len(),
            sim.walkers.len(),
        );
    }
    pass
}
