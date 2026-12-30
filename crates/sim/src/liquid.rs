//! The liquid: position-based particles with a pressure solve that starts from the last result.
//!
//! Each substep predicts positions and then finds one pressure for each particle, so that no
//! density exceeds that of liquid at rest. Solid ground and bodies count as matter too, which
//! keeps particles off surfaces. A body receives the exact opposite of every impulse it gives.
//!
//! Every parallel loop writes only values of its own particle and reads only values that no
//! thread changes meanwhile. So the number of threads cannot influence a result.

use crate::kernel::{self, H, HalfPlane, PARTICLE_AREA};
use crate::terrain::Terrain;
use rapier2d::prelude::*;
use rayon::prelude::*;
use std::ops::Range;

/// Extra distance of the neighbour search, so that one search serves several substeps.
const SKIN: f32 = 1.5;
/// Side of a cell in the search grid.
const CELL: f32 = H + SKIN;
/// Particles that one thread takes at a time.
const BLOCK: usize = 256;
/// Longest move of a particle in one substep, in cells.
const MAX_MOVE: f32 = 3.0;
/// Least value of the solver's diagonal, about half of that inside calm liquid (0.057). The
/// gradients of a particle between two solids cancel out, and without this limit the solver
/// would answer with an almost unlimited pressure.
const MIN_DIAGONAL: f32 = 0.03;

const ITERATIONS: usize = 4;
const RELAXATION: f32 = 0.5;
/// Share of the last pressure that the next solve starts from.
const WARM_START: f32 = 0.9;
/// Share of an existing overlap that one substep repairs. A full repair would turn overlap into
/// speed, and the liquid would explode.
const REPAIR: f32 = 0.1;
/// Share of the neighbours' average velocity that a particle adopts in each tick.
const VISCOSITY: f32 = 0.03;

#[derive(Clone, Copy, Debug)]
pub enum Outline {
    /// Half extents.
    Box(Vector),
    /// Upright capsule: half length of its axis, and radius.
    Capsule(f32, f32),
}

/// A rigid body as the liquid sees it during one substep.
pub struct Immersed {
    pub pose: Pose,
    pub outline: Outline,
    pub centre_of_mass: Vector,
    pub linvel: Vector,
    pub angvel: f32,
    /// Result: the total impulse on the body.
    pub impulse: Vector,
    /// Result: the moment of the impulses about the centre of mass.
    pub torque_impulse: f32,
}

impl Immersed {
    pub fn new(body: &RigidBody, outline: Outline) -> Self {
        Self {
            pose: *body.position(),
            outline,
            centre_of_mass: body.center_of_mass(),
            linvel: body.linvel(),
            angvel: body.angvel(),
            impulse: Vector::ZERO,
            torque_impulse: 0.0,
        }
    }

