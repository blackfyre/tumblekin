//! One simulated world, advanced one fixed tick at a time.

use crate::catapult::{self, Catapult};
use crate::hash::Hasher;
use crate::level::Level;
use crate::liquid::{Gauge, Immersed, Liquid, Outline};
use crate::occupancy::{Cover, Occupancy};
use crate::supply::{Item, Supply};
use crate::terrain::{Material, Terrain};
use crate::walker::{self, Cause, Facing, Skill, State, Walker};
use rapier2d::parry::query::intersection_test;
use rapier2d::prelude::*;

pub const TICKS_PER_SECOND: u32 = 60;
pub(crate) const SUBSTEPS: u32 = 8;
const DT: f32 = 1.0 / (TICKS_PER_SECOND * SUBSTEPS) as f32;
/// 9.81 m/s² at 16 cells per metre.
pub(crate) const GRAVITY: f32 = 156.96;

pub const MAX_WALKERS: usize = 100;
pub const MAX_CRATES: usize = 30;
pub const MAX_PARTICLES: usize = 5000;

/// Side of the crates that the player can place.
pub(crate) const CRATE_SIZE: i32 = 12;
/// Largest circle that the player can remove.
const MAX_RADIUS: i32 = 32;

/// Ticks from the start of Clear all to its end, in which the player can call it off.
pub const CLEAR_COUNTDOWN: u32 = 180;
/// Ticks after the countdown in which walkers in the air can come down. Then everybody is lost,
/// wherever it is, so that Clear all always ends. No fall through a level takes so long.
pub(crate) const CLEAR_PATIENCE: u32 = 600;

pub(crate) const TERRAIN: Group = Group::GROUP_1;
pub(crate) const CRATE: Group = Group::GROUP_2;
pub(crate) const WALKER: Group = Group::GROUP_3;
pub(crate) const ARM: Group = Group::GROUP_4;

pub(crate) fn groups(own: Group, with: Group) -> InteractionGroups {
    InteractionGroups::new(own, with, InteractionTestMode::And)
}

/// The contacts of a collider, each with the other collider. The physics world keeps the contacts
/// of a removed body until its next step, so this leaves out what is gone.
pub(crate) fn contacts(
    world: &PhysicsWorld,
    own: ColliderHandle,
) -> impl Iterator<Item = (&ContactPair, &Collider)> {
    world.contact_pairs_with(own).filter_map(move |pair| {
        let other = if pair.collider1 == own {
            pair.collider2
        } else {
            pair.collider1
        };
        Some((pair, world.colliders.get(other)?))
    })
}

/// The crates on offer. The spike showed that this size needs densities far from the liquid's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrateKind {
    Light,
    Heavy,
}

impl CrateKind {
    pub(crate) fn density(self) -> f32 {
        match self {
            Self::Light => 0.3,
            Self::Heavy => 3.0,
        }
    }
}

/// Something that the player does. Positions are whole cells, so a recording is exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A walker enters through the hatch.
    Spawn,
    /// Places a crate with its centre on a corner between cells.
    Crate { kind: CrateKind, x: i32, y: i32 },
    /// Adds up to 12 particles around a point.
    Pour { x: i32, y: i32 },
    /// Removes a circle of ground, except rock.
    Carve { x: i32, y: i32, radius: i32 },
    /// Fires the catapult. An open bucket closes first, in the same tick.
    Fire,
    /// Opens the bucket of the catapult, or closes it.
    Bucket,
    /// Gives a skill to the walker with this number.
    Assign { walker: u32, skill: Skill },
    /// Ends the skill of a blocking walker.
    Release { walker: u32 },
    /// Starts the countdown of Clear all, or calls it off. The game asks for a second press first.
    Clear,
}

