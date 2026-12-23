//! The in-house liquid: position-based particles with a warm-started pressure solve.
//!
//! Each substep predicts positions, then solves for one pressure value per particle so that no
//! particle's density exceeds the rest density. The gradients are computed once per substep and
//! kept during the iterations. Solid ground and bodies count as liquid-like matter for density,
//! which keeps particles away from surfaces. Bodies receive the exact opposite of every impulse
//! that they give.
//!
//! Every parallel loop writes only its own particle and reads values that no thread changes, so
//! the number of threads cannot influence a result.

use crate::kernel::{self, H, HalfPlane, PARTICLE_AREA};
use crate::terrain::Terrain;
use rapier2d::prelude::*;
use rayon::prelude::*;

/// Extra neighbour search distance, so that one search serves several substeps.
const SKIN: f32 = 1.5;
const CELL: f32 = H + SKIN;
/// Smallest share of particles handed to a thread.
const MIN_LEN: usize = 256;
/// Longest move of a particle in one substep, in cells.
const MAX_MOVE: f32 = 3.0;
/// Lower limit of the solver's diagonal, about half of its value inside calm liquid (0.057).
/// The gradients of a particle trapped between two solids cancel out. Without this limit the
/// solver would answer with an almost unlimited pressure.
const MIN_DIAGONAL: f32 = 0.03;

/// Solver settings. Constants of the simulation, changed only by tuning experiments.
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    pub iterations: usize,
    pub relaxation: f32,
    pub warm_start: f32,
    /// Share of an existing overlap that one substep repairs. A full repair would turn overlap
    /// into speed and make the liquid explode.
    pub repair: f32,
    /// Share of the neighbours' average velocity that a particle adopts in each tick.
    pub viscosity: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            iterations: 4,
            relaxation: 0.5,
            warm_start: 0.9,
            repair: 0.1,
            viscosity: 0.03,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum BodyShape {
    /// Half extents.
    Box(Vector),
    /// Upright capsule: half length of the axis, and radius.
    Capsule(f32, f32),
}

/// A rigid body as the liquid sees it during one substep.
pub struct LiquidBody {
    pub pose: Pose,
    pub shape: BodyShape,
    pub centre_of_mass: Vector,
    pub linvel: Vector,
    pub angvel: f32,
    /// Results: the total impulse, and its moment about the centre of mass.
    pub impulse: Vector,
    pub torque_impulse: f32,
}

impl LiquidBody {
    /// Signed distance from the surface (negative inside) and the outward normal.
    fn distance(&self, p: Vector) -> (f32, Vector) {
        let local = self.pose.inverse_transform_point(p);
        let (s, n) = match self.shape {
            BodyShape::Box(half) => {
                let sign = Vector::new(1f32.copysign(local.x), 1f32.copysign(local.y));
                let d = local.abs() - half;
                if d.x > 0.0 && d.y > 0.0 {
                    let r = d.length();
                    (r, d / r * sign)
                } else if d.x > d.y {
                    (d.x, Vector::new(sign.x, 0.0))
                } else {
                    (d.y, Vector::new(0.0, sign.y))
                }
            }
            BodyShape::Capsule(half, radius) => {
                let d = local - Vector::new(0.0, local.y.clamp(-half, half));
                let r = d.length();
                (r - radius, if r > 1e-6 { d / r } else { Vector::X })
            }
        };
        (s, self.pose.transform_vector(n))
    }

    fn bounding_radius(&self) -> f32 {
        match self.shape {
            BodyShape::Box(half) => half.length(),
            BodyShape::Capsule(half, radius) => half + radius,
        }
    }

    fn velocity_at(&self, p: Vector) -> Vector {
        self.linvel + (p - self.centre_of_mass).perp() * self.angvel
    }

    fn push(&mut self, impulse: Vector, at: Vector) {
        self.impulse += impulse;
        self.torque_impulse += (at - self.centre_of_mass).perp_dot(impulse);
    }
}

struct Touch {
    particle: u32,
    body: u32,
    gradient: Vector,
    at: Vector,
}

#[derive(Clone, Copy)]
struct Pair {
    other: u32,
    gradient: Vector,
}

