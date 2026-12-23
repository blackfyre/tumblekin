//! Walkers: how they move on the grid, their skills, how they become physics bodies and back,
//! and how they are lost or rescued.

use crate::hash::Hasher;
use crate::liquid::{Gauge, Outline};
use crate::occupancy::Cover;
use crate::simulation::{
    ARM, CRATE, GRAVITY, Loss, Refusal, Report, Simulation, TERRAIN, TICKS_PER_SECOND, WALKER,
    groups,
};
use crate::terrain::Material;
use rapier2d::prelude::*;
use std::ops::Range;

pub const HEIGHT: f32 = 10.0;
pub const CAPSULE_RADIUS: f32 = 3.0;
/// Half the distance between the centres of the capsule's round ends.
pub const CAPSULE_HALF: f32 = 2.0;
pub(crate) const OUTLINE: Outline = Outline::Capsule(CAPSULE_HALF, CAPSULE_RADIUS);

const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;
/// Half the width of the ground that carries a walker. Narrower than its body, so that it can
/// stand on a slope. Its sides then reach into the slope.
const HALF_FOOT: f32 = 1.0;
/// Cells walked in one tick: 30 cells per second.
const STRIDE: f32 = 0.5;
/// Highest step that a walker climbs, and lowest edge that it walks down without falling.
const MAX_STEP: i32 = 4;
/// Distance at which a blocking walker turns others round: their outlines touch.
const BLOCK_DISTANCE: f32 = 2.0 * CAPSULE_RADIUS;

/// Hardest impact that a walker survives, in cells per second: that of a fall of about 136 cells.
/// A normal shot of the catapult lands with up to 205. It does not matter how the walker got so
/// fast. What counts is the speed towards the surface that it hits, not the speed along it.
const DEADLY_SPEED: f32 = 207.0;
/// Ticks with the head under liquid that a walker does not survive.
const DROWNING_TICKS: u32 = 300;

/// With the head under liquid a walker paddles: it speeds up by so much in each tick, until it
/// rises at the second speed. In cells per second.
const PADDLE_STROKE: f32 = 10.0;
const PADDLE_SPEED: f32 = 20.0;

/// Liquid of this depth carries away a walker on the ground. Its head is still clear.
const DEPTH_TO_LIFT: f32 = 8.0;
/// Liquid of this depth, half of a walker's height, makes a body float, and it floats until the
/// depth is clearly lower. The gap stops the picture from changing back and forth.
const DEPTH_TO_FLOAT: f32 = HEIGHT / 2.0;
const DEPTH_TO_SETTLE: f32 = 3.0;
/// In liquid below this depth, a body that lies still on the ground gets up. That is less than
/// `DEPTH_TO_LIFT`, so the liquid does not carry it away again at once.
const DEPTH_TO_STAND: f32 = 6.0;

/// How far up the search for liquid over a head goes, in cells of open space.
const AIR: f32 = 12.0;

/// Half the width of the strip in which a walker on the grid meets liquid, and the same for a
/// body, which can lie and pushes liquid aside.
const REACH_ON_GRID: f32 = 6.5;
const REACH_OF_BODY: f32 = 9.0;

/// Below this speed, for this many ticks on supporting ground, a walker gets up.
const CALM_SPEED: f32 = 8.0;
const CALM_TICKS: u32 = 30;
/// Speed with which a walker that has no room to get up pushes itself along.
const CRAWL_SPEED: f32 = 40.0;
/// Length of `walker.recover` in the asset library.
const RECOVER_TICKS: u32 = 42;

/// Ticks for each row of cells that a digging walker removes.
const DIG_TICKS: u32 = 6;
/// Half the width of a shaft.
const HALF_SHAFT: i32 = 4;

const BRIDGE_STEPS: u32 = 12;
/// Ticks for each step: length of `walker.bridge` in the asset library.
const BRIDGE_TICKS: u32 = 48;
/// In this tick of the cycle the step is laid. The walker spends the rest walking onto it.
const BRIDGE_LAY: u32 = 40;
/// A builder that has waited for this many ticks gives up. Somebody can be shut in before it.
const BRIDGE_PATIENCE: u32 = 300;
const BRIDGE_RISE: i32 = 2;
/// Length of a step. Each covers the end of the one below by 2 cells.
const BRIDGE_LENGTH: i32 = 6;

