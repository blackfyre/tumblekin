//! One simulated world, advanced one fixed tick at a time.

use crate::liquid::{BodyShape, Liquid, LiquidBody};
use crate::terrain::Terrain;
use rapier2d::prelude::*;

pub const TICKS_PER_SECOND: u32 = 60;
pub const SUBSTEPS: u32 = 8;
const DT: f32 = 1.0 / (TICKS_PER_SECOND * SUBSTEPS) as f32;
/// 9.81 m/s² at 16 cells per metre.
const GRAVITY: Vector = Vector::new(0.0, -156.96);

pub const WALKER_WIDTH: f32 = 6.0;
pub const WALKER_HEIGHT: f32 = 10.0;
/// Width of the ground that carries a standing walker. Narrower than its body, so that it can
/// stand on a slope. Its sides then reach into the slope.
const FOOT_WIDTH: f32 = 2.0;
const CAPSULE_RADIUS: f32 = 3.0;
const CAPSULE_HALF: f32 = 2.0;
/// Below this speed, for this many ticks on supporting ground, a thrown walker recovers.
const CALM_SPEED: f32 = 8.0;
const CALM_TICKS: u32 = 30;

pub const ARM_LENGTH: f32 = 72.0;
pub const ARM_HALF_THICKNESS: f32 = 2.0;
const ARM_LIP: f32 = 3.0;
const ARM_CUP: f32 = 38.0;
const ARM_TICKS_UP: u32 = 60;
/// Angular speed that the arm's motor aims for, in radians per second.
const ARM_THROW_SPEED: f32 = 8.0;

const TERRAIN: Group = Group::GROUP_1;
const CRATE: Group = Group::GROUP_2;
const WALKER: Group = Group::GROUP_3;
const ARM: Group = Group::GROUP_4;

fn groups(own: Group, with: Group) -> InteractionGroups {
    InteractionGroups::new(own, with, InteractionTestMode::And)
}

/// Something that the player, or a scripted scene, does in a given tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Removes a circle of terrain.
    Carve {
        centre: Vector,
        radius: f32,
    },
    /// Adds a square crate.
    Crate {
        centre: Vector,
        size: f32,
        density: f32,
    },
    /// Puts standing walkers on the catapult. Stands in for walking, which the spike leaves out.
    Load {
        count: usize,
    },
    Fire,
}

/// Actions with the tick in which they happen, in order.
pub type Script = Vec<(u32, Action)>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Walker {
    /// Agent on the terrain grid.
    Standing { feet: Vector },
    /// Agent on the catapult's arm, at this distance along it.
    Riding { along: f32 },
    /// Physics body, with the number of consecutive ticks that it has been calm.
    Thrown { body: RigidBodyHandle, calm: u32 },
    /// Left the level.
    Lost,
}

pub struct Crate {
    pub body: RigidBodyHandle,
    pub half: f32,
}

pub struct Catapult {
    pub arm: RigidBodyHandle,
    pub pivot: Vector,
    joint: ImpulseJointHandle,
    /// Ticks until the arm is lowered again.
    raised: u32,
}

pub struct Simulation {
    pub world: PhysicsWorld,
    pub terrain: Terrain,
    pub liquid: Liquid,
    pub crates: Vec<Crate>,
    pub walkers: Vec<Walker>,
    pub catapult: Option<Catapult>,
    pub tick: u32,
    /// Largest position change caused by a walker changing state, for gate F8. Not simulated state.
    pub largest_handover: f32,
    /// The same for the middle of the walker, which rises when a lying walker stands up.
    pub largest_rise: f32,
    pool: rayon::ThreadPool,
}

