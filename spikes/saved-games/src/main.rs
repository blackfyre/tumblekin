//! The trial for saved games. `README.md` names the commands in their order.

mod old_files;
mod session;
mod settle;

use session::{Session, words};
use sim::replay::Recording;
use sim::save::File;
use sim::{Action, Simulation};
use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

const USAGE: &str = "usage: trial
  record <practice | reference> <ticks> <folder>  write a session with the hash of every tick
  events <folder>                                 list what happens in it, to choose moments
  save <folder> <tick>...                         save at these ticks, in both ways
  resume <folder> <tick> <a | b> <threads> <ticks>  load in this new process and compare
  sweep <folder> <first> <last> <step> <ticks>    save and load at many ticks, in one process
  time <folder> <tick>                            time saving and loading once
  settle <folder> <tick>...                       load the lasting part only, and watch 60 ticks
  old <folder> <tick>                             read files as older versions would have made them
  foreign <folder of another build> <tick>...     read files of another build";

fn main() -> Outcome {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["record", scene, ticks, folder] => session::record(scene, ticks.parse()?, folder),
        ["events", folder] => session::events(&Session::open(folder)?),
        ["save", folder, ref ticks @ ..] => save(&Session::open(folder)?, &numbers(ticks)?),
        ["resume", folder, tick, way, threads, ticks] => {
            let (tick, threads, ticks) = (tick.parse()?, threads.parse()?, ticks.parse()?);
            resume(&Session::open(folder)?, tick, way, threads, ticks)
        }
        ["sweep", folder, first, last, step, ticks] => {
            let moments = (first.parse()?..=last.parse()?).step_by(step.parse()?);
            sweep(&Session::open(folder)?, moments, ticks.parse()?)
        }
        ["time", folder, tick] => time(&Session::open(folder)?, tick.parse()?),
        ["settle", folder, ref ticks @ ..] => {
            settle::settle(&Session::open(folder)?, &numbers(ticks)?)
        }
        ["old", folder, tick] => old_files::old(&Session::open(folder)?, tick.parse()?),
        ["foreign", folder, ref ticks @ ..] => {
            old_files::foreign(&Session::open(folder)?, &numbers(ticks)?)
        }
        _ => Err(USAGE.into()),
    }
}

fn numbers(words: &[&str]) -> Outcome<Vec<u32>> {
    Ok(words.iter().map(|w| w.parse()).collect::<Result<_, _>>()?)
}

fn save(session: &Session, moments: &[u32]) -> Outcome {
    let mut sim = session.start(4);
    let last = moments.iter().max().ok_or("name at least one tick")?;
    for tick in 0..=*last {
        if moments.contains(&tick) {
            // The actions of the next tick wait, as if they had been given during a pause.
            let waiting: Vec<Action> = session.recording.at(tick).collect();
            let recording = session.recording.until(tick).to_text()?;
            let file = File::save(&sim, &session.recording.level, recording.clone(), &waiting)?;
            let bytes = file.to_bytes();
            fs::write(session.file(tick, "b"), &bytes)?;
            fs::write(session.file(tick, "a"), &recording)?;
            println!(
                "tick {tick}: A {} bytes. B {} bytes: lasting {}, exact {}, recording {}",
                recording.len(),
                bytes.len(),
                file.lasting.len(),
                file.exact.len(),
                file.recording.len(),
            );
        }
        sim.step(&session.actions(tick));
    }
    Ok(())
}

/// Way A: plays the actions again.
fn load_a(path: &Path, threads: usize) -> Outcome<Simulation> {
    let recording = Recording::parse(&fs::read(path)?)?;
    let level = recording.suitable_level()?;
    let mut sim = Simulation::new(&level, recording.seed, threads);
    for actions in recording.play() {
        sim.step(&actions);
    }
    Ok(sim)
}

/// Way B: reads the state.
fn load_b(path: &Path, threads: usize) -> Outcome<(Simulation, Vec<Action>)> {
    Ok(File::parse(&fs::read(path)?)?.load(threads)?)
}

fn resume(session: &Session, tick: u32, way: &str, threads: usize, ticks: u32) -> Outcome {
    let path = session.file(tick, way);
    let (mut sim, first) = match way {
        "a" => (load_a(&path, threads)?, session.actions(tick)),
        "b" => load_b(&path, threads)?,
        _ => return Err(USAGE.into()),
    };
    let what = format!("{} {way}, tick {tick}, {threads} threads", session.name());
    session.expect(&sim).map_err(|e| format!("{what}: {e}"))?;
    for next in tick..tick + ticks {
        if next == tick {
            sim.step(&first);
        } else {
            sim.step(&session.actions(next));
        }
        session.expect(&sim).map_err(|e| format!("{what}: {e}"))?;
    }
    println!("{what}: equal at loading and in {ticks} ticks");
    Ok(())
}

/// Looks for a moment that nobody thought of.
fn sweep(session: &Session, moments: impl Iterator<Item = u32>, ticks: u32) -> Outcome {
    let mut sim = session.start(4);
    let (mut count, mut different) = (0, vec![]);
    for moment in moments {
        while sim.tick() < moment {
            let tick = sim.tick();
            sim.step(&session.actions(tick));
        }
        let file = File::save(&sim, &session.recording.level, String::new(), &[])?;
        let (mut loaded, _) = File::parse(&file.to_bytes())?.load(4)?;
        for tick in moment..moment + ticks {
            loaded.step(&session.actions(tick));
            if let Err(error) = session.expect(&loaded) {
                different.push(format!("saved in tick {moment}: {error}"));
                break;
            }
        }
        count += 1;
    }
    println!(
        "{}: {count} moments, {} of them differ within {ticks} ticks",
        session.name(),
        different.len()
    );
    different.iter().for_each(|line| println!("  {line}"));
    Ok(())
}

fn time(session: &Session, tick: u32) -> Outcome {
    let ms = |start: Instant| start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let (sim, waiting) = load_b(&session.file(tick, "b"), 4)?;
    let load = ms(start);
    session.expect(&sim)?;

    let start = Instant::now();
    let recording = session.recording.until(tick).to_text()?;
    let bytes = File::save(&sim, &session.recording.level, recording, &waiting)?.to_bytes();
    let pack = ms(start);
    let target = session.file(tick, "again");
    let start = Instant::now();
    let mut file = fs::File::create(&target)?;
    std::io::Write::write_all(&mut file, &bytes)?;
    file.sync_all()?;
    let write = ms(start);
    fs::remove_file(target)?;
    println!(
        "{} tick {tick}: load {load:.1} ms, pack {pack:.1} ms, write to disk {write:.1} ms ({})",
        session.name(),
        words(&sim),
    );
    Ok(())
}