/// How far from the exit's middle a walker's middle may be to touch it.
const EXIT_REACH: Vector = Vector::new(7.0, 4.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }

    fn turned(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skill {
    Dig,
    Bridge,
    Block,
}

/// Why a walker was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Impact,
    Drowned,
    LeftLevel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Walk,
    /// On the ground, with an obstacle on both sides.
    Stand,
    /// Falling upright, at this speed.
    Fall {
        speed: f32,
    },
    /// Getting up, for this many more ticks.
    Recover {
        left: u32,
    },
    Dig {
        /// Ticks since the last row was removed.
        worked: u32,
    },
    Bridge {
        /// Steps laid so far.
        steps: u32,
        /// Ticks in the cycle of the current step.
        worked: u32,
        /// Ticks without a break that the current step has waited for somebody.
        waited: u32,
    },
    Block,
    /// A physics body: thrown, hit or carried by liquid.
    Body {
        body: RigidBodyHandle,
        /// Consecutive ticks that it has been calm on supporting ground.
        calm: u32,
        /// Whether liquid carries it.
        afloat: bool,
        /// Column of its middle when it last pushed itself along.
        pushed: Option<f32>,
        /// Whether the catapult's arm lets it through.
        passes: bool,
    },
}

impl State {
    /// Whether the walker is on the ground and can receive a skill.
    fn takes_skill(self) -> bool {
        !matches!(
            self,
            Self::Fall { .. } | Self::Recover { .. } | Self::Body { .. }
        )
    }

    /// Whether both are the same kind of state, whatever their counters say.
    fn same_kind(self, other: Self) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

#[derive(Clone, Debug)]
pub struct Walker {
    /// Never used twice in a level.
    pub id: u32,
    /// The point on the ground, or in the air, below the walker's middle.
    pub feet: Vector,
    pub facing: Facing,
    pub state: State,
    /// Tick at which this kind of state began.
    pub since: u32,
    /// Consecutive ticks with the head under liquid.
    pub under: u32,
    /// Whether liquid was directly over the head at the end of the last tick. Then a body paddles.
    covered: bool,
    /// Fastest hit against something solid in this tick.
    impact: f32,
}

impl Walker {
    pub(crate) fn new(id: u32, feet: Vector, tick: u32) -> Self {
        Self {
            id,
            feet,
            facing: Facing::Right,
            state: State::Fall { speed: 0.0 },
            since: tick,
            under: 0,
            covered: false,
            impact: 0.0,
        }
    }

    fn set(&mut self, state: State, tick: u32) {
        if !state.same_kind(self.state) {
            self.since = tick;
        }
        self.state = state;
    }

    pub(crate) fn hash(&self, h: &mut Hasher) {
        h.word(u64::from(self.id));
        h.vector(self.feet);
        h.word(u64::from(self.covered) << 1 | u64::from(self.facing == Facing::Right));
        h.word(u64::from(self.since) << 32 | u64::from(self.under));
        let pack = |kind: u64, a: u32, b: u32| kind << 56 | u64::from(a) << 28 | u64::from(b);
        let state = match self.state {
            State::Walk => pack(1, 0, 0),
            State::Stand => pack(2, 0, 0),
            State::Fall { speed } => pack(3, 0, 0) ^ u64::from(speed.to_bits()),
            State::Recover { left } => pack(4, left, 0),
            State::Dig { worked } => pack(5, worked, 0),
            State::Bridge {
                steps,
                worked,
                waited,
            } => pack(6, steps << 16 | waited, worked),
            State::Block => pack(7, 0, 0),
            State::Body {
                calm,
                afloat,
                pushed,
                passes,
                ..
            } => {
                h.word(pushed.map_or(0, |x| 1 << 32 | u64::from(x.to_bits())));
                pack(8, calm, u32::from(passes) << 1 | u32::from(afloat))
            }
        };
        h.word(state);
    }
}

/// What a walker that is a body collides with.
fn body_groups(passes_arm: bool) -> InteractionGroups {
    let solid = TERRAIN | CRATE;
    groups(WALKER, if passes_arm { solid } else { solid | ARM })
}

/// Columns of cells below a walker's feet.
fn foot(x: f32) -> Range<i32> {
    (x - HALF_FOOT).floor() as i32..(x + HALF_FOOT).ceil() as i32
}

impl Simulation {
    // ── The grid as a walker sees it ────────────────────────────────────

    /// Whether ground or a crate fills the cell.
    fn massive(&self, x: i32, y: i32) -> bool {
        self.terrain.solid(x, y) || self.occupancy.at(x, y) == Cover::Crate
    }

    /// Whether the cell can carry a walker: ground, a crate or the resting catapult. Walkers pass
    /// before the catapult, so its arm carries them but is never an obstacle.
    fn filled(&self, x: i32, y: i32) -> bool {
        self.terrain.solid(x, y) || self.occupancy.at(x, y) != Cover::None
    }

