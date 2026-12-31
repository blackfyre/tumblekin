//! The trial level for Swim. It teaches one thing: deep water ends the way of a walker that cannot
//! swim, and a walker that can swim crosses it.
//!
//! The layout is a proposal. All ground is rock, so nothing can be dug. From left to right: a room
//! with the hatch, a pool from bank to bank, and a room with the exit. The banks are 2 cells above
//! the water, so a swimmer climbs out. The ceiling over the pool is 16 cells above the water, so
//! that a bridge from the bank ends there. The pool is 200 cells wide, because a floating walker
//! drifts: it came up to 175 cells far before it was lost, and it climbed out of a pool of 120.
//!
//! The way is 400 cells long. The level is only 640 wide, so that the game shows it larger on a wide
//! screen. When it opens, the way stands in the middle at 3440 x 1440, and all of it is in view at
//! 1920 x 1080, which shows the columns up to 480.
//!
//! The goal is 8 of 10 walkers. A level cannot state a goal yet, so `crates/sim/tests/solution.rs`
//! states it. The supply is enough for one Swim for each walker, and leaves two bridges and a
//! blocker for other attempts.

use crate::level::{Level, lattice};
use crate::supply::{Item, Supply};
use crate::terrain::Material::{Empty, Rock};
use crate::walker::Skill;
use rapier2d::prelude::Vector;
use std::ops::Range;

pub(crate) const NAME: &str = "trial-swim";
const WIDTH: usize = 640;
const HEIGHT: usize = 512;

/// Height of the water at rest, and of what is below and above it.
const WATER: usize = 328;
const BED: usize = WATER - 20;
const BANKS: usize = WATER + 2;
const CEILING: usize = WATER + 16;
const ROOMS_TOP: usize = BANKS + 60;

/// Columns of the room with the hatch, of the pool and of the room with the exit.
const NEAR_ROOM: Range<usize> = 78..178;
const POOL: Range<usize> = 178..378;
const FAR_ROOM: Range<usize> = 378..478;

pub fn level() -> Level {
    let mut level = Level::empty(NAME, WIDTH, HEIGHT);
    level.ground = vec![
        (0..WIDTH, 0..HEIGHT, Rock),
        (NEAR_ROOM, BANKS..ROOMS_TOP, Empty),
        (POOL, BED..CEILING, Empty),
        (FAR_ROOM, BANKS..ROOMS_TOP, Empty),
    ];
    // A particle takes 2 cells in each direction.
    let corner = Vector::new(POOL.start as f32, BED as f32);
    level.liquid = lattice(corner, POOL.len() / 2, (WATER - BED) / 2);
    level.hatch = Some(Vector::new(98.0, BANKS as f32 + 24.0));
    level.exit = Some(Vector::new(448.0, BANKS as f32));
    level.supply = Supply::only(&[
        (Item::Skill(Skill::Swim), 10),
        (Item::Skill(Skill::Bridge), 2),
        (Item::Skill(Skill::Block), 1),
        (Item::Spawn, 10),
    ]);
    level
}
