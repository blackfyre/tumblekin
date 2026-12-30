//! Sessions of play: a recording and the state hash after every tick.

use crate::Outcome;
use sim::replay::Recording;
use sim::{Action, CrateKind, Level, Simulation, Skill, State, reference};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Session {
    pub recording: Recording,
    pub folder: PathBuf,
    hashes: Vec<u64>,
}

impl Session {
    pub fn open(folder: &str) -> Outcome<Self> {
        let folder = PathBuf::from(folder);
        let hashes = fs::read_to_string(folder.join("hashes"))?;
        let hashes = hashes.lines().map(|line| u64::from_str_radix(line, 16));
        Ok(Self {
            recording: Recording::parse(&fs::read(folder.join("session"))?)?,
            hashes: hashes.collect::<Result<_, _>>()?,
            folder,
        })
    }

    pub fn name(&self) -> String {
        let name = self.folder.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    pub fn file(&self, tick: u32, way: &str) -> PathBuf {
        self.folder.join(format!("{tick}.{way}"))
    }

    pub fn start(&self, threads: usize) -> Simulation {
        let level = Level::find(&self.recording.level).expect("a level of this build");
        Simulation::new(&level, self.recording.seed, threads)
    }

    pub fn actions(&self, tick: u32) -> Vec<Action> {
        self.recording.at(tick).collect()
    }

    /// Whether the state is the one that the session had at the same tick.
    pub fn expect(&self, sim: &Simulation) -> Result<(), String> {
        let tick = sim.tick();
        match self.hashes.get(tick as usize) {
            None => Err(format!("the session ends before tick {tick}")),
            Some(hash) if *hash == sim.hash() => Ok(()),
            Some(_) => Err(format!("DIFFERENT after tick {tick}")),
        }
    }
}

/// The stored solution of the practice level.
pub fn solution() -> Outcome<Recording> {
    let bytes = include_bytes!("../../../crates/sim/tests/sandbox.replay");
    Ok(Recording::parse(bytes)?)
}

pub fn record(scene: &str, ticks: u32, folder: &str) -> Outcome {
    let solution = solution()?;
    let level = match scene {
        "practice" => Level::sandbox(),
        "reference" => reference::level(),
        _ => return Err("the scene is practice or reference".into()),
    };
    let mut recording = Recording::new(&level, 0);
    let mut sim = Simulation::new(&level, 0, 4);
    let mut hashes = format!("{:016x}\n", sim.hash());
    for tick in 0..ticks {
        if tick % 3600 == 0 {
            eprintln!("{scene}: tick {tick} of {ticks}, {}", words(&sim));
        }
        let actions = match scene {
            "reference" => reference::actions(tick),
            _ if tick < solution.ticks() => solution.at(tick).collect(),
            _ => play(&sim),
        };
        recording.note(&actions);
        sim.step(&actions);
        writeln!(hashes, "{:016x}", sim.hash())?;
    }
    fs::create_dir_all(folder)?;
    fs::write(Path::new(folder).join("session"), recording.to_text()?)?;
    fs::write(Path::new(folder).join("hashes"), hashes)?;
    println!("{scene}: recorded {ticks} ticks, {}", words(&sim));
    Ok(())
}

/// After the stored solution of the practice level: up to 25 walkers, and every tool in turn.
fn play(sim: &Simulation) -> Vec<Action> {
    let tick = sim.tick();
    let mut actions = vec![];
    if tick.is_multiple_of(45) && sim.walkers().len() < 25 {
        actions.push(Action::Spawn);
    }
    if tick % 600 == 300 {
        actions.push(Action::Fire);
    }
    // The way of the walkers leads through the meadow, over the catapult and past the pool.
    let on_foot = |from: f32, to: f32| {
        let mut walkers = sim.walkers().iter();
        walkers.find(|w| w.state == State::Walk && (from..to).contains(&w.feet.x))
    };
    let skill = match tick % 1500 {
        200 => on_foot(230.0, 420.0).map(|w| (w.id, Skill::Dig)),
        500 => on_foot(640.0, 800.0).map(|w| (w.id, Skill::Bridge)),
        800 | 900 => on_foot(200.0, 560.0).map(|w| (w.id, Skill::Swim)),
        1100 => on_foot(640.0, 800.0).map(|w| (w.id, Skill::Block)),
        _ => None,
    };
    actions.extend(skill.map(|(walker, skill)| Action::Assign { walker, skill }));
    if tick % 1500 == 1300 {
        let blocks = |w: &&sim::Walker| w.state == State::Block;
        let walkers = sim.walkers().iter().filter(blocks);
        actions.extend(walkers.map(|w| Action::Release { walker: w.id }));
    }
    if tick % 1200 == 1000 {
        let kind = if tick % 2400 == 1000 {
            CrateKind::Light
        } else {
            CrateKind::Heavy
        };
        let x = 595 + (tick / 1200 % 3) as i32 * 10;
        actions.push(Action::Crate { kind, x, y: 240 });
    }
    if tick % 900 < 5 {
        let y = 230 + 8 * (tick % 900) as i32;
        actions.push(Action::Pour { x: 604, y });
    }
    actions
}

pub fn words(sim: &Simulation) -> String {
    let count = |test: fn(&State) -> bool| {
        let walkers = sim.walkers().iter();
        walkers.filter(|w| test(&w.state)).count()
    };
    let bodies = count(|s| matches!(s, State::Body { .. }));
    let fastest = sim.liquid().velocities().iter().map(|v| v.length());
    let asleep = sim.crates().iter().filter(|c| sim.crate_sleeps(c)).count();
    format!(
        "{} walkers ({bodies} bodies, {} swim, {} dig, {} bridge, {} block, {} fall), {} rescued, \
         {} lost, {} crates ({asleep} asleep), {} particles (fastest {:.0}), arm {}",
        sim.walkers().len(),
        sim.walkers().iter().filter(|w| w.swims()).count(),
        count(|s| matches!(s, State::Dig { .. })),
        count(|s| matches!(s, State::Bridge { .. })),
        count(|s| matches!(s, State::Block)),
        count(|s| matches!(s, State::Fall { .. })),
        sim.rescued(),
        sim.lost(),
        sim.crates().len(),
        sim.liquid().positions().len(),
        fastest.fold(0.0, f32::max),
        sim.catapult().map_or("none", |c| c.phase_name()),
    )
}

pub fn events(session: &Session) -> Outcome {
    let mut sim = session.start(4);
    for tick in 0..session.recording.ticks() {
        let actions = session.actions(tick);
        let phase = sim.catapult().map(|c| c.phase_name());
        let shown = actions.iter().any(|a| *a != Action::Spawn);
        sim.step(&actions);
        let turned = phase != sim.catapult().map(|c| c.phase_name());
        if shown || turned || tick % 100 == 0 {
            let done: Vec<_> = actions.iter().filter(|a| **a != Action::Spawn).collect();
            println!("after {}: {done:?} {}", tick + 1, words(&sim));
        }
    }
    Ok(())
}