    /// Whether something carries a walker whose feet are here.
    fn carried(&self, feet: Vector) -> bool {
        foot(feet.x).any(|x| self.filled(x, feet.y.floor() as i32 - 1))
    }

    /// Whether a walker has room to stand here.
    pub(crate) fn fits(&self, feet: Vector) -> bool {
        let low = feet.y.floor() as i32;
        foot(feet.x).all(|x| (low..low + HEIGHT as i32).all(|y| !self.massive(x, y)))
    }

    /// The lowest place, at most one climbable step up, where a walker has room.
    fn climb(&self, feet: Vector) -> Option<Vector> {
        (0..=MAX_STEP)
            .map(|step| feet + Vector::new(0.0, step as f32))
            .find(|place| self.fits(*place))
    }

    /// Whether the place belongs to the catapult's arm, which is not there at the moment.
    fn arm_is_missing(&self, low: Vector, high: Vector) -> bool {
        let missing = |c: &crate::Catapult| c.is_away() && c.needs(low, high);
        self.catapult.as_ref().is_some_and(missing)
    }

    /// Where a walker's feet are after a move along the ground, or `None` at an obstacle. The
    /// place can be in the air, behind an edge.
    fn advance(&self, feet: Vector, facing: Facing, distance: f32) -> Option<Vector> {
        let ahead = feet + Vector::new(facing.sign() * distance, 0.0);
        let place = self.climb(ahead)?;
        let body = |feet: Vector| {
            let side = Vector::new(HALF_FOOT, 0.0);
            // The cells round the feet stand for the arm that would carry the walker.
            let up = Vector::new(0.0, 1.0);
            (feet - side - up, feet + side + up)
        };
        let missing = |feet: Vector| self.arm_is_missing(body(feet).0, body(feet).1);
        if missing(place) && !missing(feet) {
            return None;
        }
        if place.y > feet.y {
            return Some(place);
        }
        (0..=MAX_STEP)
            .map(|step| place - Vector::new(0.0, step as f32))
            .find(|lower| self.carried(*lower))
            .or(Some(place))
    }

    /// Whether a blocking walker stands directly before this place.
    fn faces_blocker(&self, feet: Vector, facing: Facing) -> bool {
        self.walkers.iter().any(|other| {
            let d = other.feet - feet;
            let before = d.x * facing.sign();
            other.state == State::Block
                && before > 0.0
                && before <= BLOCK_DISTANCE
                && d.y.abs() < HEIGHT
        })
    }

    /// Whether a walker would step into the place of a step that waits until nobody is in it.
    /// Walkers that are in it already walk out.
    fn enters_step(&self, feet: Vector, facing: Facing) -> bool {
        let ahead = feet + Vector::new(facing.sign() * STRIDE, 0.0);
        let waits = |w: &&Walker| {
            // A builder stays in this tick of its cycle only while it waits.
            matches!(w.state, State::Bridge { worked, .. } if worked == BRIDGE_LAY - 1)
        };
        self.walkers.iter().filter(waits).any(|builder| {
            let (low, high) = corners(&next_step(builder.feet, builder.facing));
            self.is_trapped_by(ahead, low, high) && !self.is_trapped_by(feet, low, high)
        })
    }

    /// Whether a walker has to turn round: an obstacle before its body, a blocking walker, or
    /// the next step of a bridge.
    fn is_blocked(&self, feet: Vector, facing: Facing) -> bool {
        if self.faces_blocker(feet, facing) || self.enters_step(feet, facing) {
            return true;
        }
        // The feet are narrower than the body, so the walker looks two more cells ahead.
        let mut place = feet;
        for distance in [STRIDE, 1.0, 1.0] {
            match self.advance(place, facing, distance) {
                None => return true,
                Some(next) if !self.carried(next) => return false,
                Some(next) => place = next,
            }
        }
        false
    }

    // ── Assigning skills ────────────────────────────────────────────────

    fn find_walker(&self, id: u32) -> Result<usize, Refusal> {
        let found = self.walkers.iter().position(|walker| walker.id == id);
        found.ok_or(Refusal::NoSuchWalker)
    }

    pub(crate) fn assign(&mut self, id: u32, skill: Skill) -> Result<(), Refusal> {
        let i = self.find_walker(id)?;
        let Walker { feet, state, .. } = self.walkers[i];
        if !state.takes_skill() {
            return Err(Refusal::NotOnGround);
        }
        let start = match skill {
            Skill::Dig => State::Dig { worked: 0 },
            Skill::Bridge => State::Bridge {
                steps: 0,
                worked: 0,
                waited: 0,
            },
            Skill::Block => State::Block,
        };
        if start.same_kind(state) || skill == Skill::Dig && !self.can_dig(feet) {
            return Err(Refusal::NotPossible);
        }
        self.walkers[i].set(start, self.tick);
        Ok(())
    }

