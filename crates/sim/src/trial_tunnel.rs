//! The trial level for Tunnel. It teaches one thing: one walker opens the way through a wall of
//! ground for all.
//!
//! The layout is a proposal. A wall of earth 40 cells thick stands from the floor to the ceiling,
//! between a room with the hatch and one with the exit. Everything else is rock, so nobody can dig
//! below the wall, and a bridge ends at it.
//!
//! The way is 400 cells long. It stands so that all of it is in view at 1920 x 1080 when the level
//! opens.
//!
//! The exit stands so that at the start no part of the background seems to belong to it: the clock
//! tower of Lantern Falls stands to its right.
//!
//! The goal is 9 of 10 walkers. A level cannot state a goal yet, so `crates/sim/tests/solution.rs`
//! states it. The supply is enough for one passage, and leaves one Dig and a blocker for other
//! attempts.

use crate::level::Level;
use crate::supply::{Item, Supply};
use crate::terrain::Material::{Earth, Empty, Rock};
use crate::walker::Skill;
use rapier2d::prelude::Vector;
use std::ops::Range;

pub(crate) const NAME: &str = "trial-tunnel";
const WIDTH: usize = 1024;
const HEIGHT: usize = 512;

const FLOOR: usize = 300;
const CEILING: usize = FLOOR + 60;
const ROOMS: Range<usize> = 78..478;
const WALL: Range<usize> = 258..298;

pub fn level() -> Level {
    let mut level = Level::empty(NAME, WIDTH, HEIGHT);
    level.ground = vec![
        (0..WIDTH, 0..HEIGHT, Rock),
        (ROOMS, FLOOR..CEILING, Empty),
        (WALL, FLOOR..CEILING, Earth),
    ];
    level.hatch = Some(Vector::new(108.0, FLOOR as f32 + 10.0));
    level.exit = Some(Vector::new(375.0, FLOOR as f32));
    level.supply = Supply::only(&[
        (Item::Skill(Skill::Tunnel), 1),
        (Item::Skill(Skill::Dig), 1),
        (Item::Skill(Skill::Block), 1),
        (Item::Spawn, 10),
    ]);
    level
}
