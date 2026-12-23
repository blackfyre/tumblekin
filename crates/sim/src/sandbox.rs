//! The first playable level: a place to try every skill and tool, without a win or a loss.
//!
//! The layout is a proposal. From left to right: a ledge below the hatch, a meadow, the
//! catapult, a pool, a second meadow, a gap and the terrace with the exit. A normal shot lands
//! behind the pool. Two drops kill: from the ledge, unless something breaks the fall, and into
//! the gap, unless a bridge spans it.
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
    (176, 217),
    (180, 180), // the hollow below the ledge, deep enough that the drop kills
    (204, 180),
    (224, 214),
    (240, 214),
    (430, 212),
    (457, 212), // level with the catapult's arm
    (458, 204), // the catapult stands on it
    (572, 204),
    (576, 182), // the pool
    (582, 92),
    (592, 80),
    (612, 80),
    (620, 92),
    (626, 204),
    (640, 214),
    (742, 222), // level up to the gap, so that a bridge can start anywhere
    (809, 222),
    (810, 10), // the gap, upright on this side, so that nothing breaks the fall
    (824, 10),
    (834, 222),
    (874, 262),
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
    (800, 40),
    (809, 6),
    (838, 6),
    (854, 40),
    (1023, 50),
];
/// Columns whose ground stays as even as the outline says, for the arm, the bridge and the exit.
const EVEN: [(i32, i32); 4] = [(430, 572), (742, 810), (834, 875), (964, 1024)];

/// Height of the water at rest.
const WATER: i32 = 180;
/// The two on land stand behind the hatch, because walkers turn round at a crate.
const CRATES: [(CrateKind, f32, f32); 4] = [
    (CrateKind::Light, 600.0, 189.0),
    (CrateKind::Heavy, 602.0, 90.0),
    (CrateKind::Heavy, 30.0, 343.0),
    (CrateKind::Light, 30.0, 356.0),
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
        (632..656, 56..200), // the wall of the pool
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
    for y in (70..WATER).step_by(2) {
        for x in (560..640).step_by(2) {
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
    level.catapult = Some((530, 210));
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