    pub(crate) fn release(&mut self, id: u32) -> Result<(), Refusal> {
        let i = self.find_walker(id)?;
        if self.walkers[i].state != State::Block {
            return Err(Refusal::NotPossible);
        }
        self.walkers[i].set(State::Walk, self.tick);
        Ok(())
    }

    // ── Physics bodies ──────────────────────────────────────────────────

    /// Turns a walker into a physics body in the same place.
    pub(crate) fn throw(&mut self, i: usize, velocity: Vector) {
        let middle = self.walkers[i].feet + Vector::new(0.0, HEIGHT / 2.0);
        let lets_through = |c: &crate::Catapult| c.lets_through(&self.world, middle, false);
        let passes = self.catapult.as_ref().is_some_and(lets_through);
        let (body, _) = self.world.insert(
            RigidBodyBuilder::dynamic()
                .translation(middle)
                .linvel(velocity)
                .ccd_enabled(true),
            ColliderBuilder::capsule_y(CAPSULE_HALF, CAPSULE_RADIUS)
                .density(0.9)
                .friction(0.8)
                .collision_groups(body_groups(passes)),
        );
        let state = State::Body {
            body,
            calm: 0,
            afloat: false,
            pushed: None,
            passes,
        };
        self.walkers[i].set(state, self.tick);
        debug_assert!((self.body_feet(body) - self.walkers[i].feet).length() <= 1.0);
    }

    /// Lets walkers that are below the catapult's arm through, until they are clear of it.
    pub(crate) fn let_walkers_through(&mut self) {
        let Some(catapult) = &self.catapult else {
            return;
        };
        for walker in &mut self.walkers {
            let State::Body { body, passes, .. } = &mut walker.state else {
                continue;
            };
            let middle = self.world.bodies[*body].translation();
            *passes = catapult.lets_through(&self.world, middle, *passes);
            let groups = body_groups(*passes);
            let own = self.world.bodies[*body].colliders()[0];
            if self.world.colliders[own].collision_groups() != groups {
                self.world.colliders[own].set_collision_groups(groups);
            }
        }
    }

    /// Turns every walker that stands on the catapult's arm into a physics body.
    pub(crate) fn throw_from_arm(&mut self) {
        for i in 0..self.walkers.len() {
            let Walker { feet, state, .. } = self.walkers[i];
            let below = feet.y.floor() as i32 - 1;
            let on_arm = foot(feet.x).any(|x| self.occupancy.at(x, below) == Cover::Arm);
            let falling = matches!(state, State::Body { .. } | State::Fall { .. });
            if on_arm && !falling {
                self.throw(i, Vector::ZERO);
            }
        }
    }

    /// The point below the middle of a walker that is a body, at the height of its lowest point.
    fn body_feet(&self, body: RigidBodyHandle) -> Vector {
        let pose = self.world.bodies[body].position();
        let axis = pose.transform_vector(Vector::Y);
        let low = CAPSULE_HALF * axis.y.abs() + CAPSULE_RADIUS;
        pose.translation - Vector::new(0.0, low)
    }

    /// The velocity of each walker that is a body, before a substep.
    pub(crate) fn body_velocities(&self) -> Vec<(usize, Vector)> {
        let walkers = self.walkers.iter().enumerate();
        walkers
            .filter_map(|(i, walker)| match walker.state {
                State::Body { body, .. } => Some((i, self.world.bodies[body].linvel())),
                _ => None,
            })
            .collect()
    }

    /// Notes how fast walkers hit something in the last substep, given the velocities before it.
    pub(crate) fn note_impacts(&mut self, before: &[(usize, Vector)]) {
        for &(i, velocity) in before {
            if velocity.length() <= DEADLY_SPEED {
                continue; // too slow to matter, and by far the most common case
            }
            let State::Body { body, .. } = self.walkers[i].state else {
                continue;
            };
            let Some(&own) = self.world.bodies[body].colliders().first() else {
                continue;
            };
            let mut hit = 0f32;
            for pair in self.world.contact_pairs_with(own) {
                // Contact normals point from the first collider to the second.
                let (other, towards) = if pair.collider1 == own {
                    (pair.collider2, 1.0)
                } else {
                    (pair.collider1, -1.0)
                };
                let group = self.world.colliders[other].collision_groups().memberships;
                if group == ARM {
                    continue; // a throw is not a landing
                }
                for manifold in pair.solver_manifolds() {
                    if !manifold.data.solver_contacts.is_empty() {
                        hit = hit.max(velocity.dot(manifold.data.normal) * towards);
                    }
                }
            }
            self.walkers[i].impact = self.walkers[i].impact.max(hit);
        }
    }

