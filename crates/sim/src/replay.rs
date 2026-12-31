//! Recordings of what the player did, as text. Playing one gives the same state in every tick.
//!
//! Reading and writing files is the game's part. A file can come from another person, so
//! [`Recording::parse`] trusts nothing in it.

use crate::hash::Hasher;
use crate::level::Level;
use crate::simulation::{Action, CrateKind};
use crate::walker::Skill;
use std::fmt::{self, Write};
use std::str::FromStr;

/// Largest recording in bytes, enough for about 200,000 actions.
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
/// Longest recording: 24 hours.
const MAX_TICKS: u32 = 24 * 60 * 60 * crate::simulation::TICKS_PER_SECOND;
const FORMAT: &str = "tumblekin-replay 1";

/// This program's identity: commit, hash of the lockfile, hash of the simulation's sources,
/// compiler and build profile.
pub const BUILD: &str = env!("BUILD_ID");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    /// Identity of the build that made it.
    pub build: String,
    pub level: String,
    pub seed: u64,
    ticks: u32,
    actions: Vec<(u32, Action)>,
}

/// Why a recording cannot be used. The text is meant for the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsuitable {
    TooLarge,
    /// Not a recording, or one with a newer format.
    UnknownFormat,
    /// Shortened or altered.
    Damaged,
    OtherBuild,
    UnknownLevel,
}

impl fmt::Display for Unsuitable {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "This replay is too large.",
            Self::UnknownFormat => "This file is not a replay that this game can read.",
            Self::Damaged => "This replay is damaged.",
            Self::OtherBuild => "This replay belongs to another build of the game.",
            Self::UnknownLevel => "This replay is for a level that this game does not have.",
        })
    }
}

impl std::error::Error for Unsuitable {}

impl Recording {
    /// Starts a recording for a level that has just been started.
    pub fn new(level: &Level, seed: u64) -> Self {
        Self {
            build: BUILD.into(),
            level: level.name.into(),
            seed,
            ticks: 0,
            actions: vec![],
        }
    }

    /// Notes the actions of the next tick. Must be called for every tick, also without actions.
    pub fn note(&mut self, actions: &[Action]) {
        let tick = self.ticks;
        self.actions.extend(actions.iter().map(|a| (tick, *a)));
        self.ticks += 1;
    }

    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    /// The actions of one tick, in order.
    pub fn at(&self, tick: u32) -> impl Iterator<Item = Action> {
        let first = self.actions.partition_point(|(at, _)| *at < tick);
        let rest = self.actions[first..].iter();
        rest.take_while(move |(at, _)| *at == tick).map(|(_, a)| *a)
    }

    /// The actions of each tick, in order.
    pub fn play(&self) -> impl Iterator<Item = Vec<Action>> {
        (0..self.ticks).map(|tick| self.at(tick).collect())
    }

    /// Writes the recording as text. Fails when it would be too large to be read again.
    pub fn to_text(&self) -> Result<String, Unsuitable> {
        let Self {
            build, level, seed, ..
        } = self;
        let mut text = format!(
            "{FORMAT}\nbuild {build}\nlevel {level}\nseed {seed}\nticks {}\nactions {}\n",
            self.ticks,
            self.actions.len()
        );
        for (tick, action) in &self.actions {
            // Writing to a string cannot fail.
            let _ = writeln!(text, "{tick} {}", Words(*action));
        }
        let _ = writeln!(text, "end {:016x}", checksum(&text));
        if text.len() > MAX_BYTES || self.ticks > MAX_TICKS {
            return Err(Unsuitable::TooLarge);
        }
        Ok(text)
    }

