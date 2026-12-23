//! The scene that the gates for repeatability and tick cost run. The player never sees it.

use crate::level::{CrateSpec, Level, lattice};
use crate::simulation::Action;
use crate::terrain::Material::{Earth, Rock};
use crate::walker::Skill;
use rapier2d::prelude::Vector;

pub(crate) const NAME: &str = "reference";
pub const TICKS: u32 = 3600;

/// A pool behind a dam on the left, a plain in the middle and the catapult on a plateau. It
/// starts with 5,000 particles, 100 walkers and 30 crates.
pub fn level() -> Level {
    let mut level = Level::empty(NAME, 1024, 512);
    level.ground = vec![
        (0..1024, 0..64, Earth),
        (0..1024, 0..8, Rock), // keeps the liquid in when walkers dig
        (0..16, 64..512, Rock),
        (1008..1024, 64..512, Rock),
        // A lid, so that splashes stay and the load remains 5,000 particles.
        (0..1024, 508..512, Rock),
        (16..100, 64..200, Earth),
        (300..316, 64..200, Earth), // the dam
        (420..470, 64..84, Earth),
        (540..560, 64..100, Earth),
        (680..1008, 64..120, Earth),
        (708..728, 64..130, Rock), // the ledge from which walkers step onto the arm
    ];
    level.liquid = lattice(Vector::new(100.0, 64.0), 100, 50);
    level.catapult = Some((800, 128));
    level.hatch = Some(Vector::new(714.0, 140.0));
    let plateau = (0..60).map(|i| Vector::new(830.0 + 2.9 * i as f32, 120.0));
    let bank = (0..20).map(|i| Vector::new(24.0 + 3.5 * i as f32, 200.0));
    let plain = (0..20).map(|i| Vector::new(580.0 + 4.0 * i as f32, 64.0));
    level.walkers = plateau.chain(bank).chain(plain).collect();
    // Half of the crates fall into the pool, half are stacked on the plain.
    level.crates = (0..30)
        .map(|i| {
            let k = (i / 2) as f32;
            let centre = if i % 2 == 0 {
                Vector::new(110.0 + 12.7 * k, 190.0 + 16.0 * (i % 4) as f32)
            } else {
                Vector::new(335.0 + 14.0 * (k % 5.0), 71.0 + 13.0 * (k / 5.0).floor())
            };
            CrateSpec {
                centre,
                size: 12.0,
                density: [0.3, 0.5, 0.8, 1.2, 2.0][i % 5],
            }
        })
        .collect();
    level
}

/// What the player does in a tick of the scene.
pub fn actions(tick: u32) -> Vec<Action> {
    // A circle of ground every 5 seconds. The third breaches the pool.
    const CIRCLES: [(i32, i32); 12] = [
        (440, 84),
        (900, 120),
        (308, 90),
        (550, 90),
        (350, 60),
        (700, 110),
        (60, 200),
        (600, 60),
        (960, 100),
        (460, 50),
        (308, 170),
        (500, 60),
    ];
    let mut actions = vec![];
    if tick % 300 == 299 {
        let (x, y) = CIRCLES[(tick / 300) as usize % CIRCLES.len()];
        actions.push(Action::Carve { x, y, radius: 32 });
    }
    if tick % 600 == 180 {
        actions.push(Action::Fire);
    }
    // New walkers replace those that were lost. While there are 100, this is refused.
    if tick.is_multiple_of(2) {
        actions.push(Action::Spawn);
    }
    // From the second half of the scene, 20 walkers of the plateau dig.
    if tick == TICKS / 2 {
        let dig = |walker| Action::Assign {
            walker,
            skill: Skill::Dig,
        };
        actions.extend((0..20).map(dig));
    }
    actions
}