    // ── One tick ────────────────────────────────────────────────────────

    /// Moves every walker by one tick. The bodies have moved already.
    pub(crate) fn update_walkers(&mut self, report: &mut Report) {
        let mut i = 0;
        while i < self.walkers.len() {
            let end = self.update_walker(i);
            if end.is_none() {
                i += 1;
                continue;
            }
            let walker = self.walkers.remove(i);
            if let State::Body { body, .. } = walker.state {
                self.world.remove_body(body);
            }
            if let Some(End::Lost(cause)) = end {
                self.lost += 1;
                report.lost.push(Loss {
                    walker: walker.id,
                    cause,
                    feet: walker.feet,
                    facing: walker.facing,
                });
            } else {
                self.rescued += 1;
                report.rescued.push(walker.id);
            }
        }
    }

    fn update_walker(&mut self, i: usize) -> Option<End> {
        if let State::Body {
            body,
            calm,
            afloat,
            pushed,
            passes,
        } = self.walkers[i].state
        {
            self.update_body(i, body, (calm, afloat, pushed, passes));
        } else {
            self.update_on_grid(i);
        }
        let impact = std::mem::take(&mut self.walkers[i].impact);
        let Walker { feet, state, .. } = self.walkers[i];
        if impact > DEADLY_SPEED {
            return Some(End::Lost(Cause::Impact));
        }
        if self.is_out(feet) {
            return Some(End::Lost(Cause::LeftLevel));
        }
        let (head, reach) = self.head(i);
        let covered = self.gauge.covers(head, reach);
        let under = covered || self.is_under_liquid(head, reach);
        let walker = &mut self.walkers[i];
        walker.covered = covered;
        walker.under = if under { walker.under + 1 } else { 0 };
        if walker.under >= DROWNING_TICKS {
            return Some(End::Lost(Cause::Drowned));
        }
        let touches = |exit: Vector| {
            let d = (exit - feet).abs();
            d.x <= EXIT_REACH.x && d.y <= EXIT_REACH.y
        };
        let walks = matches!(state, State::Walk | State::Stand);
        (walks && self.exit.is_some_and(touches)).then_some(End::Rescued)
    }

    /// Where to look for liquid over a walker's head, and how far to each side.
    fn head(&self, i: usize) -> (Vector, f32) {
        let Walker { feet, state, .. } = self.walkers[i];
        let (head, reach) = match state {
            State::Body { body, .. } => {
                let end = Vector::new(0.0, CAPSULE_HALF);
                let head = self.world.bodies[body].position().transform_point(end);
                (head + Vector::new(0.0, CAPSULE_RADIUS), REACH_OF_BODY)
            }
            _ => (feet + Vector::new(0.0, HEIGHT), REACH_ON_GRID),
        };
        (self.below_ceiling(head), reach)
    }

    /// Whether a head has no air although no liquid is directly over it: liquid fills at least half
    /// of the open space from the head up to some height. So a gap counts as air only when it is
    /// larger than the liquid over it. A layer that crates mostly fill has no air either. The
    /// search ends at a ceiling and after `AIR` of open space.
    fn is_under_liquid(&self, head: Vector, reach: f32) -> bool {
        let (mut at, mut air) = (head, 0.0);
        let (mut particles, mut open) = (0, 0);
        while air < AIR && at.y < self.terrain.height() as f32 {
            // Only what no wall separates from the head counts.
            let (x, row) = (at.x.floor() as i32, at.y.floor() as i32 + 1);
            let free = |x: &i32| !self.terrain.solid(*x, row);
            let left = (0..=reach as i32).map(|d| x - d).take_while(free).last();
            let right = (0..=reach as i32).map(|d| x + d).take_while(free).last();
            let columns = left.unwrap_or(x)..right.unwrap_or(x) + 1;
            let crates = |x: &i32| self.occupancy.at(*x, row) == Cover::Crate;
            let blocked = columns.clone().filter(crates).count();
            particles += self.gauge.particles(at.y, &columns);
            open += columns.len() - blocked;
            // A layer is 2 cells high and a particle fills 4 cells.
            if particles >= Gauge::FULL && 4 * particles >= open {
                return true;
            }
            if 2 * blocked <= columns.len() {
                air += Gauge::LAYER;
            }
            let next = self.below_ceiling(at + Vector::new(0.0, Gauge::LAYER));
            if next.y <= at.y {
                return false;
            }
            at = next;
        }
        false
    }