/// Why an action changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    WalkerLimit,
    CrateLimit,
    LiquidLimit,
    /// The place is not free, or lies outside the level.
    NotFree,
    NothingToRemove,
    /// The level has no such device, or it is not ready.
    NotReady,
    NoSuchWalker,
    /// The walker is falling, thrown, floating or getting up.
    NotOnGround,
    /// The skill cannot work here, or the walker has it already.
    NotPossible,
    /// The level does not have this skill or tool.
    NotOffered,
    /// The level's number for it is used up.
    UsedUp,
    /// Clear all is running.
    Clearing,
    /// No walker is active.
    NobodyThere,
}

/// What Clear all does at the moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clearing {
    /// So many ticks are left until everybody winds down.
    Countdown(u32),
    /// Those in the air wind down when they come down, or after so many more ticks.
    WindingDown(u32),
}

/// A walker that was lost in a tick, for the picture of its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loss {
    pub walker: u32,
    pub cause: Cause,
    pub feet: Vector,
    pub facing: Facing,
}

/// What happened in a tick that the state no longer shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// The refused actions, by their place in the list, with the reason.
    pub refused: Vec<(usize, Refusal)>,
    /// Numbers of the walkers that were rescued.
    pub rescued: Vec<u32>,
    pub lost: Vec<Loss>,
    pub broken: Vec<BrokenCrate>,
}

/// The parts of a tick whose cost can be measured on their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Liquid,
    /// Crates, the catapult's arm, and walkers that are thrown or float.
    Bodies,
    /// The rules of the walkers, and what they need to know about the liquid.
    Walkers,
    /// The player's actions, and what lies between the other parts.
    Rest,
}

/// A crate that the catapult's arm broke in a tick, for the picture of its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrokenCrate {
    pub pose: Pose,
    pub density: f32,
}

pub struct Crate {
    pub(crate) body: RigidBodyHandle,
    pub half: f32,
    pub density: f32,
}

pub struct Simulation {
    pub(crate) world: PhysicsWorld,
    pub(crate) terrain: Terrain,
    pub(crate) liquid: Liquid,
    pub(crate) crates: Vec<Crate>,
    pub(crate) walkers: Vec<Walker>,
    pub(crate) catapult: Option<Catapult>,
    hatch: Option<Vector>,
    pub(crate) exit: Option<Vector>,
    pub(crate) supply: Supply,
    pub(crate) clearing: Option<Clearing>,
    seed: u64,
    pub(crate) tick: u32,
    spawned: u32,
    pub(crate) rescued: u32,
    pub(crate) lost: u32,
    // Derived in each tick.
    pub(crate) gauge: Gauge,
    pub(crate) occupancy: Occupancy,
    pool: rayon::ThreadPool,
}