impl Simulation {
    /// An empty level. `build` fills terrain cells before colliders are made from them.
    pub fn new(
        width: usize,
        height: usize,
        threads: usize,
        particles: Vec<Vector>,
        build: impl FnOnce(&mut Terrain),
    ) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = GRAVITY;
        world.integration_parameters.dt = DT;
        world.integration_parameters.length_unit = 16.0;
        // Many small steps replace many solver iterations.
        world.integration_parameters.num_solver_iterations = 2;
        let mut terrain = Terrain::new(width, height, groups(TERRAIN, CRATE | WALKER));
        build(&mut terrain);
        terrain.rebuild_all(&mut world);
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
        Self {
            world,
            terrain,
            liquid: Liquid::new(particles),
            crates: vec![],
            walkers: vec![],
            catapult: None,
            tick: 0,
            largest_handover: 0.0,
            largest_rise: 0.0,
            pool: pool.expect("starting worker threads"),
        }
    }

    pub fn add_walkers(&mut self, feet: impl IntoIterator<Item = Vector>) {
        self.walkers
            .extend(feet.into_iter().map(|feet| Walker::Standing { feet }));
    }

    pub fn add_crate(&mut self, centre: Vector, size: f32, density: f32) {
        let half = size / 2.0;
        let (body, _) = self.world.insert(
            RigidBodyBuilder::dynamic().translation(centre),
            ColliderBuilder::cuboid(half, half)
                .density(density)
                .friction(0.6)
                .collision_groups(groups(CRATE, Group::ALL)),
        );
        self.crates.push(Crate { body, half });
    }

    /// Adds the catapult. At rest its arm lies level, to the left of the pivot.
    pub fn add_catapult(&mut self, pivot: Vector) {
        let base = self
            .world
            .insert_body(RigidBodyBuilder::fixed().translation(pivot));
        let half = ARM_LENGTH / 2.0;
        let part = |x: f32, y: f32, hx: f32, hy: f32| {
            ColliderBuilder::cuboid(hx, hy)
                .translation(Vector::new(x, y))
                .density(1.0)
                .friction(0.8)
                .collision_groups(groups(ARM, CRATE | WALKER))
        };
        let lip_y = ARM_HALF_THICKNESS + ARM_LIP / 2.0;
        let (arm, _) = self.world.insert(
            RigidBodyBuilder::dynamic().translation(pivot - Vector::new(half, 0.0)),
            part(0.0, 0.0, half, ARM_HALF_THICKNESS),
        );
        for x in [1.0 - half, 1.0 - half + ARM_CUP] {
            self.world
                .insert_collider(part(x, lip_y, 1.0, ARM_LIP / 2.0), Some(arm));
        }
        let joint = RevoluteJointBuilder::new()
            .local_anchor1(Vector::ZERO)
            .local_anchor2(Vector::new(half, 0.0))
            .limits([-0.85, 0.0])
            .motor_velocity(0.5, 20.0)
            .motor_max_force(6.0e7);
        let joint = self.world.insert_impulse_joint(base, arm, joint);
        self.catapult = Some(Catapult {
            arm,
            pivot,
            joint,
            raised: 0,
        });
    }

    /// Applies the actions, then advances the world by exactly one tick.
    pub fn step(&mut self, actions: &[Action]) {
        for action in actions {
            self.act(*action);
        }
        for _ in 0..SUBSTEPS {
            self.substep();
        }
        let Self { liquid, pool, .. } = self;
        pool.install(|| liquid.smooth_velocities());
        self.update_catapult();
        self.update_walkers();
        self.tick += 1;
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Carve { centre, radius } => {
                self.terrain.carve(centre, radius, &mut self.world);
            }
            Action::Crate {
                centre,
                size,
                density,
            } => self.add_crate(centre, size, density),
            Action::Load { count } => self.load_catapult(count),
            Action::Fire => self.fire(),
        }
    }

    fn substep(&mut self) {
        let mut handles = Vec::new();
        let mut bodies = Vec::new();
        let mut add = |handle: RigidBodyHandle, shape: BodyShape| {
            let body = &self.world.bodies[handle];
            handles.push(handle);
            bodies.push(LiquidBody {
                pose: *body.position(),
                shape,
                centre_of_mass: body.center_of_mass(),
                linvel: body.linvel(),
                angvel: body.angvel(),
                impulse: Vector::ZERO,
                torque_impulse: 0.0,
            });
        };
        for item in &self.crates {
            add(item.body, BodyShape::Box(Vector::splat(item.half)));
        }
        for walker in &self.walkers {
            if let Walker::Thrown { body, .. } = walker {
                add(*body, BodyShape::Capsule(CAPSULE_HALF, CAPSULE_RADIUS));
            }
        }
        if let Some(catapult) = &self.catapult {
            add(
                catapult.arm,
                BodyShape::Box(Vector::new(ARM_LENGTH / 2.0, ARM_HALF_THICKNESS)),
            );
        }
        let Self {
            liquid,
            terrain,
            pool,
            ..
        } = self;
        pool.install(|| liquid.substep(DT, GRAVITY, terrain, &mut bodies));
        for (handle, result) in handles.iter().zip(&bodies) {
            if result.impulse != Vector::ZERO || result.torque_impulse != 0.0 {
                let body = &mut self.world.bodies[*handle];
                body.apply_impulse(result.impulse, true);
                body.apply_torque_impulse(result.torque_impulse, true);
            }
        }
        self.world.step();
    }

    // ── Catapult ────────────────────────────────────────────────────────

    fn set_arm_motor(&mut self, velocity: f32) {
        if let Some(catapult) = &self.catapult
            && let Some(joint) = self.world.impulse_joints.get_mut(catapult.joint, true)
        {
            joint
                .data
                .set_motor_velocity(JointAxis::AngX, velocity, 20.0);
        }
    }

    fn load_catapult(&mut self, count: usize) {
        let Some(catapult) = &self.catapult else {
            return;
        };
        if catapult.raised > 0 {
            return;
        }
        let standing = self
            .walkers
            .iter_mut()
            .filter(|w| matches!(w, Walker::Standing { .. }));
        for (k, walker) in standing.take(count).enumerate() {
            let along = -ARM_LENGTH / 2.0 + 5.5 + 2.9 * (k % 11) as f32;
            *walker = Walker::Riding { along };
        }
    }

    fn fire(&mut self) {
        let Some(catapult) = &mut self.catapult else {
            return;
        };
        if catapult.raised > 0 {
            return;
        }
        catapult.raised = ARM_TICKS_UP;
        for i in 0..self.walkers.len() {
            if matches!(self.walkers[i], Walker::Riding { .. }) {
                self.throw(i);
            }
        }
        self.set_arm_motor(-ARM_THROW_SPEED);
    }

    fn update_catapult(&mut self) {
        let Some(catapult) = &mut self.catapult else {
            return;
        };
        if catapult.raised > 0 {
            catapult.raised -= 1;
            if catapult.raised == 0 {
                self.set_arm_motor(0.5);
            }
        }
    }

    // ── Walkers ─────────────────────────────────────────────────────────

    /// The point on the ground, or in the air, below the middle of the walker.
    pub fn feet(&self, walker: &Walker) -> Option<Vector> {
        match walker {
            Walker::Standing { feet } => Some(*feet),
            Walker::Riding { along } => {
                let arm = &self.world.bodies[self.catapult.as_ref()?.arm];
                Some(
                    arm.position()
                        .transform_point(Vector::new(*along, ARM_HALF_THICKNESS)),
                )
            }
            Walker::Thrown { body, .. } => {
                let pose = self.world.bodies[*body].position();
                let axis = pose.transform_vector(Vector::Y);
                let low = CAPSULE_HALF * axis.y.abs() + CAPSULE_RADIUS;
                Some(pose.translation - Vector::new(0.0, low))
            }
            Walker::Lost => None,
        }
    }

    /// Turns an agent into a physics body in the same place.
    fn throw(&mut self, index: usize) {
        let Some(feet) = self.feet(&self.walkers[index]) else {
            return;
        };
        let (body, _) = self.world.insert(
            RigidBodyBuilder::dynamic()
                .translation(feet + Vector::new(0.0, WALKER_HEIGHT / 2.0))
                .ccd_enabled(true),
            ColliderBuilder::capsule_y(CAPSULE_HALF, CAPSULE_RADIUS)
                .density(0.9)
                .friction(0.8)
                .collision_groups(groups(WALKER, TERRAIN | CRATE | ARM)),
        );
        self.walkers[index] = Walker::Thrown { body, calm: 0 };
        self.note_handover(index, feet);
    }

    /// Turns an agent into a physics body with the given velocity.
    pub fn launch(&mut self, index: usize, velocity: Vector) {
        self.throw(index);
        if let Walker::Thrown { body, .. } = self.walkers[index] {
            self.world.bodies[body].set_linvel(velocity, true);
        }
    }

    fn note_handover(&mut self, index: usize, before: Vector) {
        if let Some(after) = self.feet(&self.walkers[index]) {
            self.largest_handover = self.largest_handover.max((after - before).length());
        }
    }

    /// Whether any cell of the row is solid, over the width of a walker's feet.
    fn row_solid(&self, feet: Vector, row: i32) -> bool {
        let left = (feet.x - FOOT_WIDTH / 2.0).floor() as i32;
        let right = (feet.x + FOOT_WIDTH / 2.0).ceil() as i32;
        (left..right).any(|x| self.terrain.solid(x, row))
    }

    /// The nearest place, at most one cell up or down, where a walker can stand upright.
    fn footing(&self, feet: Vector) -> Option<Vector> {
        let base = feet.y.round() as i32;
        [base, base + 1, base - 1].into_iter().find_map(|y| {
            let height = WALKER_HEIGHT as i32;
            let free = (y..y + height).all(|row| !self.row_solid(feet, row));
            let near = (y as f32 - feet.y).abs() <= 1.0;
            (near && free && self.row_solid(feet, y - 1)).then_some(Vector::new(feet.x, y as f32))
        })
    }

    fn update_walkers(&mut self) {
        for i in 0..self.walkers.len() {
            match self.walkers[i] {
                Walker::Standing { feet } => {
                    if !self.row_solid(feet, feet.y as i32 - 1) {
                        self.throw(i);
                    }
                }
                Walker::Thrown { body, calm } => {
                    let state = &self.world.bodies[body];
                    let speed = state.linvel().length();
                    if !self.terrain.contains(state.translation()) {
                        self.world.remove_body(body);
                        self.walkers[i] = Walker::Lost;
                        continue;
                    }
                    let footing = self
                        .feet(&self.walkers[i])
                        .and_then(|feet| self.footing(feet));
                    let calm = if speed < CALM_SPEED && footing.is_some() {
                        calm + 1
                    } else {
                        0
                    };
                    match footing {
                        Some(footing) if calm >= CALM_TICKS => {
                            let before = self.feet(&self.walkers[i]).unwrap_or(footing);
                            let lying = self.world.bodies[body].translation();
                            let middle = footing + Vector::new(0.0, WALKER_HEIGHT / 2.0);
                            self.largest_rise = self.largest_rise.max((middle - lying).length());
                            self.world.remove_body(body);
                            self.walkers[i] = Walker::Standing { feet: footing };
                            self.note_handover(i, before);
                        }
                        _ => self.walkers[i] = Walker::Thrown { body, calm },
                    }
                }
                Walker::Riding { .. } | Walker::Lost => {}
            }
        }
    }

    // ── State hash ──────────────────────────────────────────────────────

    /// Hash of the complete state. Equal states give equal hashes in every process.
    pub fn hash(&self) -> u64 {
        let mut h = Hasher(0xcbf2_9ce4_8422_2325);
        h.word(u64::from(self.tick));
        for row in self.terrain.cells().as_chunks::<8>().0 {
            h.word(u64::from_le_bytes(*row));
        }
        h.word(self.liquid.len() as u64);
        h.word(self.liquid.drained as u64);
        for (p, v) in self.liquid.positions.iter().zip(&self.liquid.velocities) {
            h.pair(*p);
            h.pair(*v);
        }
        for pressure in self.liquid.pressures() {
            h.word(u64::from(pressure.to_bits()));
        }
        for item in &self.crates {
            self.hash_body(&mut h, item.body);
        }
        for walker in &self.walkers {
            match walker {
                Walker::Standing { feet } => {
                    h.word(1);
                    h.pair(*feet);
                }
                Walker::Riding { along } => {
                    h.word(2);
                    h.word(u64::from(along.to_bits()));
                }
                Walker::Thrown { body, calm } => {
                    h.word(3);
                    h.word(u64::from(*calm));
                    self.hash_body(&mut h, *body);
                }
                Walker::Lost => h.word(4),
            }
        }
        if let Some(catapult) = &self.catapult {
            h.word(u64::from(catapult.raised));
            self.hash_body(&mut h, catapult.arm);
        }
        h.0
    }

    fn hash_body(&self, h: &mut Hasher, handle: RigidBodyHandle) {
        let body = &self.world.bodies[handle];
        let pose = body.position();
        h.pair(pose.translation);
        h.pair(Vector::new(pose.rotation.re, pose.rotation.im));
        h.pair(body.linvel());
        h.word(u64::from(body.angvel().to_bits()));
        h.word(u64::from(body.is_sleeping()));
    }
}

/// FNV-1a over 64-bit words, with an extra mix because plain FNV spreads high bits poorly.
struct Hasher(u64);

impl Hasher {
    fn word(&mut self, value: u64) {
        self.0 = (self.0 ^ value).wrapping_mul(0x0000_0100_0000_01b3);
        self.0 ^= self.0 >> 32;
    }

    fn pair(&mut self, v: Vector) {
        self.word(u64::from(v.x.to_bits()) << 32 | u64::from(v.y.to_bits()));
    }
}
