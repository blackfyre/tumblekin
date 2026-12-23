//! Terrain as a grid of cells: the only source of truth for solid ground.
//!
//! Two things are derived from it and updated in the same call that changes cells: Rapier box
//! colliders for bodies, and a density field for liquid.

use crate::kernel::{self, H};
use rapier2d::prelude::*;

pub const CHUNK: usize = 64;
const REACH: i32 = 5; // cells that the kernel can span, rounded up

pub struct Terrain {
    pub width: usize,
    pub height: usize,
    cells: Vec<u8>,
    colliders: Vec<Vec<ColliderHandle>>,
    groups: InteractionGroups,
    /// Density contribution of solid ground at each cell centre, and its gradient.
    field: Vec<[f32; 3]>,
    stencil: Vec<(i32, i32, [f32; 3])>,
}

impl Terrain {
    pub fn new(width: usize, height: usize, groups: InteractionGroups) -> Self {
        let mut stencil = vec![];
        for dy in -REACH..=REACH {
            for dx in -REACH..=REACH {
                // Offset from the sample point to a solid cell.
                let d = Vector::new(dx as f32, dy as f32);
                let r = d.length();
                if r >= H {
                    continue;
                }
                let g = if r > 0.0 {
                    d / r * -kernel::dw(r)
                } else {
                    Vector::ZERO
                };
                let area = 1.0 / kernel::PARTICLE_AREA;
                stencil.push((dx, dy, [kernel::w(r) * area, g.x * area, g.y * area]));
            }
        }
        Self {
            width,
            height,
            cells: vec![0; width * height],
            colliders: vec![vec![]; width.div_ceil(CHUNK) * height.div_ceil(CHUNK)],
            groups,
            field: vec![[0.0; 3]; width * height],
            stencil,
        }
    }

    pub fn cells(&self) -> &[u8] {
        &self.cells
    }

    /// Whether the cell is solid. Outside the level everything is empty.
    #[inline]
    pub fn solid(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.width
            && (y as usize) < self.height
            && self.cells[y as usize * self.width + x as usize] != 0
    }

    #[inline]
    pub fn solid_at(&self, p: Vector) -> bool {
        self.solid(p.x.floor() as i32, p.y.floor() as i32)
    }

    pub fn contains(&self, p: Vector) -> bool {
        p.x >= 0.0 && p.y >= 0.0 && p.x < self.width as f32 && p.y < self.height as f32
    }

    /// Fills a rectangle while a scene is being built. Call `rebuild_all` afterwards.
    pub fn fill(&mut self, x: std::ops::Range<usize>, y: std::ops::Range<usize>) {
        for row in y {
            self.cells[row * self.width..][x.clone()].fill(1);
        }
    }

    pub fn rebuild_all(&mut self, world: &mut PhysicsWorld) {
        self.rebuild_field(0, 0, self.width as i32 - 1, self.height as i32 - 1);
        for chunk in 0..self.colliders.len() {
            self.rebuild_chunk(chunk, world);
        }
    }

