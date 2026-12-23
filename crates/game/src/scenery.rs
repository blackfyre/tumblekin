//! Which pieces of scenery have lost the ground that carried them.
//!
//! The simulation never learns about scenery.

use crate::library::{Library, Place, SCALE, Sprite};
use sim::{Material, Terrain};

/// Cells below a piece's base in which its ground is looked for.
const REACH: i32 = 4;
/// Rows of cells at the bottom of a sprite that are its base. Feet and roots are not all equally
/// long.
const BASE: i32 = 2;

pub struct Scenery {
    pub places: Vec<Place>,
    /// Cells that carry each piece, as they were when the level started.
    pub(crate) carriers: Vec<Vec<(i32, i32)>>,
    /// Pieces that are gone until the next reset.
    pub fallen: Vec<bool>,
}

impl Scenery {
    /// `terrain` must be that of the level's start.
    pub fn new(library: &Library, places: &[Place], terrain: &Terrain) -> Self {
        let places = places.to_vec();
        let carriers: Vec<_> = places
            .iter()
            .map(|p| carriers(&library.sprite(&p.asset).frames[p.frame], p, terrain))
            .collect();
        Self {
            fallen: vec![false; places.len()],
            places,
            carriers,
        }
    }

    /// Takes away what has lost more than half of its ground.
    pub fn update(&mut self, terrain: &Terrain) {
        for (fallen, cells) in self.fallen.iter_mut().zip(&self.carriers) {
            let gone = cells.iter().filter(|(x, y)| !terrain.solid(*x, *y));
            *fallen |= 2 * gone.count() > cells.len();
        }
    }
}

/// For each column of the base, the first ground cell at or below it.
pub(crate) fn carriers(sprite: &Sprite, place: &Place, terrain: &Terrain) -> Vec<(i32, i32)> {
    let art = &sprite.art;
    let Some((_, top, _, height)) = art.bounds() else {
        return vec![];
    };
    let bottom = (top + height) as i32;
    let [x, y] = place.at.map(|v| (v * SCALE as f32).round() as i32);
    let mut columns: Vec<i32> = (0..art.w as i32)
        .filter(|i| (bottom - BASE * SCALE..bottom).any(|j| art.get(*i, j) != 0))
        .map(|i| {
            let across = if place.mirror {
                sprite.pivot[0] - 1 - i
            } else {
                i - sprite.pivot[0]
            };
            (x + across).div_euclid(SCALE)
        })
        .collect();
    columns.sort_unstable();
    columns.dedup();
    // The cell that holds the lowest row of pixels.
    let base = terrain.height() - 1 - (y - sprite.pivot[1] + bottom - 1).div_euclid(SCALE);
    let first = |x: i32| {
        let rows = (base - REACH..=base).rev();
        rows.map(|y| (x, y))
            .find(|(x, y)| terrain.material(*x, *y) != Material::Empty)
    };
    columns.into_iter().filter_map(first).collect()
}
