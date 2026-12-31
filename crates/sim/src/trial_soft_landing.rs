//! The trial level for Soft landing. It teaches one thing: a long fall ends the way of a walker, and
//! one that has Soft landing survives it from any height.
//!
//! The layout is a proposal. All ground is rock, so nothing can be dug. From left to right: a ledge
//! with the hatch, and a floor 180 cells below it with the exit. Without help a walker hits the floor
//! at about 238 cells per second, and 207 kill it. A bridge does not help: from the ledge it leads
//! higher, and from the floor it rises by 24 cells, which leaves a fall of 156.
//!
//! The way is 400 cells long. It stands so that all of it is in view at 1920 x 1080 when the level
//! opens, from the ledge down to the exit.
//!
//! The goal is 8 of 10 walkers. A level cannot state a goal yet, so `crates/sim/tests/solution.rs`
//! states it. The supply is enough for one Soft landing for each walker, and leaves a bridge and a
//! blocker for other attempts.

use crate::level::Level;
use crate::supply::{Item, Supply};
use crate::terrain::Material::{Empty, Rock};
use crate::walker::Skill;
use rapier2d::prelude::Vector;
use std::ops::Range;

pub(crate) const NAME: &str = "trial-soft-landing";
const WIDTH: usize = 1024;
const HEIGHT: usize = 512;

const FLOOR: usize = 220;
const LEDGE: usize = FLOOR + 180;
const CEILING: usize = LEDGE + 60;

/// Columns above the ledge, and of the open space beside it.
const ROOM: Range<usize> = 78..198;
const DROP: Range<usize> = 198..478;

pub fn level() -> Level {
    let mut level = Level::empty(NAME, WIDTH, HEIGHT);
    level.ground = vec![
        (0..WIDTH, 0..HEIGHT, Rock),
        (ROOM, LEDGE..CEILING, Empty),
        (DROP, FLOOR..CEILING, Empty),
    ];
    level.hatch = Some(Vector::new(108.0, LEDGE as f32 + 10.0));
    level.exit = Some(Vector::new(440.0, FLOOR as f32));
    level.supply = Supply::only(&[
        (Item::Skill(Skill::SoftLanding), 10),
        (Item::Skill(Skill::Bridge), 1),
        (Item::Skill(Skill::Block), 1),
        (Item::Spawn, 10),
    ]);
    level
}