    /// Where to look for liquid over a head: 2 cells of open space, below any ceiling.
    fn below_ceiling(&self, head: Vector) -> Vector {
        let x = head.x.floor() as i32;
        let mut above = head.y.floor() as i32..=(head.y + 2.0).floor() as i32;
        match above.find(|y| self.terrain.solid(x, *y)) {
            Some(ceiling) => Vector::new(head.x, head.y.min(ceiling as f32 - 2.0)),
            None => head,
        }
    }

    /// `old` is what [`State::Body`] says beside the body.
    fn update_body(
        &mut self,
        i: usize,
        body: RigidBodyHandle,
        old: (u32, bool, Option<f32>, bool),
    ) {
        let (calm, afloat, mut pushed, passes) = old;
        let feet = self.body_feet(body);
        self.walkers[i].feet = feet;
        let depth = self.gauge.depth(feet, REACH_OF_BODY);
        let limit = if afloat {
            DEPTH_TO_SETTLE
        } else {
            DEPTH_TO_FLOAT
        };
        let afloat = depth >= limit;
        let velocity = self.world.bodies[body].linvel();
        if self.walkers[i].covered && velocity.y < PADDLE_SPEED {
            let rise = (velocity.y + PADDLE_STROKE).min(PADDLE_SPEED);
            self.world.bodies[body].set_linvel(Vector::new(velocity.x, rise), true);
        }
        let still = velocity.length() < CALM_SPEED && depth < DEPTH_TO_STAND;
        let footing = self.footing(feet).filter(|_| still);
        let rests = footing.is_some() || still && self.touches_support(body);
        let mut calm = if rests { calm + 1 } else { 0 };
        let mut upright = None;
        if calm >= CALM_TICKS {
            upright = match footing {
                Some(place) => Some((
                    place,
                    State::Recover {
                        left: RECOVER_TICKS,
                    },
                )),
                // It lies across a gap, so it slips in with its feet first.
                None => self
                    .near(feet)
                    .find(|place| self.fits(*place))
                    .map(|place| (place, State::Fall { speed: 0.0 })),
            };
            if upright.is_none() {
                pushed = Some(self.crawl(i, body, pushed));
                calm = 0;
            }
        }
        let state = match upright {
            Some((place, state)) => {
                self.world.remove_body(body);
                self.walkers[i].feet = place;
                state
            }
            None => State::Body {
                body,
                calm,
                afloat,
                pushed,
                passes,
            },
        };
        self.walkers[i].set(state, self.tick);
    }

    /// Whether a body touches ground, a crate or the catapult.
    fn touches_support(&self, body: RigidBodyHandle) -> bool {
        let own = self.world.bodies[body].colliders();
        own.iter()
            .flat_map(|own| self.world.contact_pairs_with(*own))
            .flat_map(|pair| pair.solver_manifolds())
            .any(|manifold| !manifold.data.solver_contacts.is_empty())
    }

    /// Moves a lying walker on, because it has no room to get up here. Returns its column.
    fn crawl(&mut self, i: usize, body: RigidBodyHandle, pushed: Option<f32>) -> f32 {
        let middle = self.world.bodies[body].translation();
        let facing = self.walkers[i].facing;
        let wall = (6..=8).any(|distance| {
            let ahead = Vector::new(facing.sign() * distance as f32, 0.0);
            self.terrain.solid_at(middle + ahead)
        });
        // A low step or a low roof lies above or below the middle. It shows by stopping the walker.
        let stopped = pushed.is_some_and(|x| (middle.x - x) * facing.sign() < 1.0);
        let turns = wall || stopped;
        let facing = if turns { facing.turned() } else { facing };
        self.walkers[i].facing = facing;
        let push = Vector::new(facing.sign() * CRAWL_SPEED, 0.0);
        self.world.bodies[body].set_linvel(push, true);
        middle.x
    }

    /// Places for the feet at most one cell up or down, the nearest first.
    fn near(&self, feet: Vector) -> impl Iterator<Item = Vector> + use<> {
        let base = feet.y.round();
        [base, base + 1.0, base - 1.0]
            .into_iter()
            .map(move |y| Vector::new(feet.x, y))
            .filter(move |p| (p.y - feet.y).abs() <= 1.0)
    }

    /// The nearest place, at most one cell up or down, where a walker can stand upright.
    fn footing(&self, feet: Vector) -> Option<Vector> {
        self.near(feet)
            .find(|place| self.fits(*place) && self.carried(*place))
    }

