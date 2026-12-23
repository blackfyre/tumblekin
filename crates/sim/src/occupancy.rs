//! The cells that crates and the resting catapult cover, so that walkers on the grid can stand
//! on them and turn round at them.

use crate::terrain::Terrain;
use rapier2d::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    None,
    Crate,
    Arm,
}

/// Derived from the bodies after each tick. Not part of the state.
pub struct Occupancy {
    width: i32,
    height: i32,
    cells: Vec<Cover>,
    covered: Vec<usize>,
}

impl Occupancy {
    pub fn new(terrain: &Terrain) -> Self {
        Self {
            width: terrain.width(),
            height: terrain.height(),
            cells: vec![Cover::None; terrain.cells().len()],
            covered: vec![],
        }
    }

    pub fn clear(&mut self) {
        for cell in self.covered.drain(..) {
            self.cells[cell] = Cover::None;
        }
    }

    #[inline]
    pub fn at(&self, x: i32, y: i32) -> Cover {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return Cover::None;
        }
        self.cells[(y * self.width + x) as usize]
    }

    /// Covers the cells whose centres lie in a turned box.
    pub fn add_box(&mut self, pose: &Pose, half: Vector, cover: Cover) {
        let reach = Vector::splat(half.length());
        let (low, high) = (pose.translation - reach, pose.translation + reach);
        for y in (low.y.floor() as i32).max(0)..(high.y.ceil() as i32).min(self.height) {
            for x in (low.x.floor() as i32).max(0)..(high.x.ceil() as i32).min(self.width) {
                let centre = Vector::new(x as f32 + 0.5, y as f32 + 0.5);
                let local = pose.inverse_transform_point(centre).abs();
                if local.x <= half.x && local.y <= half.y {
                    let cell = (y * self.width + x) as usize;
                    self.cells[cell] = cover;
                    self.covered.push(cell);
                }
            }
        }
    }
}
