//! Way B of the trial: a file with the whole state, in two parts.
//!
//! The lasting part says in the game's own words where everything is. A later version reads it and
//! builds the physics anew. The exact part holds what only the build that wrote it understands.

use crate::hash::Hasher;
use crate::replay::BUILD;
use crate::{Action, Simulation};
use rapier2d::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const MAGIC: &[u8] = b"tumblekin-save-trial\n";
/// Number of the lasting part's format. Format 1 stored how long a walker has been in its state,
/// format 2 stores the tick in which the state began.
pub const FORMAT: u32 = 2;

/// A number, stored as its bits, so that no reading or writing of decimals can change it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "u32", into = "u32")]
pub struct Bits(pub f32);

impl From<u32> for Bits {
    fn from(bits: u32) -> Self {
        Self(f32::from_bits(bits))
    }
}

impl From<Bits> for u32 {
    fn from(value: Bits) -> Self {
        value.0.to_bits()
    }
}

pub type Pair = [Bits; 2];

pub fn pair(v: Vector) -> Pair {
    [Bits(v.x), Bits(v.y)]
}

pub fn vector([x, y]: Pair) -> Vector {
    Vector::new(x.0, y.0)
}

/// How a rigid body lies and moves.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Motion {
    pub middle: Pair,
    /// Cosine and sine of its angle.
    pub rotation: Pair,
    pub velocity: Pair,
    pub spin: Bits,
}

impl Motion {
    pub fn of(body: &RigidBody) -> Self {
        let pose = body.position();
        Self {
            middle: pair(pose.translation),
            rotation: [Bits(pose.rotation.re), Bits(pose.rotation.im)],
            velocity: pair(body.linvel()),
            spin: Bits(body.angvel()),
        }
    }