/// The pairs of `MIN_LEN` consecutive particles during one substep.
#[derive(Default)]
struct Block {
    pairs: Vec<Pair>,
    /// End of each particle's pairs.
    ends: Vec<u32>,
}

impl Block {
    /// The pairs of each particle, in order.
    fn particles(&self) -> impl Iterator<Item = &[Pair]> {
        let mut first = 0;
        self.ends.iter().map(move |&end| {
            let pairs = &self.pairs[first..end as usize];
            first = end as usize;
            pairs
        })
    }
}

pub struct Liquid {
    pub tuning: Tuning,
    pub positions: Vec<Vector>,
    pub velocities: Vec<Vector>,
    /// Pressure multiplier of the last solve, never positive. Starting value of the next solve.
    pressure: Vec<f32>,
    /// Particles removed because they left the level.
    pub drained: usize,

    rest: f32,
    half_plane: HalfPlane,
    predicted: Vec<Vector>,
    // Neighbour search. `starts` and `neighbours` list the neighbours of each particle.
    searched_at: Vec<Vector>,
    grid_size: (usize, usize),
    grid_starts: Vec<u32>,
    starts: Vec<u32>,
    neighbours: Vec<u32>,
    // Per pair and per particle values of the current substep.
    blocks: Vec<Block>,
    solid_gradient: Vec<Vector>,
    terrain_gradient: Vec<Vector>,
    error: Vec<f32>,
    /// The part of the error that the current velocities cause in this substep.
    change: Vec<f32>,
    diagonal: Vec<f32>,
    shift: Vec<Vector>,
    touches: Vec<Touch>,
}