    /// Removes every solid cell whose centre lies inside the circle. Returns how many.
    pub fn carve(&mut self, centre: Vector, radius: f32, world: &mut PhysicsWorld) -> usize {
        let x0 = ((centre.x - radius).floor() as i32).max(0);
        let y0 = ((centre.y - radius).floor() as i32).max(0);
        let x1 = ((centre.x + radius).ceil() as i32).min(self.width as i32 - 1);
        let y1 = ((centre.y + radius).ceil() as i32).min(self.height as i32 - 1);
        let mut removed = 0;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = Vector::new(x as f32 + 0.5, y as f32 + 0.5) - centre;
                let cell = &mut self.cells[y as usize * self.width + x as usize];
                if d.length_squared() <= radius * radius && *cell != 0 {
                    *cell = 0;
                    removed += 1;
                }
            }
        }
        if removed > 0 {
            self.rebuild_field(x0 - REACH, y0 - REACH, x1 + REACH, y1 + REACH);
            let across = self.width.div_ceil(CHUNK);
            for cy in y0 as usize / CHUNK..=y1 as usize / CHUNK {
                for cx in x0 as usize / CHUNK..=x1 as usize / CHUNK {
                    self.rebuild_chunk(cy * across + cx, world);
                }
            }
        }
        removed
    }

    fn rebuild_field(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0.max(0)..=y1.min(self.height as i32 - 1) {
            for x in x0.max(0)..=x1.min(self.width as i32 - 1) {
                let mut sum = [0.0f32; 3];
                for (dx, dy, c) in &self.stencil {
                    if self.solid(x + dx, y + dy) {
                        for k in 0..3 {
                            sum[k] += c[k];
                        }
                    }
                }
                self.field[y as usize * self.width + x as usize] = sum;
            }
        }
    }

    /// Density contribution of solid ground at `p`, and its gradient.
    #[inline]
    pub fn sample(&self, p: Vector) -> (f32, Vector) {
        let fx = (p.x - 0.5).clamp(0.0, self.width as f32 - 1.001);
        let fy = (p.y - 0.5).clamp(0.0, self.height as f32 - 1.001);
        let (ix, iy) = (fx as usize, fy as usize);
        let (tx, ty) = (fx - ix as f32, fy - iy as f32);
        let i = iy * self.width + ix;
        let (a, b) = (&self.field[i], &self.field[i + 1]);
        let (c, d) = (&self.field[i + self.width], &self.field[i + self.width + 1]);
        let mix = |k: usize| {
            let low = a[k] + (b[k] - a[k]) * tx;
            let high = c[k] + (d[k] - c[k]) * tx;
            low + (high - low) * ty
        };
        (mix(0), Vector::new(mix(1), mix(2)))
    }

    /// Moves a point by `delta` and stops it at solid cells, sliding along their sides.
    ///
    /// A point that starts in empty space can never end in, or pass through, a solid cell.
    pub fn sweep(&self, from: Vector, delta: Vector) -> Vector {
        const GAP: f32 = 1e-3;
        let steps = (delta.x.abs().max(delta.y.abs()) / 0.9).ceil().max(1.0);
        let step = delta / steps;
        let mut p = from;
        for _ in 0..steps as u32 {
            let nx = p.x + step.x;
            if self.solid(nx.floor() as i32, p.y.floor() as i32) {
                p.x = if step.x > 0.0 {
                    nx.floor() - GAP
                } else {
                    nx.floor() + 1.0 + GAP
                };
            } else {
                p.x = nx;
            }
            let ny = p.y + step.y;
            if self.solid(p.x.floor() as i32, ny.floor() as i32) {
                p.y = if step.y > 0.0 {
                    ny.floor() - GAP
                } else {
                    ny.floor() + 1.0 + GAP
                };
            } else {
                p.y = ny;
            }
        }
        p
    }

    /// Replaces the colliders of one chunk with merged boxes, in a fixed scan order.
    fn rebuild_chunk(&mut self, chunk: usize, world: &mut PhysicsWorld) {
        for handle in std::mem::take(&mut self.colliders[chunk]) {
            world.remove_collider(handle); // also wakes the bodies that touch it
        }
        let across = self.width.div_ceil(CHUNK);
        let (x0, y0) = (chunk % across * CHUNK, chunk / across * CHUNK);
        let (x1, y1) = ((x0 + CHUNK).min(self.width), (y0 + CHUNK).min(self.height));
        let mut used = [[false; CHUNK]; CHUNK];
        for y in y0..y1 {
            let mut x = x0;
            while x < x1 {
                let free = |x: usize, y: usize, used: &[[bool; CHUNK]; CHUNK]| {
                    self.cells[y * self.width + x] != 0 && !used[y - y0][x - x0]
                };
                if !free(x, y, &used) {
                    x += 1;
                    continue;
                }
                let mut right = x + 1;
                while right < x1 && free(right, y, &used) {
                    right += 1;
                }
                let mut top = y + 1;
                while top < y1 && (x..right).all(|c| free(c, top, &used)) {
                    top += 1;
                }
                for row in &mut used[y - y0..top - y0] {
                    row[x - x0..right - x0].fill(true);
                }
                let half = Vector::new((right - x) as f32, (top - y) as f32) / 2.0;
                let collider = ColliderBuilder::cuboid(half.x, half.y)
                    .translation(Vector::new(x as f32, y as f32) + half)
                    .friction(0.6)
                    .collision_groups(self.groups);
                self.colliders[chunk].push(world.insert_collider(collider, None));
                x = right;
            }
        }
    }
}