    pub fn give_to(&self, body: &mut RigidBody) {
        let mut pose = Pose::from_translation(vector(self.middle));
        pose.rotation.re = self.rotation[0].0;
        pose.rotation.im = self.rotation[1].0;
        body.set_position(pose, true);
        body.set_linvel(vector(self.velocity), true);
        body.set_angvel(self.spin.0, true);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedCrate {
    pub size: Bits,
    pub density: Bits,
    pub motion: Motion,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SavedState {
    Walk,
    Stand,
    Fall {
        speed: Bits,
    },
    Recover {
        left: u32,
    },
    Dig {
        worked: u32,
    },
    Bridge {
        steps: u32,
        worked: u32,
        waited: u32,
    },
    Block,
    Body {
        motion: Motion,
        calm: u32,
        afloat: bool,
        pushed: Option<Bits>,
        passes: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedSwim {
    pub active: bool,
    pub clear: bool,
    pub surface: Bits,
    pub from: Bits,
    pub ticks: u32,
    pub climb: Option<(Pair, u32)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedWalker {
    pub id: u32,
    pub feet: Pair,
    pub looks_right: bool,
    pub state: SavedState,
    pub since: u32,
    pub under: u32,
    pub covered: bool,
    /// Not in files from before walkers tired: it is fresh.
    #[serde(default)]
    pub tired: u32,
    /// Not in files from before Swim: it cannot swim.
    #[serde(default)]
    pub swim: Option<SavedSwim>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SavedPhase {
    Ready,
    Up {
        left: u32,
    },
    Returning {
        left: u32,
        angle: Bits,
        doubled: u32,
    },
    Winding {
        left: u32,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedCatapult {
    pub pivot: (i32, i32),
    pub phase: SavedPhase,
    pub arm: Motion,
    /// Speed, damping and greatest force of the winch.
    pub motor: [Bits; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lasting {
    pub format: u32,
    pub level: String,
    pub seed: u64,
    pub width: usize,
    pub height: usize,
    /// Kind of ground and number of cells, row by row from the bottom.
    pub ground: Vec<(u8, u32)>,
    pub hatch: Option<Pair>,
    pub exit: Option<Pair>,
    pub tick: u32,
    pub spawned: u32,
    pub rescued: u32,
    pub lost: u32,
    pub drained: usize,
    /// Position and velocity of each particle.
    pub liquid: Vec<(Pair, Pair)>,
    pub crates: Vec<SavedCrate>,
    pub walkers: Vec<SavedWalker>,
    pub catapult: Option<SavedCatapult>,
    /// Actions that wait for the next tick, in the words of a recording.
    pub waiting: Vec<String>,
}

/// What only the same build can use. `World` is owned when read and borrowed when written.
#[derive(Serialize, Deserialize)]
pub struct Exact<World> {
    /// Hash of the state when it was saved.
    pub hash: u64,
    pub world: World,
    pub ground: Vec<Vec<ColliderHandle>>,
    pub crates: Vec<RigidBodyHandle>,
    pub walkers: Vec<Option<RigidBodyHandle>>,
    pub catapult: Option<(RigidBodyHandle, ImpulseJointHandle)>,
    pub pressures: Vec<f32>,
    /// Where the particles were at the last search. The neighbours follow from it.
    pub searched_at: Vec<Pair>,
}

/// A file, taken apart. Its exact part is still packed.
pub struct File {
    pub build: String,
    pub lasting: Vec<u8>,
    pub recording: Vec<u8>,
    pub exact: Vec<u8>,
}

impl File {
    pub fn save(
        sim: &Simulation,
        level: &str,
        recording: String,
        waiting: &[Action],
    ) -> Result<Self, String> {
        let lasting = sim.lasting(level, waiting);
        Ok(Self {
            build: BUILD.into(),
            lasting: serde_json::to_vec(&lasting).map_err(|e| e.to_string())?,
            recording: recording.into_bytes(),
            exact: postcard::to_stdvec(&sim.exact()).map_err(|e| e.to_string())?,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for part in [
            self.build.as_bytes(),
            &self.lasting,
            &self.recording,
            &self.exact,
        ] {
            bytes.extend((part.len() as u32).to_le_bytes());
            bytes.extend(part);
        }
        bytes.extend(checksum(&bytes).to_le_bytes());
        bytes
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let body = bytes.split_last_chunk::<8>();
        let (body, end) = body.ok_or("too short")?;
        if checksum(body) != u64::from_le_bytes(*end) {
            return Err("damaged".into());
        }
        let mut rest = body.strip_prefix(MAGIC).ok_or("not a saved game")?;
        let mut part = || -> Option<Vec<u8>> {
            let (length, after) = rest.split_first_chunk::<4>()?;
            let (part, after) = after.split_at_checked(u32::from_le_bytes(*length) as usize)?;
            rest = after;
            Some(part.to_vec())
        };
        let mut part = || part().ok_or_else(|| String::from("incomplete"));
        Ok(Self {
            build: String::from_utf8(part()?).map_err(|e| e.to_string())?,
            lasting: part()?,
            recording: part()?,
            exact: part()?,
        })
    }

    /// Reads the lasting part and turns an older format into the present one.
    pub fn lasting(&self) -> Result<Lasting, String> {
        let mut value: Value = serde_json::from_slice(&self.lasting).map_err(|e| e.to_string())?;
        match value["format"].as_u64() {
            Some(1) => from_format_1(&mut value)?,
            Some(format) if format == u64::from(FORMAT) => {}
            other => return Err(format!("unknown format {other:?}")),
        }
        serde_json::from_value(value).map_err(|e| e.to_string())
    }

    /// The state as a later version builds it: from the lasting part alone.
    pub fn load_lasting(&self, threads: usize) -> Result<(Simulation, Vec<Action>), String> {
        Simulation::from_lasting(&self.lasting()?, threads)
    }

    /// The state exactly as it was. Only the build that wrote the file can do this.
    pub fn load(&self, threads: usize) -> Result<(Simulation, Vec<Action>), String> {
        if self.build != BUILD {
            return Err("another build wrote this file".into());
        }
        let (mut sim, waiting) = self.load_lasting(threads)?;
        let exact: Exact<PhysicsWorld> =
            postcard::from_bytes(&self.exact).map_err(|e| e.to_string())?;
        let hash = exact.hash;
        sim.make_exact(exact)?;
        if sim.hash() != hash {
            return Err("the state hash differs".into());
        }
        Ok((sim, waiting))
    }
}

fn checksum(bytes: &[u8]) -> u64 {
    let mut hasher = Hasher::new();
    hasher.bytes(bytes);
    hasher.finish()
}

/// The step from format 1 to format 2.
fn from_format_1(value: &mut Value) -> Result<(), String> {
    let tick = value["tick"].as_u64().ok_or("no tick")?;
    for walker in value["walkers"].as_array_mut().ok_or("no walkers")? {
        let walker = walker.as_object_mut().ok_or("not a walker")?;
        let lasted = walker.remove("lasted").and_then(|v| v.as_u64());
        let since = tick.checked_sub(lasted.ok_or("no duration")?);
        walker.insert("since".into(), since.ok_or("too long")?.into());
    }
    value["format"] = FORMAT.into();
    Ok(())
}
