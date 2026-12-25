//! Measures full load on a device, in three parts. Each prints to the standard output.
//!
//! `stress ticks | draw | heat [share]`
//!
//! - `ticks`: the time of a tick by load and by number of threads, and how it is divided.
//! - `draw`: the time in which the game composes a picture, without showing it.
//! - `heat`: full load for three minutes, by half minutes.
//!
//! Every measurement ends after a fixed time, however slow the device is. `share` shortens all of
//! them, for a trial. It opens no window and changes no setting.

// The game's own drawing. The library `game` also holds the window and needs Bevy, which cannot
// be built for the device, so the files that need no window are compiled here a second time.
// They are formatted where they belong.
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../../../crates/game/src"]
mod game {
    pub mod camera;
    pub mod effects;
    pub mod library;
    pub mod menu;
    pub mod painter;
    pub mod play;
    pub mod replay_file;
    pub mod scenery;
    pub mod settings;
    pub mod strip;
}
// Those files know each other by these names.
use game::{camera, effects, library, menu, painter, play, replay_file, scenery, settings, strip};
/// The only thing that those files need from the window. Equal to `crates/game/src/screen.rs`.
mod screen {
    pub const MAX_ZOOM: u32 = 6;
}
mod device;
mod draw_part;
mod progress;

use progress::Progress;
use sim::{Part, Simulation};
use std::error::Error;
use std::os::fd::AsFd;
use std::time::{Duration, Instant};
use stress::{Load, Summary};

/// Ticks of the scene that count. A fast machine stops here, so that it measures the same part of
/// the scene as a slow one, as far as the slow one gets.
const TICKS: usize = 300;
/// Longest time for one load.
const EACH: Duration = Duration::from_secs(13);
const HEAT: Duration = Duration::from_secs(180);
const HALF_MINUTE: Duration = Duration::from_secs(30);

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let (part, share) = match words[..] {
        [part] => (part, 1.0),
        [part, share] => (part, share.parse::<f64>()?),
        _ => return Err("usage: stress ticks | draw | heat [share]".into()),
    };
    if !(0.001..=1.0).contains(&share) {
        return Err("the share is not between 0.001 and 1".into());
    }
    match part {
        "ticks" => {
            end_after(210);
            ticks(share);
        }
        "draw" => {
            end_after(150);
            draw_part::run(share)?;
        }
        "heat" => {
            end_after(210);
            heat(share);
        }
        _ => return Err("the part is ticks, draw or heat".into()),
    }
    Ok(())
}

/// Ends the program if something hangs, so that the device returns to its menu.
fn end_after(seconds: u64) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(seconds));
        println!("STOPPED: this part took more than {seconds} s");
        keep();
        std::process::exit(3);
    });
}

/// Writes what was printed to the card, so that a crash of the device loses little.
fn keep() {
    // The standard output is not always a file, and then there is nothing to do.
    if let Ok(out) = std::io::stdout().as_fd().try_clone_to_owned() {
        let _ = std::fs::File::from(out).sync_data();
    }
}

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

// ── Ticks ───────────────────────────────────────────────────────────────

/// Liquid, bodies, walkers and the rest.
type Parts = [f64; 4];

/// One tick of the scene: milliseconds as a whole and by part.
fn tick(sim: &mut Simulation, load: Load) -> (f64, Parts) {
    let actions = load.actions(sim);
    let mut parts = [0.0; 4];
    let start = Instant::now();
    let mut last = start;
    sim.step_in_parts(&actions, |part| {
        let now = Instant::now();
        let i = match part {
            Part::Liquid => 0,
            Part::Bodies => 1,
            Part::Walkers => 2,
            Part::Rest => 3,
        };
        parts[i] += ms(now - last);
        last = now;
    });
    (ms(start.elapsed()), parts)
}

