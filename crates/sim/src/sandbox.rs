//! The first playable level: a place to try every skill and tool, without a win or a loss.
//!
//! The layout is a proposal. From left to right: a ledge below the hatch, a meadow, the
//! catapult, a pool, a tower of masonry, a gap in the ground and the terrace with the exit.
//! `assets/themes/lantern-falls/dressing/sandbox.toml` places the scenery on this ground.

use crate::level::{CrateSpec, Level};
use crate::simulation::{CRATE_SIZE, CrateKind};
use crate::terrain::Material::{Earth, Rock};
use rapier2d::prelude::Vector;

pub(crate) const NAME: &str = "sandbox";
const WIDTH: i32 = 1024;
const HEIGHT: i32 = 512;

/// Corners of an outline, from left to right: column and height.
type Outline = &'static [(i32, i32)];

const GROUND: Outline = &[
    (0, 220),
    (60, 224),
    (150, 220),
    (240, 214),
    (270, 212),
    (293, 212), // level with the catapult's arm
    (294, 202),
    (426, 202),
    (434, 182), // the pool
    (444, 116),
    (476, 100),
    (596, 100),
    (626, 116),
    (634, 214),
    (660, 218),
    (742, 220),
    (800, 224),
    (810, 212), // the gap
    (818, 140),
    (846, 136),
    (858, 212),
    (864, 250),
    (880, 262),
    (1023, 262),
];
const LEDGE_TOP: Outline = &[(0, 335), (150, 336), (184, 331)];
const LEDGE_UNDERSIDE: Outline = &[
    (0, 280),
    (40, 286),
    (80, 298),
    (128, 304),
    (172, 316),
    (184, 330),
];
const BEDROCK: Outline = &[
    (0, 38),
    (200, 44),
    (420, 56),
    (640, 60),
    (760, 42),
    (1023, 50),
];
/// Columns whose ground stays as even as the outline says, for the arm and the exit.
const EVEN: [(i32, i32); 2] = [(270, 426), (964, 1024)];

/// Height of the water at rest. It leaves room for about 1,000 particles that the player pours.
const WATER: i32 = 180;
const CRATES: [(CrateKind, f32, f32); 4] = [
    (CrateKind::Light, 602.0, 189.0),
    (CrateKind::Heavy, 508.0, 110.0),
    (CrateKind::Heavy, 672.0, 226.0),
    (CrateKind::Light, 672.0, 239.0),
];

pub fn level() -> Level {
    let mut level = Level::empty(NAME, WIDTH as usize, HEIGHT as usize);
    for x in 0..WIDTH {
        let mut fill = |from: i32, to: i32, material| {
            if from < to {
                let column = x as usize..x as usize + 1;
                level
                    .ground
                    .push((column, from as usize..to as usize, material));
            }
        };
        fill(0, ground(x), Earth);
        fill(0, height(BEDROCK, x) + 2 * rough(x, 1), Rock);
        if x <= 184 {
            let underside = height(LEDGE_UNDERSIDE, x) + 2 * rough(x, 2);
            fill(underside, height(LEDGE_TOP, x) + rough(x, 3), Earth);
        }
    }
    let masonry = [
        (632..656, 56..208), // the wall of the pool
        (694..708, 212..274),
        (752..766, 212..274),
        (688..772, 274..286),
        (964..1024, 212..258),
        // Kerbs, so that walkers turn round at the edges of the level.
        (0..6, 212..236),
        (0..6, 300..348),
        (1018..1024, 212..276),
    ];
    level
        .ground
        .extend(masonry.map(|(columns, rows)| (columns, rows, Rock)));

    level.crates = CRATES
        .map(|(kind, x, y)| CrateSpec {
            centre: Vector::new(x, y),
            size: CRATE_SIZE as f32,
            density: kind.density(),
        })
        .to_vec();
    for y in (90..WATER).step_by(2) {
        for x in (420..640).step_by(2) {
            let at = Vector::new(x as f32 + 1.0, y as f32 + 1.0);
            let wet = (x - 1..x + 3).all(|x| ground(x) <= y);
            let reach = CRATE_SIZE as f32 / 2.0 + 1.0;
            let clear = |c: &CrateSpec| {
                let away = (at - c.centre).abs();
                away.x > reach || away.y > reach
            };
            if wet && level.crates.iter().all(clear) {
                level.liquid.push(at);
            }
        }
    }
    level.catapult = Some((366, 210));
    level.hatch = Some(Vector::new(92.0, 368.0));
    level.exit = Some(Vector::new(986.0, 262.0));
    level
}

/// Height of the ground in this column.
fn ground(x: i32) -> i32 {
    let even = EVEN.iter().any(|&(from, to)| (from..to).contains(&x));
    height(GROUND, x) + if even { 0 } else { rough(x, 0) }
}

/// Height of an outline in this column.
fn height(outline: Outline, x: i32) -> i32 {
    let after = outline.partition_point(|&(corner, _)| corner <= x);
    let (x0, y0) = outline[after.saturating_sub(1)];
    let Some(&(x1, y1)) = outline.get(after) else {
        return y0;
    };
    y0 + ((y1 - y0) * (x - x0)).div_euclid(x1 - x0)
}

/// -1, 0 or 1: the same in every build, and different for each outline.
fn rough(x: i32, outline: u32) -> i32 {
    let at = |step: i32| {
        let mixed = (step as u32 ^ (outline << 16)).wrapping_mul(0x9E37_79B1);
        ((mixed ^ (mixed >> 15)).wrapping_mul(0x85EB_CA77) >> 24) as i32
    };
    const STEP: i32 = 9;
    let (step, part) = (x / STEP, x % STEP);
    (at(step) * (STEP - part) + at(step + 1) * part) / STEP / 86 - 1
}