    /// Signed distance from the surface, negative inside, and the outward normal.
    pub fn distance(&self, p: Vector) -> (f32, Vector) {
        let local = self.pose.inverse_transform_point(p);
        let (distance, normal) = match self.outline {
            Outline::Box(half) => {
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
            Outline::Capsule(half, radius) => {
                let d = local - Vector::new(0.0, local.y.clamp(-half, half));
                let r = d.length();
                (r - radius, if r > 1e-6 { d / r } else { Vector::X })
            }
        };
        (distance, self.pose.transform_vector(normal))
    }

    fn radius(&self) -> f32 {
        match self.outline {
            Outline::Box(half) => half.length(),
            Outline::Capsule(half, radius) => half + radius,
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

/// A particle near a body in the current substep.
struct Touch {
    particle: u32,
    body: u32,
    gradient: Vector,
    /// The nearest point on the body.
    at: Vector,
}

#[derive(Clone, Copy)]
struct Pair {
    other: u32,
    gradient: Vector,
}

/// The pairs of `BLOCK` consecutive particles in the current substep.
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

/// Particles sorted into the cells of a coarse grid.
#[derive(Default)]
struct Grid {
    across: usize,
    up: usize,
    /// First particle of each cell, and the number of particles at the end.
    starts: Vec<u32>,
}

impl Grid {
    fn column(&self, x: f32) -> usize {
        ((x / CELL).max(0.0) as usize).min(self.across - 1)
    }

    fn row(&self, y: f32) -> usize {
        ((y / CELL).max(0.0) as usize).min(self.up - 1)
    }

    fn cell(&self, p: Vector) -> usize {
        self.row(p.y) * self.across + self.column(p.x)
    }

    /// The particles in cells `left` to `right` of a row, both included.
    fn span(&self, row: usize, left: usize, right: usize) -> Range<usize> {
        let first = row * self.across;
        self.starts[first + left] as usize..self.starts[first + right + 1] as usize
    }

    /// Sorts the points into cells, and returns their new order. Points of one cell keep theirs.
    fn sort(&mut self, points: &[Vector], terrain: &Terrain) -> Vec<u32> {
        self.across = (terrain.width() as f32 / CELL) as usize + 1;
        self.up = (terrain.height() as f32 / CELL) as usize + 1;
        let mut starts = std::mem::take(&mut self.starts);
        starts.clear();
        starts.resize(self.across * self.up + 1, 0);
        for p in points {
            starts[self.cell(*p) + 1] += 1;
        }
        for cell in 1..starts.len() {
            starts[cell] += starts[cell - 1];
        }
        let mut next = starts.clone();
        let mut order = vec![0; points.len()];
        for (i, p) in points.iter().enumerate() {
            let slot = &mut next[self.cell(*p)];
            order[*slot as usize] = i as u32;
            *slot += 1;
        }
        self.starts = starts;
        order
    }
}

pub struct Liquid {
    // The state of each particle.
    positions: Vec<Vector>,
    velocities: Vec<Vector>,
    /// Pressure of the last solve, never positive.
    pressures: Vec<f32>,
    /// Particles that left the level so far.
    drained: usize,

    rest: f32,
    half_plane: HalfPlane,
    grid: Grid,
    /// Where each particle was when the neighbours were last searched. Empty before a search.
    searched_at: Vec<Vector>,
    /// End of each particle's part of `neighbours`, after a leading zero.
    ends: Vec<u32>,
    neighbours: Vec<u32>,

    // Values of the current substep.
    predicted: Vec<Vector>,
    blocks: Vec<Block>,
    ground_gradient: Vec<Vector>,
    /// Gradient of ground and bodies together.
    solid_gradient: Vec<Vector>,
    error: Vec<f32>,
    /// The part of the error that the current velocities cause.
    change: Vec<f32>,
    diagonal: Vec<f32>,
    shift: Vec<Vector>,
    touches: Vec<Touch>,
}

impl Liquid {
    pub fn new(positions: Vec<Vector>) -> Self {
        let mut liquid = Self {
            positions: vec![],
            velocities: vec![],
            pressures: vec![],
            drained: 0,
            rest: kernel::rest_density(),
            half_plane: HalfPlane::new(),
            grid: Grid::default(),
            searched_at: vec![],
            ends: vec![],
            neighbours: vec![],
            predicted: vec![],
            blocks: vec![],
            ground_gradient: vec![],
            solid_gradient: vec![],
            error: vec![],
            change: vec![],
            diagonal: vec![],
            shift: vec![],
            touches: vec![],
        };
        liquid.add(&positions);
        liquid
    }

    /// Adds particles at rest.
    pub fn add(&mut self, positions: &[Vector]) {
        self.positions.extend(positions);
        self.velocities.resize(self.positions.len(), Vector::ZERO);
        self.pressures.resize(self.positions.len(), 0.0);
        self.resize();
    }

    /// Fits the values of a substep to the number of particles, and forces a new search.
    fn resize(&mut self) {
        let n = self.positions.len();
        self.predicted.resize(n, Vector::ZERO);
        self.ground_gradient.resize(n, Vector::ZERO);
        self.shift.resize(n, Vector::ZERO);
        self.error.resize(n, 0.0);
        self.change.resize(n, 0.0);
        self.diagonal.resize(n, 0.0);
        self.blocks.resize_with(n.div_ceil(BLOCK), Block::default);
        self.searched_at.clear();
    }

    pub fn positions(&self) -> &[Vector] {
        &self.positions
    }

    pub fn velocities(&self) -> &[Vector] {
        &self.velocities
    }

    pub fn pressures(&self) -> &[f32] {
        &self.pressures
    }

    pub fn drained(&self) -> usize {
        self.drained
    }

    /// Gives every particle this velocity.
    #[cfg(test)]
    pub fn set_flow(&mut self, velocity: Vector) {
        self.velocities.fill(velocity);
    }

    /// Moves particles out of ground that has just been built in a rectangle.
    pub fn leave_ground(&mut self, low: Vector, high: Vector, terrain: &Terrain) {
        for p in &mut self.positions {
            let near = p.x >= low.x && p.y >= low.y && p.x < high.x && p.y < high.y;
            if !near || !terrain.solid_at(*p) {
                continue;
            }
            // The nearest empty cell, with a fixed order among equals.
            let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
            let free = (1..=8).find_map(|r| {
                [(0, r), (0, -r), (r, 0), (-r, 0)]
                    .into_iter()
                    .find(|(dx, dy)| !terrain.solid(x + dx, y + dy))
            });
            if let Some((dx, dy)) = free {
                *p = Vector::new((x + dx) as f32 + 0.5, (y + dy) as f32 + 0.5);
            }
        }
        self.searched_at.clear();
    }

    /// Advances the liquid by one substep and adds the resulting impulses to the bodies.
    pub fn substep(
        &mut self,
        dt: f32,
        gravity: Vector,
        terrain: &Terrain,
        bodies: &mut [Immersed],
    ) {
        self.drain(terrain);
        if self.positions.is_empty() {
            return;
        }
        self.predict(dt, gravity, terrain);
        let limit = (SKIN / 2.0) * (SKIN / 2.0);
        let moved = |(p, q): (&Vector, &Vector)| (*p - *q).length_squared() > limit;
        if self.searched_at.is_empty() || self.predicted.iter().zip(&self.searched_at).any(moved) {
            self.search(terrain);
        }
        self.measure(dt, terrain);
        self.measure_bodies(dt, bodies);
        self.solve();
        self.apply(dt, terrain, bodies);
    }

    /// Removes the particles that left the level. This is the only drain.
    fn drain(&mut self, terrain: &Terrain) {
        if self.positions.iter().all(|p| terrain.contains(*p)) {
            return;
        }
        let mut kept = 0;
        for i in 0..self.positions.len() {
            if terrain.contains(self.positions[i]) {
                self.positions[kept] = self.positions[i];
                self.velocities[kept] = self.velocities[i];
                self.pressures[kept] = self.pressures[i];
                kept += 1;
            }
        }
        self.drained += self.positions.len() - kept;
        self.positions.truncate(kept);
        self.velocities.truncate(kept);
        self.pressures.truncate(kept);
        self.resize();
    }

    fn predict(&mut self, dt: f32, gravity: Vector, terrain: &Terrain) {
        let max_speed = MAX_MOVE / dt;
        self.predicted
            .par_iter_mut()
            .zip(&mut self.velocities)
            .zip(&self.positions)
            .with_min_len(BLOCK)
            .for_each(|((p, v), x)| {
                *v = (*v + gravity * dt).clamp_length_max(max_speed);
                *p = terrain.sweep(*x, *v * dt);
            });
    }

    /// Sorts the particles by grid cell and lists the neighbours of each.
    fn search(&mut self, terrain: &Terrain) {
        fn reorder<T: Copy>(values: &mut Vec<T>, order: &[u32]) {
            *values = order.iter().map(|&i| values[i as usize]).collect();
        }
        let order = self.grid.sort(&self.predicted, terrain);
        reorder(&mut self.positions, &order);
        reorder(&mut self.velocities, &order);
        reorder(&mut self.pressures, &order);
        reorder(&mut self.predicted, &order);
        self.searched_at.clone_from(&self.predicted);

        let (points, grid) = (&self.predicted, &self.grid);
        let lists: Vec<(Vec<u32>, Vec<u32>)> = points
            .par_chunks(BLOCK)
            .enumerate()
            .map(|(b, block)| {
                let mut counts = Vec::with_capacity(BLOCK);
                let mut list = Vec::with_capacity(BLOCK * 24);
                for (k, p) in block.iter().enumerate() {
                    let (i, before) = (b * BLOCK + k, list.len());
                    let (column, row) = (grid.column(p.x), grid.row(p.y));
                    let left = column.saturating_sub(1);
                    let right = (column + 1).min(grid.across - 1);
                    for near in row.saturating_sub(1)..=(row + 1).min(grid.up - 1) {
                        for j in grid.span(near, left, right) {
                            if j != i && (points[j] - *p).length_squared() < CELL * CELL {
                                list.push(j as u32);
                            }
                        }
                    }
                    counts.push((list.len() - before) as u32);
                }
                (counts, list)
            })
            .collect();
        self.ends.clear();
        self.ends.push(0);
        self.neighbours.clear();
        let mut total = 0;
        for (counts, list) in lists {
            for count in counts {
                total += count;
                self.ends.push(total);
            }
            self.neighbours.extend(list);
        }
    }

    /// Density and gradients at the predicted positions, from liquid and ground.
    fn measure(&mut self, dt: f32, terrain: &Terrain) {
        let own = kernel::w(0.0);
        let (points, velocities) = (&self.predicted, &self.velocities);
        let (ends, neighbours) = (&self.ends, &self.neighbours);
        self.blocks
            .par_iter_mut()
            .zip(self.error.par_chunks_mut(BLOCK))
            .zip(self.change.par_chunks_mut(BLOCK))
            .zip(self.diagonal.par_chunks_mut(BLOCK))
            .zip(self.ground_gradient.par_chunks_mut(BLOCK))
            .zip(self.shift.par_chunks_mut(BLOCK))
            .enumerate()
            .for_each(
                |(b, (((((block, errors), changes), diagonals), grounds), sums))| {
                    block.pairs.clear();
                    block.ends.clear();
                    for k in 0..errors.len() {
                        let i = b * BLOCK + k;
                        let (p, v) = (points[i], velocities[i]);
                        let (mut density, ground) = terrain.sample(p);
                        density += own;
                        let mut change = ground.dot(v);
                        let mut sum = ground;
                        let mut squares = 0.0;
                        for &other in &neighbours[ends[i] as usize..ends[i + 1] as usize] {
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
                        grounds[k] = ground;
                        sums[k] = sum; // the total gradient, until `measure_bodies` has used it
                    }
                },
            );
    }

    /// Adds what the bodies contribute, and turns densities into errors.
    fn measure_bodies(&mut self, dt: f32, bodies: &[Immersed]) {
        self.touches.clear();
        self.solid_gradient.clone_from(&self.ground_gradient);
        for (b, body) in bodies.iter().enumerate() {
            let reach = body.radius() + H + SKIN;
            let centre = body.pose.translation;
            let left = self.grid.column(centre.x - reach);
            let right = self.grid.column(centre.x + reach);
            for row in self.grid.row(centre.y - reach)..=self.grid.row(centre.y + reach) {
                for i in self.grid.span(row, left, right) {
                    let p = self.predicted[i];
                    let (distance, normal) = body.distance(p);
                    if distance >= H {
                        continue;
                    }
                    let (value, slope) = self.half_plane.sample(distance);
                    let gradient = normal * slope;
                    let at = p - normal * distance.max(0.0);
                    // The body moves during this substep too.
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
        for i in 0..self.predicted.len() {
            let error = self.error[i] / self.rest - 1.0;
            let overlap = (error - self.change[i] / self.rest).max(0.0);
            self.error[i] = error - overlap * (1.0 - REPAIR);
            let squares = self.diagonal[i] + self.shift[i].length_squared();
            self.diagonal[i] = (squares / (self.rest * self.rest)).max(MIN_DIAGONAL);
        }
    }

    /// Finds the pressures with projected Jacobi iterations on the linearised error.
    fn solve(&mut self) {
        for (pressure, error) in self.pressures.iter_mut().zip(&self.error) {
            // A particle in thin spray has no pressure to carry over.
            *pressure *= if *error < -0.2 { 0.0 } else { WARM_START };
        }
        for _ in 0..ITERATIONS {
            self.shift_from_pressure();
            let (shift, rest) = (&self.shift, self.rest);
            self.blocks
                .par_iter()
                .zip(self.pressures.par_chunks_mut(BLOCK))
                .enumerate()
                .for_each(|(b, (block, pressures))| {
                    for (k, pairs) in block.particles().enumerate() {
                        let i = b * BLOCK + k;
                        let own = shift[i];
                        let mut change = self.solid_gradient[i].dot(own);
                        for pair in pairs {
                            change += pair.gradient.dot(own - shift[pair.other as usize]);
                        }
                        let error = self.error[i] + change / rest;
                        let step = RELAXATION * error / self.diagonal[i];
                        pressures[k] = (pressures[k] - step).min(0.0);
                    }
                });
        }
        self.shift_from_pressure();
    }

    /// The moves that the current pressures cause.
    fn shift_from_pressure(&mut self) {
        let (pressures, solid, rest) = (&self.pressures, &self.solid_gradient, self.rest);
        self.blocks
            .par_iter()
            .zip(self.shift.par_chunks_mut(BLOCK))
            .enumerate()
            .for_each(|(b, (block, shifts))| {
                for (k, pairs) in block.particles().enumerate() {
                    let i = b * BLOCK + k;
                    let own = pressures[i];
                    let mut sum = solid[i] * own;
                    for pair in pairs {
                        sum += pair.gradient * (own + pressures[pair.other as usize]);
                    }
                    shifts[k] = sum / rest;
                }
            });
    }

    fn apply(&mut self, dt: f32, terrain: &Terrain, bodies: &mut [Immersed]) {
        // The liquid has a density of 1 per cell².
        let mass = PARTICLE_AREA;
        self.predicted
            .par_iter_mut()
            .zip(&self.shift)
            .with_min_len(BLOCK)
            .for_each(|(p, shift)| *p = terrain.sweep(*p, shift.clamp_length_max(MAX_MOVE)));
        for touch in &self.touches {
            let pressure = self.pressures[touch.particle as usize];
            let shift = touch.gradient * (pressure / self.rest);
            bodies[touch.body as usize].push(shift * (-mass / dt), touch.at);
        }
        self.velocities
            .par_iter_mut()
            .zip(&mut self.positions)
            .zip(&self.predicted)
            .with_min_len(BLOCK)
            .for_each(|((v, x), p)| {
                *v = (*p - *x) / dt;
                *x = *p;
            });
        // Pressure alone does not stop a fast particle. One that is inside a body goes to the
        // surface and loses its speed towards the body. The move itself must not become speed.
        for touch in &self.touches {
            let i = touch.particle as usize;
            let body = &mut bodies[touch.body as usize];
            let (distance, normal) = body.distance(self.positions[i]);
            if distance < 0.0 {
                self.positions[i] = terrain.sweep(self.positions[i], normal * -distance);
                let approach = (self.velocities[i] - body.velocity_at(touch.at)).dot(normal);
                if approach < 0.0 {
                    self.velocities[i] -= normal * approach;
                    body.push(normal * (approach * mass), touch.at);
                }
            }
        }
    }

    /// Blends velocities between neighbours. Runs once in each tick.
    pub fn smooth(&mut self) {
        if self.searched_at.is_empty() {
            return;
        }
        let (points, velocities) = (&self.positions, &self.velocities);
        let (ends, neighbours, rest) = (&self.ends, &self.neighbours, self.rest);
        self.shift
            .par_iter_mut()
            .enumerate()
            .with_min_len(BLOCK)
            .for_each(|(i, out)| {
                let mut sum = Vector::ZERO;
                for &j in &neighbours[ends[i] as usize..ends[i + 1] as usize] {
                    let j = j as usize;
                    let r2 = (points[i] - points[j]).length_squared();
                    if r2 < H * H {
                        sum += (velocities[j] - velocities[i]) * kernel::w(r2.sqrt());
                    }
                }
                *out = velocities[i] + sum * (VISCOSITY / rest);
            });
        std::mem::swap(&mut self.velocities, &mut self.shift);
    }
}

/// Where the liquid stands, for the rules about walkers. Made once in each tick.
#[derive(Default)]
pub struct Gauge {
    grid: Grid,
    points: Vec<Vector>,
    velocities: Vec<Vector>,
}

impl Gauge {
    /// Height of a layer, in cells.
    pub const LAYER: f32 = 2.0;
    /// Least number of particles in a layer that is liquid. A full layer 12 cells wide has 6.
    pub const FULL: usize = 3;

    pub fn read(&mut self, liquid: &Liquid, terrain: &Terrain) {
        let order = self.grid.sort(&liquid.positions, terrain);
        let points = &liquid.positions;
        self.points.clear();
        self.points
            .extend(order.iter().map(|&i| points[i as usize]));
        let velocities = &liquid.velocities;
        self.velocities.clear();
        self.velocities
            .extend(order.iter().map(|&i| velocities[i as usize]));
    }

    /// Number of particles in the layer from `p` upwards, and the height of the highest.
    fn layer(&self, p: Vector, reach: f32) -> (usize, f32) {
        self.count(p.x - reach, p.x + reach, p.y)
    }

    /// The same for the layer from this height upwards, between two columns.
    fn count(&self, left: f32, right: f32, low: f32) -> (usize, f32) {
        let (mut count, mut top) = (0, low);
        for row in self.grid.row(low)..=self.grid.row(low + Self::LAYER) {
            let span = self
                .grid
                .span(row, self.grid.column(left), self.grid.column(right));
            for q in &self.points[span] {
                if q.x >= left && q.x < right && q.y >= low && q.y < low + Self::LAYER {
                    count += 1;
                    top = top.max(q.y);
                }
            }
        }
        (count, top)
    }

    /// Whether liquid stands or flows directly above this point, within `reach` to each side.
    pub fn covers(&self, p: Vector, reach: f32) -> bool {
        !self.points.is_empty() && self.layer(p, reach).0 >= Self::FULL
    }

    /// Number of particles in the layer from this height upwards, in these columns of cells.
    pub fn particles(&self, low: f32, columns: &Range<i32>) -> usize {
        if self.points.is_empty() {
            return 0;
        }
        self.count(columns.start as f32, columns.end as f32, low).0
    }

    /// Whether liquid reaches a body with its feet here. Fewer than 3 particles are spray.
    pub fn reaches(&self, feet: Vector) -> bool {
        // A particle reaches 1 cell above its centre.
        const SIDE: f32 = 9.0;
        const DOWN: f32 = 1.0;
        const UP: f32 = 11.0;
        if self.points.is_empty() {
            return false;
        }
        let (left, right) = (feet.x - SIDE, feet.x + SIDE);
        let (left, right) = (self.grid.column(left), self.grid.column(right));
        (self.grid.row(feet.y - DOWN)..=self.grid.row(feet.y + UP))
            .flat_map(|row| &self.points[self.grid.span(row, left, right)])
            .filter(|p| (p.x - feet.x).abs() < SIDE && (-DOWN..UP).contains(&(p.y - feet.y)))
            .nth(Self::FULL - 1)
            .is_some()
    }

    /// Whether any particle is so near to this point, to each side and up and down.
    pub fn wets(&self, p: Vector, reach: f32) -> bool {
        if self.points.is_empty() {
            return false;
        }
        let (left, right) = (self.grid.column(p.x - reach), self.grid.column(p.x + reach));
        (self.grid.row(p.y - reach)..=self.grid.row(p.y + reach)).any(|row| {
            let points = &self.points[self.grid.span(row, left, right)];
            points.iter().any(|q| (*q - p).abs().max_element() < reach)
        })
    }

    /// Height of the surface round a swimmer with its feet here: the middle one of the tops of 7
    /// columns, each 4 cells wide, so that spray does not count. Also the average flow there.
    pub fn surface(&self, feet: Vector) -> Option<(f32, Vector)> {
        const WIDTH: f32 = 4.0;
        const COLUMNS: usize = 7;
        if self.points.is_empty() {
            return None;
        }
        let left = feet.x - WIDTH * COLUMNS as f32 / 2.0;
        let right = left + WIDTH * COLUMNS as f32;
        let (low, high) = (feet.y - 6.0, feet.y + 16.0);
        let mut tops = [f32::NEG_INFINITY; COLUMNS];
        let (mut flow, mut count) = (Vector::ZERO, 0);
        for row in self.grid.row(low)..=self.grid.row(high) {
            let span = self
                .grid
                .span(row, self.grid.column(left), self.grid.column(right));
            for (q, v) in self.points[span.clone()].iter().zip(&self.velocities[span]) {
                if q.x >= left && q.x < right && q.y >= low && q.y < high {
                    let column = (((q.x - left) / WIDTH) as usize).min(COLUMNS - 1);
                    // A particle reaches 1 cell above its centre.
                    tops[column] = tops[column].max(q.y + 1.0);
                    flow += *v;
                    count += 1;
                }
            }
        }
        // Columns in ground have no liquid.
        tops.sort_by(|a, b| b.total_cmp(a));
        let wet = tops.iter().filter(|top| top.is_finite()).count();
        (wet >= 3).then(|| (tops[wet / 2], flow / count as f32))
    }

    /// Depth of the liquid above this point, without gaps, up to the height of a walker.
    pub fn depth(&self, p: Vector, reach: f32) -> f32 {
        let mut depth = 0.0;
        if self.points.is_empty() {
            return depth;
        }
        for layer in 0..5 {
            let above = Vector::new(0.0, layer as f32 * Self::LAYER);
            let (count, top) = self.layer(p + above, reach);
            if count < Self::FULL {
                break;
            }
            // A particle reaches 1 cell above its centre.
            depth = top + 1.0 - p.y;
        }
        depth
    }
}