fn ticks(share: f64) {
    println!("== 1. Time of a tick, in ms ==");
    println!("Full speed needs 60 ticks in a second: 16.7 ms each, before drawing.");
    println!("Walkers and particles are the actual numbers on average. Parts are averages.");
    println!(
        "threads walkers particles crates | median    99%    max three-in-a-row | liquid bodies walkers rest | ticks | MHz"
    );
    let four = |walkers, particles| (4, Load::new(walkers, particles));
    let loads = [
        (4, Load::FULL),
        (2, Load::FULL),
        (1, Load::FULL),
        four(100, 2500),
        four(100, 1000),
        four(100, 0),
        four(50, 2500),
        four(50, 1000),
        four(25, 5000),
        four(25, 2500),
        four(25, 1000),
        four(25, 0),
        four(10, 1000),
    ];
    let mut progress = Progress::new(2);
    for (i, (threads, load)) in loads.into_iter().enumerate() {
        row(threads, load, share, |ticks| {
            let line = || {
                format!(
                    "Load {} of {}, step {ticks} of {TICKS}.",
                    i + 1,
                    loads.len()
                )
            };
            let done = i as f64 + ticks as f64 / TICKS as f64;
            progress.show(line, done / loads.len() as f64);
        });
        keep();
    }
    progress.report();
}

/// `between` is called before each tick, outside the measured time, with the number of ticks so far.
fn row(threads: usize, load: Load, share: f64, mut between: impl FnMut(usize)) {
    let mut sim = Simulation::new(&load.level(), 0, threads);
    let (mut times, mut parts) = (vec![], [0.0; 4]);
    let (mut walkers, mut particles, mut crates) = (0, 0, 0);
    let start = Instant::now();
    while times.len() < TICKS && (times.len() < 3 || start.elapsed() < EACH.mul_f64(share)) {
        between(times.len());
        let (time, of) = tick(&mut sim, load);
        times.push(time);
        for (sum, part) in parts.iter_mut().zip(of) {
            *sum += part;
        }
        walkers += sim.walkers().len();
        particles += sim.liquid().positions().len();
        crates += sim.crates().len();
    }
    let count = times.len();
    let mean = |sum: usize| sum as f64 / count as f64;
    let [liquid, bodies, rules, rest] = parts.map(|sum| sum / count as f64);
    let Summary {
        median,
        high,
        most,
        three,
    } = Summary::of(&times);
    println!(
        "{threads:7} {:7.1} {:9.0} {:6.1} | {median:6.2} {high:6.2} {most:6.2} {three:14.2} | {liquid:6.2} {bodies:6.2} {rules:7.2} {rest:4.2} | {count:5} | {}",
        mean(walkers),
        mean(particles),
        mean(crates),
        device::megahertz(),
    );
}

// ── Heat ────────────────────────────────────────────────────────────────

fn heat(share: f64) {
    println!("== 3. Full load, 4 threads. Only the screen makes a short pause every 5 seconds ==");
    println!(
        "It repeats the first {TICKS} ticks of the scene. Slowest MHz and hottest °C of about every second."
    );
    println!(
        "at the start: {} MHz, {}",
        device::megahertz(),
        device::hottest()
    );
    println!(
        "       until | median    99%    max three-in-a-row | ticks | MHz | temperature | cores"
    );
    let start = Instant::now();
    let half = HALF_MINUTE.mul_f64(share);
    let mut sim = Simulation::new(&Load::FULL.level(), 0, 4);
    let halves = (HEAT.as_secs() / HALF_MINUTE.as_secs()) as u32;
    // Rarely, because each change is a short rest for the processor.
    let mut progress = Progress::new(5);
    for part in 1..=halves {
        let (mut times, mut looked) = (vec![], Instant::now());
        let mut state = device::State::now();
        while start.elapsed() < half * part {
            let done = start.elapsed().as_secs_f64() / half.as_secs_f64();
            let line = || {
                format!(
                    "Heat, half minute {part} of {halves}, step {}.",
                    times.len()
                )
            };
            progress.show(line, done / f64::from(halves));
            if sim.tick() as usize == TICKS {
                sim = Simulation::new(&Load::FULL.level(), 0, 4);
            }
            times.push(tick(&mut sim, Load::FULL).0);
            if looked.elapsed() > Duration::from_secs(1) {
                state = state.worst(device::State::now());
                looked = Instant::now();
            }
        }
        let summary = Summary::of(&times);
        println!(
            "{:10.1} s | {:6.2} {:6.2} {:6.2} {:14.2} | {:5} | {state}",
            (half * part).as_secs_f64(),
            summary.median,
            summary.high,
            summary.most,
            summary.three,
            times.len(),
        );
        keep();
    }
    progress.report();
}