    /// Reads a recording completely before anything of it is used.
    pub fn parse(bytes: &[u8]) -> Result<Self, Unsuitable> {
        use Unsuitable::Damaged;
        if bytes.len() > MAX_BYTES {
            return Err(Unsuitable::TooLarge);
        }
        let first = format!("{FORMAT}\n");
        if !bytes.starts_with(first.as_bytes()) {
            return Err(Unsuitable::UnknownFormat);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| Damaged)?;
        // The last line holds the checksum of everything before it.
        let body = text.strip_suffix('\n').ok_or(Damaged)?;
        let (body, end) = body.split_at(body.rfind('\n').ok_or(Damaged)? + 1);
        if end != format!("end {:016x}", checksum(body)) {
            return Err(Damaged);
        }
        let mut lines = body.lines().skip(1);
        let mut value = |name: &str| {
            let line = lines.next().ok_or(Damaged)?;
            let value = line.strip_prefix(name).ok_or(Damaged)?;
            value.strip_prefix(' ').ok_or(Damaged)
        };
        let build = value("build")?.to_owned();
        let level = value("level")?.to_owned();
        let seed = number(value("seed")?)?;
        let ticks = number(value("ticks")?)?;
        let count: usize = number(value("actions")?)?;
        let actions = lines.map(action).collect::<Result<Vec<_>, _>>()?;
        let ordered = actions.is_sorted_by_key(|(tick, _)| *tick);
        let inside = actions.last().is_none_or(|(tick, _)| *tick < ticks);
        if ticks > MAX_TICKS || count != actions.len() || !ordered || !inside {
            return Err(Damaged);
        }
        Ok(Self {
            build,
            level,
            seed,
            ticks,
            actions,
        })
    }

    /// The level to play it on, if this build made it. Only then is the playback exact.
    pub fn suitable_level(&self) -> Result<Level, Unsuitable> {
        if self.build != BUILD {
            return Err(Unsuitable::OtherBuild);
        }
        Level::find(&self.level).ok_or(Unsuitable::UnknownLevel)
    }
}

fn checksum(text: &str) -> u64 {
    let mut hasher = Hasher::new();
    hasher.bytes(text.as_bytes());
    hasher.finish()
}

fn number<T: FromStr>(word: &str) -> Result<T, Unsuitable> {
    word.parse().map_err(|_| Unsuitable::Damaged)
}

/// An action in the words of the file.
struct Words(Action);

impl fmt::Display for Words {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.0 {
            Action::Spawn => write!(f, "spawn"),
            Action::Crate { kind, x, y } => {
                let kind = match kind {
                    CrateKind::Light => "light",
                    CrateKind::Heavy => "heavy",
                };
                write!(f, "crate {kind} {x} {y}")
            }
            Action::Pour { x, y } => write!(f, "pour {x} {y}"),
            Action::Carve { x, y, radius } => write!(f, "carve {x} {y} {radius}"),
            Action::Fire => write!(f, "fire"),
            Action::Bucket => write!(f, "bucket"),
            Action::Clear => write!(f, "clear"),
            Action::Assign { walker, skill } => {
                let skill = match skill {
                    Skill::Dig => "dig",
                    Skill::Bridge => "bridge",
                    Skill::Block => "block",
                    Skill::Swim => "swim",
                    Skill::SoftLanding => "soft-landing",
                    Skill::Tunnel => "tunnel",
                };
                write!(f, "assign {walker} {skill}")
            }
            Action::Release { walker } => write!(f, "release {walker}"),
        }
    }
}

/// Reads a line such as `120 carve 40 60 8`.
fn action(line: &str) -> Result<(u32, Action), Unsuitable> {
    let words: Vec<&str> = line.splitn(6, ' ').collect();
    let (tick, words) = words.split_first().ok_or(Unsuitable::Damaged)?;
    let action = match *words {
        ["spawn"] => Action::Spawn,
        ["crate", kind, x, y] => Action::Crate {
            kind: match kind {
                "light" => CrateKind::Light,
                "heavy" => CrateKind::Heavy,
                _ => return Err(Unsuitable::Damaged),
            },
            x: number(x)?,
            y: number(y)?,
        },
        ["pour", x, y] => Action::Pour {
            x: number(x)?,
            y: number(y)?,
        },
        ["carve", x, y, radius] => Action::Carve {
            x: number(x)?,
            y: number(y)?,
            radius: number(radius)?,
        },
        ["fire"] => Action::Fire,
        ["bucket"] => Action::Bucket,
        ["clear"] => Action::Clear,
        ["assign", walker, skill] => Action::Assign {
            walker: number(walker)?,
            skill: match skill {
                "dig" => Skill::Dig,
                "bridge" => Skill::Bridge,
                "block" => Skill::Block,
                "swim" => Skill::Swim,
                "soft-landing" => Skill::SoftLanding,
                "tunnel" => Skill::Tunnel,
                _ => return Err(Unsuitable::Damaged),
            },
        },
        ["release", walker] => Action::Release {
            walker: number(walker)?,
        },
        _ => return Err(Unsuitable::Damaged),
    };
    Ok((number(tick)?, action))
}