    fn update_on_grid(&mut self, i: usize) {
        let Walker {
            feet,
            facing,
            state,
            ..
        } = self.walkers[i];
        if self.gauge.depth(feet, REACH_ON_GRID) >= DEPTH_TO_LIFT {
            let speed = match state {
                State::Fall { speed } => speed,
                _ => 0.0,
            };
            self.throw(i, Vector::new(0.0, -speed));
            if let State::Body { afloat, .. } = &mut self.walkers[i].state {
                *afloat = true;
            }
            return;
        }
        // A crate may have moved into the walker, or a bridge may have grown below it.
        let Some(feet) = self.climb(feet) else {
            self.throw(i, Vector::ZERO);
            return;
        };
        self.walkers[i].feet = feet;
        if let State::Fall { speed } = state {
            self.fall(i, speed);
            return;
        }
        if !self.carried(feet) {
            self.walkers[i].set(State::Fall { speed: 0.0 }, self.tick);
            return;
        }
        let next = match state {
            State::Walk | State::Stand => {
                self.walk(i);
                return;
            }
            State::Recover { left: 1 } => State::Walk,
            State::Recover { left } => State::Recover { left: left - 1 },
            State::Dig { worked } => self.dig(i, worked + 1),
            State::Bridge {
                steps,
                worked,
                waited,
            } => self.bridge(i, facing, [steps, worked + 1, waited]),
            State::Block | State::Fall { .. } | State::Body { .. } => state,
        };
        self.walkers[i].set(next, self.tick);
    }

    fn walk(&mut self, i: usize) {
        let Walker {
            feet, mut facing, ..
        } = self.walkers[i];
        if self.is_blocked(feet, facing) {
            if self.is_blocked(feet, facing.turned()) {
                self.walkers[i].set(State::Stand, self.tick);
                return;
            }
            facing = facing.turned();
        }
        let walker_feet = self.advance(feet, facing, STRIDE).unwrap_or(feet);
        let walker = &mut self.walkers[i];
        walker.facing = facing;
        walker.feet = walker_feet;
        walker.set(State::Walk, self.tick);
    }

    /// Lets a walker fall for one tick, down to the first thing that carries it.
    fn fall(&mut self, i: usize, speed: f32) {
        let feet = self.walkers[i].feet;
        let end = feet.y - (speed + GRAVITY * TICK / 2.0) * TICK;
        let ground = (end.ceil() as i32..=feet.y.floor() as i32)
            .rev()
            .map(|y| Vector::new(feet.x, y as f32))
            .find(|place| self.carried(*place));
        let (tick, walker) = (self.tick, &mut self.walkers[i]);
        match ground {
            Some(place) => {
                let height = feet.y - place.y;
                walker.impact = (speed * speed + 2.0 * GRAVITY * height).sqrt();
                walker.feet = place;
                walker.set(State::Walk, tick);
            }
            None => {
                walker.feet.y = end;
                let speed = speed + GRAVITY * TICK;
                walker.set(State::Fall { speed }, tick);
            }
        }
    }

    // ── Skills ──────────────────────────────────────────────────────────

    /// Whether there is ground below the walker, and none of it is rock.
    fn can_dig(&self, feet: Vector) -> bool {
        let (middle, row) = (feet.x.round() as i32, feet.y as i32 - 1);
        let half = CAPSULE_RADIUS as i32;
        let mut below = (middle - half..middle + half).map(|x| self.terrain.material(x, row));
        below.clone().any(|material| material != Material::Empty)
            && below.all(|material| material != Material::Rock)
    }

    fn dig(&mut self, i: usize, worked: u32) -> State {
        let feet = self.walkers[i].feet;
        if worked < DIG_TICKS {
            return State::Dig { worked };
        }
        if !self.can_dig(feet) {
            return State::Walk;
        }
        let (middle, row) = (feet.x.round() as i32, feet.y as i32 - 1);
        let shaft = middle - HALF_SHAFT..middle + HALF_SHAFT;
        self.terrain.remove(shaft, row..row + 1, &mut self.world);
        if self.carried(feet) {
            return State::Walk; // a crate or the catapult lies in the shaft
        }
        self.walkers[i].feet.y -= 1.0;
        if self.carried(self.walkers[i].feet) {
            State::Dig { worked: 0 }
        } else {
            State::Fall { speed: 0.0 }
        }
    }