impl Liquid {
    pub fn new(positions: Vec<Vector>) -> Self {
        let n = positions.len();
        Self {
            tuning: Tuning::default(),
            velocities: vec![Vector::ZERO; n],
            pressure: vec![0.0; n],
            drained: 0,
            rest: kernel::rest_number_density(),
            half_plane: HalfPlane::default(),
            predicted: positions.clone(),
            searched_at: vec![],
            grid_size: (0, 0),
            grid_starts: vec![],
            starts: vec![],
            neighbours: vec![],
            blocks: vec![],
            solid_gradient: vec![Vector::ZERO; n],
            terrain_gradient: vec![Vector::ZERO; n],
            error: vec![0.0; n],
            change: vec![0.0; n],
            diagonal: vec![0.0; n],
            shift: vec![Vector::ZERO; n],
            touches: vec![],
            positions,
        }
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub fn pressures(&self) -> &[f32] {
        &self.pressure
    }

    /// Advances the liquid by one substep and writes the resulting impulses into `bodies`.
    pub fn substep(
        &mut self,
        dt: f32,
        gravity: Vector,
        terrain: &Terrain,
        bodies: &mut [LiquidBody],
    ) {
        self.drain(terrain);
        if self.is_empty() {
            return;
        }
        self.predict(dt, gravity, terrain);
        let moved = self.predicted.iter().zip(&self.searched_at);
        let limit = (SKIN / 2.0) * (SKIN / 2.0);
        if self.searched_at.len() != self.len()
            || moved
                .into_iter()
                .any(|(p, q)| (*p - *q).length_squared() > limit)
        {
            self.search(terrain);
        }
        self.measure(dt, terrain);
        self.measure_bodies(dt, bodies);
        self.solve();
        self.apply(dt, terrain, bodies);
    }

    /// Removes particles that left the level. The level boundary is the only drain.
    fn drain(&mut self, terrain: &Terrain) {
        let before = self.len();
        if self.positions.iter().all(|p| terrain.contains(*p)) {
            return;
        }
        let keep: Vec<bool> = self
            .positions
            .iter()
            .map(|p| terrain.contains(*p))
            .collect();
        let mut k = keep.iter();
        self.positions.retain(|_| *k.next().unwrap());
        let mut k = keep.iter();
        self.velocities.retain(|_| *k.next().unwrap());
        let mut k = keep.iter();
        self.pressure.retain(|_| *k.next().unwrap());
        let n = self.len();
        self.drained += before - n;
        self.predicted.truncate(n);
        self.solid_gradient.truncate(n);
        self.terrain_gradient.truncate(n);
        self.error.truncate(n);
        self.change.truncate(n);
        self.diagonal.truncate(n);
        self.shift.truncate(n);
        self.searched_at.clear(); // forces a new search
    }

    fn predict(&mut self, dt: f32, gravity: Vector, terrain: &Terrain) {
        let max_speed = MAX_MOVE / dt;
        self.predicted
            .par_iter_mut()
            .zip(&mut self.velocities)
            .zip(&self.positions)
            .with_min_len(MIN_LEN)
            .for_each(|((p, v), x)| {
                *v = (*v + gravity * dt).clamp_length_max(max_speed);
                *p = terrain.sweep(*x, *v * dt);
            });
    }

    /// Sorts the particles by grid cell and lists the neighbours of each.
    fn search(&mut self, terrain: &Terrain) {
        let nx = (terrain.width as f32 / CELL) as usize + 1;
        let ny = (terrain.height as f32 / CELL) as usize + 1;
        self.grid_size = (nx, ny);
        let cell_of = |p: Vector| {
            let x = ((p.x / CELL).max(0.0) as usize).min(nx - 1);
            let y = ((p.y / CELL).max(0.0) as usize).min(ny - 1);
            y * nx + x
        };
        // Counting sort, which keeps the previous order inside a cell.
        self.grid_starts.clear();
        self.grid_starts.resize(nx * ny + 1, 0);
        for p in &self.predicted {
            self.grid_starts[cell_of(*p) + 1] += 1;
        }
        for i in 0..nx * ny {
            self.grid_starts[i + 1] += self.grid_starts[i];
        }
        let mut next = self.grid_starts.clone();
        let mut order = vec![0u32; self.len()];
        for (i, p) in self.predicted.iter().enumerate() {
            let slot = &mut next[cell_of(*p)];
            order[*slot as usize] = i as u32;
            *slot += 1;
        }
        fn reorder<T: Copy>(values: &mut Vec<T>, order: &[u32]) {
            *values = order.iter().map(|&i| values[i as usize]).collect();
        }
        reorder(&mut self.positions, &order);
        reorder(&mut self.velocities, &order);
        reorder(&mut self.pressure, &order);
        reorder(&mut self.predicted, &order);
        self.searched_at.clone_from(&self.predicted);

        let reach = CELL * CELL;
        let (points, grid) = (&self.predicted, &self.grid_starts);
        let lists: Vec<(Vec<u32>, Vec<u32>)> = (0..points.len().div_ceil(MIN_LEN))
            .into_par_iter()
            .map(|block| {
                let range = block * MIN_LEN..((block + 1) * MIN_LEN).min(points.len());
                let mut counts = Vec::with_capacity(MIN_LEN);
                let mut list = Vec::with_capacity(MIN_LEN * 24);
                for i in range {
                    let before = list.len();
                    let p = points[i];
                    let c = cell_of(p);
                    let (cx, cy) = (c % nx, c / nx);
                    for y in cy.saturating_sub(1)..=(cy + 1).min(ny - 1) {
                        let first = grid[y * nx + cx.saturating_sub(1)] as usize;
                        let last = grid[y * nx + (cx + 1).min(nx - 1) + 1] as usize;
                        for (j, q) in points[first..last].iter().enumerate() {
                            let j = first + j;
                            if j != i && (*q - p).length_squared() < reach {
                                list.push(j as u32);
                            }
                        }
                    }
                    counts.push((list.len() - before) as u32);
                }
                (counts, list)
            })
            .collect();
        self.starts.clear();
        self.starts.push(0);
        self.neighbours.clear();
        let mut total = 0;
        for (counts, list) in lists {
            for count in counts {
                total += count;
                self.starts.push(total);
            }
            self.neighbours.extend(list);
        }
        self.blocks
            .resize_with(self.len().div_ceil(MIN_LEN), Block::default);
    }

    /// Density and gradients at the predicted positions, from liquid and terrain.
    fn measure(&mut self, dt: f32, terrain: &Terrain) {
        let own = kernel::w(0.0);
        let (points, velocities) = (&self.predicted, &self.velocities);
        let (starts, neighbours) = (&self.starts, &self.neighbours);
        self.blocks
            .par_iter_mut()
            .zip(self.error.par_chunks_mut(MIN_LEN))
            .zip(self.change.par_chunks_mut(MIN_LEN))
            .zip(self.diagonal.par_chunks_mut(MIN_LEN))
            .zip(self.terrain_gradient.par_chunks_mut(MIN_LEN))
            .zip(self.shift.par_chunks_mut(MIN_LEN))
            .enumerate()
            .for_each(
                |(b, (((((block, errors), changes), diagonals), solids), sums))| {
                    block.pairs.clear();
                    block.ends.clear();
                    for k in 0..errors.len() {
                        let i = b * MIN_LEN + k;
                        let (p, v) = (points[i], velocities[i]);
                        let (mut density, solid) = terrain.sample(p);
                        density += own;
                        let mut change = solid.dot(v);
                        let mut sum = solid;
                        let mut squares = 0.0;
                        for &other in &neighbours[starts[i] as usize..starts[i + 1] as usize] {
                            let j = other as usize;
                            let d = p - points[j];
                            let r2 = d.length_squared();
                            if r2 >= H * H {
                                continue;
                            }
                            let r = r2.sqrt();
                            density += kernel::w(r);
                            if r > 1e-6 {
                                let gradient = d * (kernel::dw(r) / r);
                                change += gradient.dot(v - velocities[j]);
                                sum += gradient;
                                squares += gradient.length_squared();
                                block.pairs.push(Pair { other, gradient });
                            }
                        }
                        block.ends.push(block.pairs.len() as u32);
                        errors[k] = density;
                        changes[k] = change * dt;
                        diagonals[k] = squares;
                        solids[k] = solid;
                        sums[k] = sum; // total gradient, until `measure_bodies` consumes it
                    }
                },
            );
    }

    /// Adds the bodies' contribution to density and gradients, then finishes the diagonal.
    fn measure_bodies(&mut self, dt: f32, bodies: &[LiquidBody]) {
        self.touches.clear();
        self.solid_gradient.clone_from(&self.terrain_gradient);
        let (nx, ny) = self.grid_size;
        for (b, body) in bodies.iter().enumerate() {
            let reach = body.bounding_radius() + H + SKIN;
            let centre = body.pose.translation;
            let cell = |v: f32, n: usize| ((v / CELL).max(0.0) as usize).min(n - 1);
            let (x0, x1) = (cell(centre.x - reach, nx), cell(centre.x + reach, nx));
            let (y0, y1) = (cell(centre.y - reach, ny), cell(centre.y + reach, ny));
            for y in y0..=y1 {
                let first = self.grid_starts[y * nx + x0] as usize;
                let last = self.grid_starts[y * nx + x1 + 1] as usize;
                for i in first..last {
                    let p = self.predicted[i];
                    let (s, normal) = body.distance(p);
                    if s >= H {
                        continue;
                    }
                    let (value, slope) = self.half_plane.sample(s);
                    let gradient = normal * slope;
                    let at = p - normal * s.max(0.0);
                    // The body also moves during this substep.
                    let approach = gradient.dot(body.velocity_at(at)) * dt;
                    self.error[i] += value - approach;
                    self.change[i] += gradient.dot(self.velocities[i]) * dt - approach;
                    self.shift[i] += gradient;
                    self.solid_gradient[i] += gradient;
                    self.touches.push(Touch {
                        particle: i as u32,
                        body: b as u32,
                        gradient,
                        at,
                    });
                }
            }
        }
        let (rest, repair) = (self.rest, self.tuning.repair);
        for i in 0..self.predicted.len() {
            let error = self.error[i] / rest - 1.0;
            let overlap = (error - self.change[i] / rest).max(0.0);
            self.error[i] = error - overlap * (1.0 - repair);
            let diagonal = (self.diagonal[i] + self.shift[i].length_squared()) / (rest * rest);
            self.diagonal[i] = diagonal.max(MIN_DIAGONAL);
        }
    }

    /// Finds the pressures with projected Jacobi iterations on the linearised density error.
    fn solve(&mut self) {
        let Tuning {
            iterations,
            relaxation,
            warm_start,
            ..
        } = self.tuning;
        for (pressure, error) in self.pressure.iter_mut().zip(&self.error) {
            // A particle in thin spray has no pressure to carry over.
            *pressure = if *error < -0.2 {
                0.0
            } else {
                *pressure * warm_start
            };
        }
        for _ in 0..iterations {
            self.shift_from_pressure();
            let (shift, rest) = (&self.shift, self.rest);
            self.blocks
                .par_iter()
                .zip(self.pressure.par_chunks_mut(MIN_LEN))
                .enumerate()
                .for_each(|(b, (block, pressures))| {
                    for (k, pairs) in block.particles().enumerate() {
                        let i = b * MIN_LEN + k;
                        let own = shift[i];
                        let mut change = self.solid_gradient[i].dot(own);
                        for pair in pairs {
                            change += pair.gradient.dot(own - shift[pair.other as usize]);
                        }
                        let error = self.error[i] + change / rest;
                        let step = relaxation * error / self.diagonal[i];
                        pressures[k] = (pressures[k] - step).min(0.0);
                    }
                });
        }
        self.shift_from_pressure();
    }

    /// The position change that the current pressures cause.
    fn shift_from_pressure(&mut self) {
        let (pressure, solid, rest) = (&self.pressure, &self.solid_gradient, self.rest);
        self.blocks
            .par_iter()
            .zip(self.shift.par_chunks_mut(MIN_LEN))
            .enumerate()
            .for_each(|(b, (block, shifts))| {
                for (k, pairs) in block.particles().enumerate() {
                    let i = b * MIN_LEN + k;
                    let own = pressure[i];
                    let mut sum = solid[i] * own;
                    for pair in pairs {
                        sum += pair.gradient * (own + pressure[pair.other as usize]);
                    }
                    shifts[k] = sum / rest;
                }
            });
    }

    fn apply(&mut self, dt: f32, terrain: &Terrain, bodies: &mut [LiquidBody]) {
        let mass = PARTICLE_AREA; // the liquid has a density of 1 per cell²
        self.predicted
            .par_iter_mut()
            .zip(&self.shift)
            .with_min_len(MIN_LEN)
            .for_each(|(p, shift)| *p = terrain.sweep(*p, shift.clamp_length_max(MAX_MOVE)));
        for touch in &self.touches {
            let i = touch.particle as usize;
            let body = &mut bodies[touch.body as usize];
            let shift = touch.gradient * (self.pressure[i] / self.rest);
            body.push(shift * (-mass / dt), touch.at);
        }
        self.velocities
            .par_iter_mut()
            .zip(&mut self.positions)
            .zip(&self.predicted)
            .with_min_len(MIN_LEN)
            .for_each(|((v, x), p)| {
                *v = (*p - *x) / dt;
                *x = *p;
            });
        // Pressure alone does not stop a fast particle. One that is inside a body is moved to the
        // surface and loses its speed towards the body. The move itself must not become speed.
        for touch in &self.touches {
            let i = touch.particle as usize;
            let body = &mut bodies[touch.body as usize];
            let (s, normal) = body.distance(self.positions[i]);
            if s < 0.0 {
                self.positions[i] = terrain.sweep(self.positions[i], normal * -s);
                let approach = (self.velocities[i] - body.velocity_at(touch.at)).dot(normal);
                if approach < 0.0 {
                    self.velocities[i] -= normal * approach;
                    body.push(normal * (approach * mass), touch.at);
                }
            }
        }
    }

    /// Blends velocities between neighbours. Runs once per tick.
    pub fn smooth_velocities(&mut self) {
        if self.searched_at.len() != self.len() {
            return;
        }
        let share = self.tuning.viscosity;
        let (points, velocities) = (&self.positions, &self.velocities);
        let (starts, neighbours, rest) = (&self.starts, &self.neighbours, self.rest);
        self.shift
            .par_iter_mut()
            .enumerate()
            .with_min_len(MIN_LEN)
            .for_each(|(i, out)| {
                let mut sum = Vector::ZERO;
                for &j in &neighbours[starts[i] as usize..starts[i + 1] as usize] {
                    let j = j as usize;
                    let r2 = (points[i] - points[j]).length_squared();
                    if r2 < H * H {
                        sum += (velocities[j] - velocities[i]) * kernel::w(r2.sqrt());
                    }
                }
                *out = velocities[i] + sum * (share / rest);
            });
        std::mem::swap(&mut self.velocities, &mut self.shift);
    }
}
