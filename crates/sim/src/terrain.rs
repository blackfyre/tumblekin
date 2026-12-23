//! Terrain as a grid of cells: the only source of truth for solid ground.
//!
//! Box colliders for bodies and a density field for the liquid are derived from the cells. Every
//! change of cells updates both in the same call.

use crate::kernel::{self, H};
use rapier2d::prelude::*;
use std::ops::Range;

const CHUNK: usize = 64;
/// Cells that the kernel spans in each direction, rounded up.
const REACH: i32 = 5;

/// What a cell holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Material {
    Empty = 0,
    /// Ground that can be removed.
    Earth = 1,
    /// Ground that nothing removes.
    Rock = 2,
    /// A step built by a walker. It can be removed.
    Bridge = 3,
}

pub struct Terrain {
    width: i32,
    height: i32,
    cells: Vec<Material>,
    colliders: Vec<Vec<ColliderHandle>>,
    groups: InteractionGroups,
    /// Density that solid ground adds at the centre of each cell, and its gradient.
    field: Vec<[f32; 3]>,
    stencil: Vec<(i32, i32, [f32; 3])>,
}

impl Terrain {
    pub fn new(width: usize, height: usize, groups: InteractionGroups) -> Self {
        let mut stencil = vec![];
        for dy in -REACH..=REACH {
            for dx in -REACH..=REACH {
                let offset = Vector::new(dx as f32, dy as f32);
                let r = offset.length();
                if r >= H {
                    continue;
                }
                let slope = if r > 0.0 {
                    offset / r * -kernel::dw(r)
                } else {
                    Vector::ZERO
                };
                let share = 1.0 / kernel::PARTICLE_AREA;
                let entry = [kernel::w(r) * share, slope.x * share, slope.y * share];
                stencil.push((dx, dy, entry));
            }
        }
        Self {
            width: width as i32,
            height: height as i32,
            cells: vec![Material::Empty; width * height],
            colliders: vec![vec![]; width.div_ceil(CHUNK) * height.div_ceil(CHUNK)],
            groups,
            field: vec![[0.0; 3]; width * height],
            stencil,
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    /// All cells, row by row from the bottom.
    pub fn cells(&self) -> &[Material] {
        &self.cells
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && x < self.width && y < self.height;
        inside.then(|| (y * self.width + x) as usize)
    }

    /// What the cell holds. Outside the level everything is empty.
    #[inline]
    pub fn material(&self, x: i32, y: i32) -> Material {
        self.index(x, y).map_or(Material::Empty, |i| self.cells[i])
    }

    #[inline]
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.material(x, y) != Material::Empty
    }

    pub fn solid_at(&self, p: Vector) -> bool {
        self.solid(p.x.floor() as i32, p.y.floor() as i32)
    }

    pub fn contains(&self, p: Vector) -> bool {
        p.x >= 0.0 && p.y >= 0.0 && p.x < self.width as f32 && p.y < self.height as f32
    }

    /// Fills a rectangle while a level is being built. `finish` must follow.
    pub fn fill(&mut self, x: Range<usize>, y: Range<usize>, material: Material) {
        for row in y {
            self.cells[row * self.width as usize..][x.clone()].fill(material);
        }
    }

    /// Derives colliders and field from the finished level.
    pub fn finish(&mut self, world: &mut PhysicsWorld) {
        self.derive(0..self.width, 0..self.height, world);
    }

    /// Changes the cells of a rectangle, clipped to the level. `change` gets the cell's position
    /// and material, and returns the new material. Returns how many cells changed.
    fn change(
        &mut self,
        x: Range<i32>,
        y: Range<i32>,
        world: &mut PhysicsWorld,
        change: impl Fn(i32, i32, Material) -> Material,
    ) -> usize {
        let x = x.start.max(0)..x.end.min(self.width);
        let y = y.start.max(0)..y.end.min(self.height);
        let mut changed = 0;
        for cy in y.clone() {
            for cx in x.clone() {
                let cell = &mut self.cells[(cy * self.width + cx) as usize];
                let new = change(cx, cy, *cell);
                changed += usize::from(new != *cell);
                *cell = new;
            }
        }
        if changed > 0 {
            self.derive(x, y, world);
        }
        changed
    }

    /// Removes the ground whose cell centres lie inside the circle, except rock.
    pub fn carve(&mut self, centre: Vector, radius: f32, world: &mut PhysicsWorld) -> usize {
        let low = centre - Vector::splat(radius);
        let high = centre + Vector::splat(radius);
        let x = low.x.floor() as i32..high.x.ceil() as i32 + 1;
        let y = low.y.floor() as i32..high.y.ceil() as i32 + 1;
        self.change(x, y, world, |cx, cy, old| {
            let d = Vector::new(cx as f32 + 0.5, cy as f32 + 0.5) - centre;
            if old != Material::Rock && d.length_squared() <= radius * radius {
                Material::Empty
            } else {
                old
            }
        })
    }

    /// Removes the ground in a rectangle, except rock.
    pub fn remove(&mut self, x: Range<i32>, y: Range<i32>, world: &mut PhysicsWorld) -> usize {
        self.change(x, y, world, |_, _, old| match old {
            Material::Rock => old,
            _ => Material::Empty,
        })
    }

    /// Adds bridge cells where a rectangle is empty.
    pub fn build(&mut self, x: Range<i32>, y: Range<i32>, world: &mut PhysicsWorld) -> usize {
        self.change(x, y, world, |_, _, old| match old {
            Material::Empty => Material::Bridge,
            _ => old,
        })
    }

    /// Updates field and colliders after the cells of a rectangle have changed.
    fn derive(&mut self, x: Range<i32>, y: Range<i32>, world: &mut PhysicsWorld) {
        for cy in (y.start - REACH).max(0)..(y.end + REACH).min(self.height) {
            for cx in (x.start - REACH).max(0)..(x.end + REACH).min(self.width) {
                let mut sum = [0.0f32; 3];
                for (dx, dy, entry) in &self.stencil {
                    if self.solid(cx + dx, cy + dy) {
                        for k in 0..3 {
                            sum[k] += entry[k];
                        }
                    }
                }
                self.field[(cy * self.width + cx) as usize] = sum;
            }
        }
        let across = (self.width as usize).div_ceil(CHUNK);
        for row in y.start as usize / CHUNK..=(y.end - 1) as usize / CHUNK {
            for column in x.start as usize / CHUNK..=(x.end - 1) as usize / CHUNK {
                self.rebuild_chunk(row * across + column, world);
            }
        }
    }

    /// Replaces the colliders of one chunk with merged boxes, in a fixed scan order.
    fn rebuild_chunk(&mut self, chunk: usize, world: &mut PhysicsWorld) {
        for handle in std::mem::take(&mut self.colliders[chunk]) {
            world.remove_collider(handle); // this also wakes the bodies that touch it
        }
        let (width, height) = (self.width as usize, self.height as usize);
        let across = width.div_ceil(CHUNK);
        let (x0, y0) = (chunk % across * CHUNK, chunk / across * CHUNK);
        let (x1, y1) = ((x0 + CHUNK).min(width), (y0 + CHUNK).min(height));
        let mut open = [[false; CHUNK]; CHUNK];
        for y in y0..y1 {
            for x in x0..x1 {
                open[y - y0][x - x0] = self.cells[y * width + x] != Material::Empty;
            }
        }
        for y in 0..y1 - y0 {
            let mut x = 0;
            while x < x1 - x0 {
                if !open[y][x] {
                    x += 1;
                    continue;
                }
                let right = x + open[y][x..].iter().take_while(|cell| **cell).count();
                let full = |row: &&mut [bool; CHUNK]| row[x..right].iter().all(|cell| *cell);
                let mut rows = 0;
                for row in open[y..].iter_mut().take_while(full) {
                    row[x..right].fill(false);
                    rows += 1;
                }
                let half = Vector::new((right - x) as f32, rows as f32) / 2.0;
                let corner = Vector::new((x0 + x) as f32, (y0 + y) as f32);
                let collider = ColliderBuilder::cuboid(half.x, half.y)
                    .translation(corner + half)
                    .friction(0.6)
                    .collision_groups(self.groups);
                self.colliders[chunk].push(world.insert_collider(collider, None));
                x = right;
            }
        }
    }

    /// Density that solid ground adds at `p`, and its gradient.
    #[inline]
    pub fn sample(&self, p: Vector) -> (f32, Vector) {
        let width = self.width as usize;
        let fx = (p.x - 0.5).clamp(0.0, self.width as f32 - 1.001);
        let fy = (p.y - 0.5).clamp(0.0, self.height as f32 - 1.001);
        let (ix, iy) = (fx as usize, fy as usize);
        let (tx, ty) = (fx - ix as f32, fy - iy as f32);
        let i = iy * width + ix;
        let (a, b) = (&self.field[i], &self.field[i + 1]);
        let (c, d) = (&self.field[i + width], &self.field[i + width + 1]);
        let mix = |k: usize| {
            let low = a[k] + (b[k] - a[k]) * tx;
            let high = c[k] + (d[k] - c[k]) * tx;
            low + (high - low) * ty
        };
        (mix(0), Vector::new(mix(1), mix(2)))
    }

    /// Moves a point by `delta`, stopping at solid cells and sliding along their sides.
    ///
    /// A point that starts in empty space never ends in a solid cell and never passes one.
    pub fn sweep(&self, from: Vector, delta: Vector) -> Vector {
        /// Distance that is kept from a side.
        const GAP: f32 = 1e-3;
        let stop = |to: f32, step: f32| {
            if step > 0.0 {
                to.floor() - GAP
            } else {
                to.floor() + 1.0 + GAP
            }
        };
        let steps = (delta.x.abs().max(delta.y.abs()) / 0.9).ceil().max(1.0);
        let step = delta / steps;
        let mut p = from;
        for _ in 0..steps as u32 {
            let x = p.x + step.x;
            p.x = if self.solid(x.floor() as i32, p.y.floor() as i32) {
                stop(x, step.x)
            } else {
                x
            };
            let y = p.y + step.y;
            p.y = if self.solid(p.x.floor() as i32, y.floor() as i32) {
                stop(y, step.y)
            } else {
                y
            };
        }
        p
    }
}