    /// `counts` are the counters of [`State::Bridge`].
    fn bridge(&mut self, i: usize, facing: Facing, counts: [u32; 3]) -> State {
        let [steps, worked, waited] = counts;
        let feet = self.walkers[i].feet;
        let turn = |sim: &mut Self| {
            sim.walkers[i].facing = facing.turned();
            State::Walk
        };
        if self.faces_blocker(feet, facing) {
            return turn(self);
        }
        if worked < BRIDGE_LAY {
            return State::Bridge {
                steps,
                worked,
                waited,
            };
        }
        if worked == BRIDGE_LAY {
            match self.lay_step(feet, facing) {
                Step::Laid => {}
                Step::Later if waited + 1 < BRIDGE_PATIENCE => {
                    return State::Bridge {
                        steps,
                        worked: worked - 1,
                        waited: waited + 1,
                    };
                }
                Step::Later | Step::Never => return turn(self),
            }
        } else if let Some(place) = self.advance(feet, facing, STRIDE) {
            self.walkers[i].feet = place;
        } else {
            return turn(self);
        }
        let steps = steps + u32::from(worked == BRIDGE_LAY);
        match worked {
            BRIDGE_TICKS if steps == BRIDGE_STEPS => State::Walk,
            BRIDGE_TICKS => State::Bridge {
                steps,
                worked: 0,
                waited: 0,
            },
            _ => State::Bridge {
                steps,
                worked,
                waited: 0,
            },
        }
    }

    /// Lays one step before the walker's feet, unless something is in the way.
    fn lay_step(&mut self, feet: Vector, facing: Facing) -> Step {
        let step = next_step(feet, facing);
        let (low, high) = corners(&step);
        let (x, y) = step;
        let inside =
            x.start >= 0 && x.end <= self.terrain.width() && y.end <= self.terrain.height();
        let free = y.clone().all(|cy| x.clone().all(|cx| !self.filled(cx, cy)));
        let arm = self.catapult.as_ref().is_some_and(|c| c.needs(low, high));
        // Whoever enters there would be shut in.
        let hatch = self
            .hatch()
            .is_some_and(|h| overlaps(h, CAPSULE_RADIUS, low, high));
        if !inside || !free || arm || hatch {
            return Step::Never;
        }
        let mut trapped = self
            .walkers
            .iter()
            .filter(|w| match w.state {
                State::Body { .. } => overlaps(w.feet, HEIGHT / 2.0, low, high),
                _ => self.is_trapped_by(w.feet, low, high),
            })
            .map(|w| w.state)
            .peekable();
        if trapped.peek().is_some() {
            // Walkers that stay where they are would hold up the work for ever.
            let stays = |s| matches!(s, State::Block | State::Stand | State::Bridge { .. });
            return if trapped.any(stays) {
                Step::Never
            } else {
                Step::Later
            };
        }
        self.terrain.build(x, y, &mut self.world);
        self.liquid.leave_ground(low, high, &self.terrain);
        Step::Laid
    }

    /// Whether new ground in this box would shut in an upright walker, which cannot climb it.
    fn is_trapped_by(&self, feet: Vector, low: Vector, high: Vector) -> bool {
        let on_top = Vector::new(feet.x, high.y);
        let climbs = high.y - feet.y <= MAX_STEP as f32 && self.fits(on_top);
        overlaps(feet, HALF_FOOT, low, high) && !climbs
    }
}

/// Columns and rows of the next step of a bridge.
fn next_step(feet: Vector, facing: Facing) -> (Range<i32>, Range<i32>) {
    let x = match facing {
        Facing::Right => {
            let first = feet.x.ceil() as i32 + 1;
            first..first + BRIDGE_LENGTH
        }
        Facing::Left => {
            let end = feet.x.floor() as i32 - 1;
            end - BRIDGE_LENGTH..end
        }
    };
    (x, feet.y as i32..feet.y as i32 + BRIDGE_RISE)
}

/// The lower left and the upper right corner.
fn corners((x, y): &(Range<i32>, Range<i32>)) -> (Vector, Vector) {
    let corner = |x: i32, y: i32| Vector::new(x as f32, y as f32);
    (corner(x.start, y.start), corner(x.end, y.end))
}

/// Whether a walker of this half width reaches into a box.
fn overlaps(feet: Vector, half: f32, low: Vector, high: Vector) -> bool {
    feet.x - half < high.x && feet.x + half > low.x && feet.y < high.y && feet.y + HEIGHT > low.y
}

/// What came of laying a step of a bridge.
enum Step {
    Laid,
    /// Somebody passes, so the walker waits.
    Later,
    Never,
}

/// How a walker leaves the level.
enum End {
    Rescued,
    Lost(Cause),
}