impl Simulation {
    /// Starts a level. No rule uses chance so far, so the seed only becomes part of the state.
    ///
    /// The number of threads never changes a result.
    pub fn new(level: &Level, seed: u64, threads: usize) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0.0, -GRAVITY);
        world.integration_parameters.dt = DT;
        world.integration_parameters.length_unit = 16.0;
        // Many small steps replace many iterations.
        world.integration_parameters.num_solver_iterations = 2;
        let mut terrain = Terrain::new(level.width, level.height, groups(TERRAIN, CRATE | WALKER));
        for (x, y, material) in &level.ground {
            terrain.fill(x.clone(), y.clone(), *material);
        }
        terrain.finish(&mut world);
        let catapult = level.catapult.map(|pivot| Catapult::new(pivot, &mut world));
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
        let mut sim = Self {
            world,
            occupancy: Occupancy::new(&terrain),
            terrain,
            liquid: Liquid::new(level.liquid.clone()),
            crates: vec![],
            walkers: vec![],
            catapult,
            hatch: level.hatch,
            exit: level.exit,
            supply: level.supply.clone(),
            clearing: None,
            seed,
            tick: 0,
            spawned: 0,
            rescued: 0,
            lost: 0,
            gauge: Gauge::default(),
            pool: pool.expect("starting worker threads"),
        };
        for spec in &level.crates {
            sim.add_crate(spec.centre, spec.size, spec.density);
        }
        for feet in &level.walkers {
            sim.add_walker(*feet);
        }
        sim.update_occupancy();
        sim
    }

    // ── What the game may look at ───────────────────────────────────────

    pub fn terrain(&self) -> &Terrain {
        &self.terrain
    }

    pub fn liquid(&self) -> &Liquid {
        &self.liquid
    }

    /// Whether liquid reached a body with its feet here in the last tick, for the picture. No rule
    /// uses it.
    pub fn liquid_reaches(&self, feet: Vector) -> bool {
        self.gauge.reaches(feet)
    }

    pub fn walkers(&self) -> &[Walker] {
        &self.walkers
    }

    pub fn crates(&self) -> &[Crate] {
        &self.crates
    }

    pub fn crate_pose(&self, item: &Crate) -> Pose {
        *self.world.bodies[item.body].position()
    }

    /// Middle and rotation of a walker's outline.
    pub fn walker_pose(&self, walker: &Walker) -> Pose {
        match walker.state {
            State::Body { body, .. } => *self.world.bodies[body].position(),
            _ => Pose::from_translation(walker.feet + Vector::new(0.0, walker::HEIGHT / 2.0)),
        }
    }

    pub fn catapult(&self) -> Option<&Catapult> {
        self.catapult.as_ref()
    }

    /// Feet of a walker that has just been spawned.
    pub fn hatch(&self) -> Option<Vector> {
        self.hatch
    }

    /// Bottom centre of the exit.
    pub fn exit(&self) -> Option<Vector> {
        self.exit
    }

    /// How far the catapult's arm is raised, from 0 to 1.
    pub fn catapult_angle(&self) -> f32 {
        self.catapult
            .as_ref()
            .map_or(0.0, |c| c.raised(&self.world))
    }

    /// Whether a point is on the catapult's bucket or the walkers in it, wherever the arm is.
    pub fn is_on_bucket(&self, point: Vector) -> bool {
        let on = |c: &Catapult| c.is_on_bucket(&self.world, point);
        self.catapult.as_ref().is_some_and(on)
    }

    /// Whether a walker stands in the closed bucket, which keeps it.
    pub fn is_kept(&self, walker: &Walker) -> bool {
        let away = walker.feet - Vector::new(100.0, 0.0);
        let keeps = |c: &Catapult| c.keeps(walker.feet, away, self.can_fire());
        let on_feet = !matches!(walker.state, State::Body { .. } | State::Fall { .. });
        on_feet && self.catapult.as_ref().is_some_and(keeps)
    }

    /// What is left of the skills and tools of the level.
    pub fn supply(&self) -> &Supply {
        &self.supply
    }

    /// Whether the player has a shot of the catapult left, now or after it has been wound.
    pub(crate) fn can_fire(&self) -> bool {
        self.supply.has(Item::Fire)
    }

    /// What Clear all does, if it runs.
    pub fn clearing(&self) -> Option<Clearing> {
        self.clearing
    }

    /// Ticks simulated so far.
    pub fn tick(&self) -> u32 {
        self.tick
    }

    pub fn spawned(&self) -> u32 {
        self.spawned
    }

    pub fn rescued(&self) -> u32 {
        self.rescued
    }

    pub fn lost(&self) -> u32 {
        self.lost
    }

    // ── One tick ────────────────────────────────────────────────────────

    /// Applies the actions in order, then advances the world by exactly one tick.
    pub fn step(&mut self, actions: &[Action]) -> Report {
        self.step_in_parts(actions, |_| {})
    }

    /// Does the same as [`Self::step`], and says when a part of the tick has ended. A measuring
    /// program can then read its clock, which the simulation never does.
    pub fn step_in_parts(&mut self, actions: &[Action], mut ended: impl FnMut(Part)) -> Report {
        let mut report = Report::default();
        for (place, action) in actions.iter().enumerate() {
            if let Err(refusal) = self.act(*action) {
                report.refused.push((place, refusal));
            }
        }
        ended(Part::Rest);
        for _ in 0..SUBSTEPS {
            self.substep(&mut ended);
        }
        let Self { liquid, pool, .. } = self;
        pool.install(|| liquid.smooth());
        ended(Part::Liquid);
        self.drop_lost_crates();
        self.free_arm(&mut report);
        self.let_walkers_through();
        self.update_occupancy();
        ended(Part::Rest);
        if !self.walkers.is_empty() {
            self.gauge.read(&self.liquid, &self.terrain);
        }
        self.tick += 1;
        self.count_down();
        self.update_walkers(&mut report);
        if self.walkers.is_empty() && matches!(self.clearing, Some(Clearing::WindingDown(_))) {
            self.clearing = None;
        }
        ended(Part::Walkers);
        report
    }

    fn substep(&mut self, ended: &mut impl FnMut(Part)) {
        let mut handles = Vec::with_capacity(self.crates.len() + self.walkers.len() + 1);
        for item in &self.crates {
            handles.push((item.body, Outline::Box(Vector::splat(item.half))));
        }
        for walker in self.walkers.iter().filter(|walker| walker.meets_liquid()) {
            if let State::Body { body, .. } = walker.state {
                handles.push((body, walker::OUTLINE));
            }
        }
        let arm = self.catapult.as_ref().filter(|c| !c.passes_liquid());
        if let Some(catapult) = arm {
            let (_, half) = catapult::boxes()[0];
            handles.push((catapult.arm, Outline::Box(half)));
        }
        let bodies = &self.world.bodies;
        let mut immersed: Vec<Immersed> = handles
            .iter()
            .map(|(handle, outline)| Immersed::new(&bodies[*handle], *outline))
            .collect();
        let Self {
            liquid,
            terrain,
            pool,
            world,
            ..
        } = self;
        pool.install(|| liquid.substep(DT, world.gravity, terrain, &mut immersed));
        for ((handle, _), result) in handles.iter().zip(&immersed) {
            if result.impulse != Vector::ZERO || result.torque_impulse != 0.0 {
                let body = &mut world.bodies[*handle];
                body.apply_impulse(result.impulse, true);
                body.apply_torque_impulse(result.torque_impulse, true);
            }
        }
        ended(Part::Liquid);
        if let Some(catapult) = &mut self.catapult {
            catapult.drive(&mut self.world);
        }
        let before = self.body_velocities();
        self.world.step();
        self.note_impacts(&before);
        ended(Part::Bodies);
    }

    fn update_occupancy(&mut self) {
        self.occupancy.clear();
        for item in &self.crates {
            let pose = self.world.bodies[item.body].position();
            self.occupancy
                .add_box(pose, Vector::splat(item.half), Cover::Crate);
        }
        if let Some(catapult) = &mut self.catapult {
            catapult.update(&mut self.world, &mut self.occupancy);
        }
    }

    /// Whether something has left the level for good. What flies over the top comes back.
    pub(crate) fn is_out(&self, p: Vector) -> bool {
        p.x < 0.0 || p.x >= self.terrain.width() as f32 || p.y < 0.0
    }

    fn drop_lost_crates(&mut self) {
        let mut crates = std::mem::take(&mut self.crates);
        crates.retain(|item| {
            let out = self.is_out(self.world.bodies[item.body].translation());
            if out {
                self.world.remove_body(item.body);
            }
            !out
        });
        self.crates = crates;
    }

    /// Frees the arm when something stops it on its way back, so that it always comes to rest.
    /// Liquid gives way to a stronger pull, and crates break. Walkers below it pass anyway. When all
    /// that is done and it still does not move, liquid is shut in below it, and it passes that too.
    fn free_arm(&mut self, report: &mut Report) {
        let Some(catapult) = &mut self.catapult else {
            return;
        };
        if !catapult.is_stopped(&self.world) {
            return;
        }
        let bodies = &self.world.bodies;
        let touched: Vec<RigidBodyHandle> = bodies[catapult.arm]
            .colliders()
            .iter()
            .flat_map(|part| contacts(&self.world, *part))
            .filter(|(pair, _)| pair.has_any_active_contact())
            .filter_map(|(_, other)| other.parent())
            .collect();
        let arm = *bodies[catapult.arm].position();
        let below = |item: &Crate| {
            let middle = bodies[item.body].translation();
            touched.contains(&item.body) && arm.inverse_transform_point(middle).y < 0.0
        };
        let mut broken: Vec<RigidBodyHandle> = vec![];
        broken.extend(self.crates.iter().filter(|c| below(c)).map(|c| c.body));
        if broken.is_empty() {
            if catapult.pull_harder(&mut self.world) {
                return;
            }
            let touches = |item: &&Crate| touched.contains(&item.body);
            broken.extend(self.crates.iter().filter(touches).map(|c| c.body));
            if broken.is_empty() {
                catapult.pass_liquid();
            }
        }
        self.crates.retain(|item| {
            let breaks = broken.contains(&item.body);
            if breaks {
                report.broken.push(BrokenCrate {
                    pose: *self.world.bodies[item.body].position(),
                    density: item.density,
                });
                self.world.remove_body(item.body);
            }
            !breaks
        });
    }

    // ── Actions ─────────────────────────────────────────────────────────

    /// Does what the player wants, and uses it up when that worked.
    fn act(&mut self, action: Action) -> Result<(), Refusal> {
        let item = Item::of(action);
        if let Some(item) = item {
            self.supply.check(item)?;
        }
        self.apply(action)?;
        if let Some(item) = item {
            self.supply.use_up(item);
        }
        Ok(())
    }

    fn apply(&mut self, action: Action) -> Result<(), Refusal> {
        match action {
            Action::Spawn => self.spawn(),
            Action::Crate { kind, x, y } => self.place_crate(kind, x, y),
            Action::Pour { x, y } => self.pour(x, y),
            Action::Carve { x, y, radius } => {
                let centre = Vector::new(x as f32, y as f32);
                // The limits also keep the sum of position and radius in range.
                let radius = radius.clamp(1, MAX_RADIUS) as f32;
                let near = self.terrain.contains(centre);
                if !near || self.terrain.carve(centre, radius, &mut self.world) == 0 {
                    return Err(Refusal::NothingToRemove);
                }
                Ok(())
            }
            Action::Fire => self.fire(),
            Action::Bucket => self.turn_side(),
            Action::Assign { walker, skill } => self.assign(walker, skill),
            Action::Release { walker } => self.release(walker),
            Action::Clear => self.clear(),
        }
    }

    fn clear(&mut self) -> Result<(), Refusal> {
        self.clearing = match self.clearing {
            None if self.walkers.is_empty() => return Err(Refusal::NobodyThere),
            None => Some(Clearing::Countdown(CLEAR_COUNTDOWN)),
            Some(Clearing::Countdown(_)) => None,
            Some(Clearing::WindingDown(_)) => return Err(Refusal::Clearing),
        };
        Ok(())
    }

    /// One tick of Clear all, before the walkers move. The tick in which the countdown ends is the
    /// first in which they wind down.
    fn count_down(&mut self) {
        self.clearing = self.clearing.map(|clearing| match clearing {
            Clearing::Countdown(1) => Clearing::WindingDown(CLEAR_PATIENCE),
            Clearing::Countdown(left) => Clearing::Countdown(left - 1),
            Clearing::WindingDown(left) => Clearing::WindingDown(left.saturating_sub(1)),
        });
    }

    fn spawn(&mut self) -> Result<(), Refusal> {
        let feet = self.hatch.ok_or(Refusal::NotReady)?;
        if self.clearing.is_some() {
            return Err(Refusal::Clearing);
        }
        if self.walkers.len() >= MAX_WALKERS {
            return Err(Refusal::WalkerLimit);
        }
        if !self.fits(feet) {
            return Err(Refusal::NotFree);
        }
        self.add_walker(feet);
        Ok(())
    }

    pub(crate) fn add_walker(&mut self, feet: Vector) {
        self.walkers
            .push(Walker::new(self.spawned, feet, self.tick));
        self.spawned += 1;
    }

    pub(crate) fn add_crate(&mut self, centre: Vector, size: f32, density: f32) {
        let half = size / 2.0;
        let (body, _) = self.world.insert(
            RigidBodyBuilder::dynamic().translation(centre),
            ColliderBuilder::cuboid(half, half)
                .density(density)
                .friction(0.6)
                .collision_groups(groups(CRATE, Group::ALL)),
        );
        self.crates.push(Crate {
            body,
            half,
            density,
        });
    }

    fn place_crate(&mut self, kind: CrateKind, x: i32, y: i32) -> Result<(), Refusal> {
        if self.crates.len() >= MAX_CRATES {
            return Err(Refusal::CrateLimit);
        }
        let half = CRATE_SIZE / 2;
        let inside = (half..=self.terrain.width() - half).contains(&x)
            && (half..=self.terrain.height() - half).contains(&y);
        if !inside || !self.square_is_free(x, y, half) {
            return Err(Refusal::NotFree);
        }
        let centre = Vector::new(x as f32, y as f32);
        self.add_crate(centre, CRATE_SIZE as f32, kind.density());
        Ok(())
    }

    /// Whether a square is free of ground, liquid, walkers, crates and the catapult.
    fn square_is_free(&self, x: i32, y: i32, half: i32) -> bool {
        let ground = (y - half..y + half)
            .any(|cy| (x - half..x + half).any(|cx| self.terrain.solid(cx, cy)));
        if ground {
            return false;
        }
        let centre = Vector::new(x as f32, y as f32);
        let extent = Vector::splat(half as f32);
        // A particle has a radius of 1 cell.
        let wet = |p: &Vector| {
            let d = (*p - centre).abs();
            d.x < extent.x + 1.0 && d.y < extent.y + 1.0
        };
        if self.liquid.positions().iter().any(wet) {
            return false;
        }
        let pose = Pose::from_translation(centre);
        // Touching sides are free, so the test uses a slightly smaller square.
        let square = Cuboid::new(extent - Vector::splat(0.05));
        let hits = |other: &Pose, shape: &dyn Shape| {
            intersection_test(&pose, &square, other, shape).is_ok_and(|hit| hit.intersecting)
        };
        let capsule = Capsule::new_y(walker::CAPSULE_HALF, walker::CAPSULE_RADIUS);
        if self
            .walkers
            .iter()
            .any(|walker| hits(&self.walker_pose(walker), &capsule))
        {
            return false;
        }
        let arm = self.catapult.iter().map(|catapult| catapult.arm);
        for handle in self.crates.iter().map(|item| item.body).chain(arm) {
            for part in self.world.bodies[handle].colliders() {
                let collider = &self.world.colliders[*part];
                // A new body's colliders have no world position before the next step.
                let local = collider.position_wrt_parent().copied().unwrap_or_default();
                let place = self.world.bodies[handle].position() * local;
                if hits(&place, collider.shape()) {
                    return false;
                }
            }
        }
        let (low, high) = (centre - extent, centre + extent);
        let in_the_way = |c: &Catapult| c.needs(low, high) || c.sweeps(low.x, high.x);
        !self.catapult.as_ref().is_some_and(in_the_way)
    }

    fn pour(&mut self, x: i32, y: i32) -> Result<(), Refusal> {
        let room = MAX_PARTICLES.saturating_sub(self.liquid.positions().len());
        if room == 0 {
            return Err(Refusal::LiquidLimit);
        }
        let centre = Vector::new(x as f32, y as f32);
        let mut solids: Vec<Immersed> = vec![];
        let bodies = &self.world.bodies;
        for item in &self.crates {
            let outline = Outline::Box(Vector::splat(item.half));
            solids.push(Immersed::new(&bodies[item.body], outline));
        }
        for walker in &self.walkers {
            if let State::Body { body, .. } = walker.state {
                solids.push(Immersed::new(&bodies[body], walker::OUTLINE));
            }
        }
        if let Some(catapult) = &self.catapult {
            let (_, half) = catapult::boxes()[0];
            solids.push(Immersed::new(&bodies[catapult.arm], Outline::Box(half)));
        }
        let mut drops = crate::level::lattice(centre - Vector::new(4.0, 3.0), 4, 3);
        drops.retain(|p| {
            let near = |q: &Vector| (*q - *p).length_squared() < 1.8 * 1.8;
            self.terrain.contains(*p)
                && !self.terrain.solid_at(*p)
                && !self.liquid.positions().iter().any(near)
                && solids.iter().all(|solid| solid.distance(*p).0 > 1.0)
        });
        if drops.is_empty() {
            return Err(Refusal::NotFree);
        }
        drops.truncate(room);
        self.liquid.add(&drops);
        Ok(())
    }

    fn fire(&mut self) -> Result<(), Refusal> {
        let catapult = self.catapult.as_mut().ok_or(Refusal::NotReady)?;
        if !catapult.is_ready() {
            return Err(Refusal::NotReady);
        }
        // Closing takes no time and nothing can stop it, so no shot ever waits for it.
        let closes = catapult.is_open() && catapult.turn_side(&mut self.world);
        self.throw_from_arm(closes);
        if let Some(catapult) = &mut self.catapult {
            catapult.fire(&mut self.world);
        }
        Ok(())
    }

    fn turn_side(&mut self) -> Result<(), Refusal> {
        let catapult = self.catapult.as_mut().ok_or(Refusal::NotReady)?;
        let turned = catapult.turn_side(&mut self.world);
        turned.then_some(()).ok_or(Refusal::NotReady)
    }

    // ── State hash ──────────────────────────────────────────────────────

    /// Hash of the complete state. Equal states give equal hashes in every process.
    pub fn hash(&self) -> u64 {
        let mut h = Hasher::new();
        h.word(self.seed);
        for count in [self.tick, self.spawned, self.rescued, self.lost] {
            h.word(u64::from(count));
        }
        for cells in self.terrain.cells().chunks(8) {
            let pack = |word: u64, cell: &Material| word << 8 | *cell as u64;
            h.word(cells.iter().fold(0, pack));
        }
        h.word(self.liquid.positions().len() as u64);
        h.word(self.liquid.drained() as u64);
        for (p, v) in self.liquid.positions().iter().zip(self.liquid.velocities()) {
            h.vector(*p);
            h.vector(*v);
        }
        for pressure in self.liquid.pressures() {
            h.float(*pressure);
        }
        h.word(self.crates.len() as u64);
        for item in &self.crates {
            h.float(item.half);
            h.float(item.density);
            self.hash_body(&mut h, item.body);
        }
        h.word(self.walkers.len() as u64);
        for walker in &self.walkers {
            walker.hash(&mut h);
            if let State::Body { body, .. } = walker.state {
                self.hash_body(&mut h, body);
                // It says whether the walker slides out from below a crate.
                let own = self.world.bodies[body].colliders()[0];
                h.float(self.world.colliders[own].friction());
            }
        }
        if let Some(catapult) = &self.catapult {
            catapult.state_code().into_iter().for_each(|w| h.word(w));
            self.hash_body(&mut h, catapult.arm);
        }
        self.supply.hash(&mut h);
        // Nothing is added while it does not run, so older sessions keep their hashes.
        if let Some(clearing) = self.clearing {
            h.word(match clearing {
                Clearing::Countdown(left) => 1 << 32 | u64::from(left),
                Clearing::WindingDown(left) => 2 << 32 | u64::from(left),
            });
        }
        h.finish()
    }

    fn hash_body(&self, h: &mut Hasher, handle: RigidBodyHandle) {
        let body = &self.world.bodies[handle];
        let pose = body.position();
        h.vector(pose.translation);
        h.vector(Vector::new(pose.rotation.re, pose.rotation.im));
        h.vector(body.linvel());
        h.float(body.angvel());
        h.word(u64::from(body.is_sleeping()));
    }
}
