//! Walkers: how they move on the grid, their skills, how they become physics bodies and back,
//! and how they are lost or rescued.

use crate::hash::Hasher;
use crate::liquid::{Gauge, Outline};
use crate::occupancy::Cover;
use crate::simulation::{
    ARM, CLEAR_PATIENCE, CRATE, Clearing, GRAVITY, Loss, Refusal, Report, Simulation, TERRAIN,
    TICKS_PER_SECOND, WALKER, contacts, groups,
};
use crate::terrain::Material;
use rapier2d::prelude::*;
use std::ops::Range;

pub const HEIGHT: f32 = 10.0;
pub const CAPSULE_RADIUS: f32 = 3.0;
/// Half the distance between the centres of the capsule's round ends.
pub const CAPSULE_HALF: f32 = 2.0;
const FRICTION: f32 = 0.8;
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
/// Longest fall from rest onto level ground that a walker survives, in cells.
pub const SURVIVABLE_FALL: f32 = DEADLY_SPEED * DEADLY_SPEED / (2.0 * GRAVITY);
/// Ticks with the head under liquid that a walker does not survive.
const DROWNING_TICKS: u32 = 300;
/// Ticks afloat in liquid of at least this depth after which a walker that cannot swim is lost.
const TIRING_TICKS: u32 = 600;
const DEPTH_TO_TIRE: f32 = 8.0;
/// For so many ticks before that, it is shown to be tired.
const TIRING_WARNING: u32 = 180;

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
/// When Clear all ends walkers, one that found no room to get up and has lain still again for so many
/// ticks is stuck where it is.
const CALM_ENOUGH: u32 = CALM_TICKS / 2;
/// Speed with which a walker that has no room to get up pushes itself along.
const CRAWL_SPEED: f32 = 40.0;
/// After so many ticks a walker that crawls out from below a crate, and does not get on, turns
/// round. Whoever is jolted again and again never lies still for `CALM_TICKS`.
const CRAWL_TICKS: u32 = 120;
/// A crate lies on a walker when it presses on it from at least 30 degrees above the side. This is
/// the sine. A crate that only stands beside a walker presses on it from the side.
const PRESSES_DOWN: f32 = 0.5;
/// Length of `walker.recover` in the asset library.
const RECOVER_TICKS: u32 = 42;

/// Swimming speed in calm liquid, and the speed of climbing out, in cells per second.
const SWIM_SPEED: f32 = 15.0;
/// Highest bank above the surface that a swimmer climbs, and how far the gauge may misread it.
const BANK: f32 = 4.0;
const GAUGE_ERROR: f32 = 0.5;
/// A swimmer looks after so many ticks whether something solid has stopped it.
const SWIM_PATIENCE: u32 = 30;
/// Ticks after which a climb out of the liquid is given up.
const CLIMB_PATIENCE: u32 = 120;
/// Largest change of a swimmer's speed in each tick, sideways and upwards or downwards, in cells
/// per second. More would push crates about like toys.
const SWIM_STROKE: Vector = Vector::new(1.0, 2.0);
/// Depth at which a swimmer holds its middle: where a floating walker lies by itself.
const DRAUGHT: f32 = 1.5;
/// How fast a swimmer, and a walker with an open aid, turns upright: radians per second for each
/// radian.
const UPRIGHT: f32 = -5.0;
/// Below this speed a body begins to swim. Before that the liquid brakes it.
const CATCH_SPEED: f32 = 60.0;
/// Share of a new reading of the surface in the average. Waves and bobbing move single readings.
const SURFACE_SHARE: f32 = 0.05;

/// Faster downwards than this, a walker that has Soft landing opens its aid, in cells per second.
/// That is after a fall of about 20 cells.
const OPENING_SPEED: f32 = 80.0;
/// The aid slows a walker down to these speeds downwards and sideways, by so much in each tick.
const SINKING: f32 = 60.0;
const SINKING_BRAKE: f32 = 10.0;
const DRIFT: f32 = 30.0;
const DRIFT_BRAKE: f32 = 2.0;

/// Ticks for each row of cells that a digging walker removes.
const DIG_TICKS: u32 = 6;
/// Half the width of a shaft.
const HALF_SHAFT: i32 = 4;

/// Ticks for each column of cells that a tunnelling walker removes, and height of its passage.
const TUNNEL_TICKS: u32 = 4;
const TUNNEL_HEIGHT: i32 = 12;
/// How far ahead the ground may begin when a walker is given Tunnel, in cells.
const TUNNEL_REACH: f32 = 30.0;
/// How far ahead a tunnelling walker looks for more ground when it has got through.
const TUNNEL_LOOK: f32 = 8.0;
/// How far ahead of its feet a walker looks for obstacles, because they are narrower than its body.
const LOOK_AHEAD: f32 = 3.0;
/// Where an obstacle that it sees like that begins at the latest.
const FRONT: f32 = 3.5;
/// Ticks that a walker needs for the longest way to the ground. It stops where its body touches it.
const TUNNEL_WALK: u32 = ((TUNNEL_REACH - CAPSULE_RADIUS) / STRIDE) as u32;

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
    /// Learnt: a walker accepts it in any state and keeps it.
    Swim,
    /// Learnt as well.
    SoftLanding,
    Tunnel,
}

impl Skill {
    /// Whether a walker keeps it once it has it, whatever it does.
    fn is_learnt(self) -> bool {
        matches!(self, Self::Swim | Self::SoftLanding)
    }
}

/// Why a walker was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Impact,
    Drowned,
    /// Afloat for too long without being able to swim.
    Tired,
    LeftLevel,
    /// Clear all ended it.
    Cleared {
        /// Whether it floated then.
        afloat: bool,
    },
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
    Tunnel {
        /// Lowest row of the passage, once the walker has reached the ground.
        floor: Option<i32>,
        /// Ticks that it has walked towards the ground, then ticks since the last column was removed.
        worked: u32,
    },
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
    /// Ticks afloat in deep liquid since it was last on its feet. A swimmer does not tire.
    pub tired: u32,
    /// Whether liquid was directly over the head at the end of the last tick. Then a body paddles.
    covered: bool,
    /// How it swims, if it has learnt it.
    swim: Option<Swim>,
    /// Whether it has learnt Soft landing, and whether its aid is open.
    soft_landing: bool,
    open: bool,
    /// Fastest hit against something solid in this tick.
    impact: f32,
}

/// What a walker that can swim remembers while it is a body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Swim {
    /// Whether it swims.
    active: bool,
    /// Whether the particles neither carry nor brake it. That begins when it is slow in the liquid
    /// and lasts until it has left it: a body that comes back among them would drive them apart.
    clear: bool,
    /// Height of the surface, averaged over time.
    surface: f32,
    /// Column and ticks since the last look at how far it got.
    from: f32,
    ticks: u32,
    /// Where it leaves the liquid, at or just above the bank, and the ticks that are left for it.
    climb: Option<(Vector, u32)>,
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
            tired: 0,
            covered: false,
            swim: None,
            soft_landing: false,
            open: false,
            impact: 0.0,
        }
    }

    /// Whether it has learnt to swim.
    pub fn can_swim(&self) -> bool {
        self.swim.is_some()
    }

    /// Whether it has learnt Soft landing.
    pub fn can_land_softly(&self) -> bool {
        self.soft_landing
    }

    /// Whether the aid of Soft landing is open.
    pub fn aid_is_open(&self) -> bool {
        self.open
    }

    /// Opens the aid of a walker that has one, if it moves down so fast. Returns the speed after a
    /// tick, in which the walker has already gained that of falling freely.
    fn brake(&mut self, speed: f32) -> f32 {
        self.open |= self.soft_landing && speed > OPENING_SPEED;
        if self.open && speed > SINKING {
            (speed - GRAVITY * TICK - SINKING_BRAKE).max(SINKING)
        } else {
            speed
        }
    }

    /// Whether it swims at the moment.
    pub fn swims(&self) -> bool {
        self.swim.is_some_and(|swim| swim.active)
    }

    /// Whether it swims and is just climbing out.
    pub fn climbs(&self) -> bool {
        self.swim.is_some_and(|swim| swim.climb.is_some())
    }

    /// Whether it floats and will soon be lost by tiring.
    pub fn is_tired(&self) -> bool {
        let afloat = matches!(self.state, State::Body { afloat: true, .. });
        afloat && !self.can_swim() && self.tired >= TIRING_TICKS - TIRING_WARNING
    }

    /// Whether its body exchanges forces with the liquid.
    pub(crate) fn meets_liquid(&self) -> bool {
        self.swim.is_none_or(|swim| !swim.clear)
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
        // Without Soft landing the word is the same as before there was one.
        let soft = u64::from(self.open) << 3 | u64::from(self.soft_landing) << 2;
        let covered = u64::from(self.covered) << 1;
        h.word(soft | covered | u64::from(self.facing == Facing::Right));
        h.word(u64::from(self.since) << 32 | u64::from(self.under));
        h.word(u64::from(self.tired));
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
            // The highest bit of the first number says that there is a floor.
            State::Tunnel { floor, worked } => {
                pack(9, floor.map_or(0, |y| 1 << 27 | y as u32), worked)
            }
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
        if let Some(swim) = self.swim {
            let flags = u64::from(swim.clear) << 1 | u64::from(swim.active);
            h.word(flags << 32 | u64::from(swim.ticks));
            h.vector(Vector::new(swim.surface, swim.from));
            let (place, left) = swim.climb.unwrap_or_default();
            h.vector(place);
            h.word(u64::from(swim.climb.is_some()) << 32 | u64::from(left));
        }
    }
}

/// What stops a walker on the ground within the next cells.
enum Ahead {
    Nothing,
    /// Ground that a passage with its floor in this row can go through.
    Ground(i32),
    /// Something else: rock, a crate, or the catapult.
    Obstacle,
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
        let keeps = |c: &crate::Catapult| c.keeps(feet, place, self.can_fire());
        if self.catapult.as_ref().is_some_and(keeps) {
            return None;
        }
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
        let ground = (0..=MAX_STEP)
            .map(|step| place - Vector::new(0.0, step as f32))
            .find(|lower| self.carried(*lower));
        // With one foot in that place already, it does not step off the bank either.
        if ground.is_none() && missing(place) && self.carried(feet) {
            return None;
        }
        ground.or(Some(place))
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
        if !state.takes_skill() && !skill.is_learnt() {
            return Err(Refusal::NotOnGround);
        }
        let start = match skill {
            Skill::Swim if self.walkers[i].can_swim() => return Err(Refusal::NotPossible),
            Skill::Swim => {
                self.walkers[i].swim = Some(Swim::default());
                self.walkers[i].tired = 0;
                return Ok(());
            }
            Skill::SoftLanding if self.walkers[i].soft_landing => {
                return Err(Refusal::NotPossible);
            }
            Skill::SoftLanding => {
                self.walkers[i].soft_landing = true;
                return Ok(());
            }
            Skill::Dig => State::Dig { worked: 0 },
            Skill::Bridge => State::Bridge {
                steps: 0,
                worked: 0,
                waited: 0,
            },
            Skill::Block => State::Block,
            Skill::Tunnel => State::Tunnel {
                floor: None,
                worked: 0,
            },
        };
        let possible = match skill {
            Skill::Dig => self.can_dig(feet),
            Skill::Tunnel => self.can_tunnel(feet, self.walkers[i].facing),
            _ => true,
        };
        if start.same_kind(state) || !possible {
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
                .friction(FRICTION)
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
        self.walkers[i].open = false;
        self.walkers[i].swim = self.walkers[i].swim.map(|_| Swim::default());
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

    /// Turns every walker that stands on the catapult's arm into a physics body. Whoever is on it,
    /// also lying, falling or on a crate, faces the way of the throw, so that it walks on after the
    /// landing. Nobody else is turned, such as a walker on its bridge below the arm.
    ///
    /// When the shot also closes the bucket, whoever is not past the side has left it already. It
    /// goes on with what it does. One right at the side is moved until it has a foot on the bank.
    pub(crate) fn throw_from_arm(&mut self, closes: bool) {
        let Some(catapult) = &self.catapult else {
            return;
        };
        let (level, side) = (catapult.pivot().y, catapult.outer_side());
        for i in 0..self.walkers.len() {
            let Walker { feet, state, .. } = self.walkers[i];
            let reach = Vector::new(HALF_FOOT, 1.0);
            let near = |c: &crate::Catapult| c.needs(feet - reach, feet + reach);
            let below = feet.y.floor() as i32 - 1;
            let stands_on = |cover| foot(feet.x).any(|x| self.occupancy.at(x, below) == cover);
            let on_arm = stands_on(Cover::Arm);
            let falling = matches!(state, State::Body { .. } | State::Fall { .. });
            let left = closes && !falling && feet.x <= side;
            if on_arm && left {
                let x = feet.x.min(side - HALF_FOOT / 2.0);
                let bank = (0..=MAX_STEP)
                    .map(|step| Vector::new(x, feet.y + step as f32))
                    .find(|place| self.fits(*place));
                if let Some(bank) = bank {
                    self.walkers[i].feet = bank;
                    continue;
                }
            }
            let above = feet.y > level && self.catapult.as_ref().is_some_and(near);
            if on_arm || above && !left && (falling || stands_on(Cover::Crate)) {
                self.walkers[i].facing = Facing::Right;
            }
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
        let tired = self.tiredness(i);
        self.walkers[i].tired = tired;
        if tired >= TIRING_TICKS {
            return Some(End::Lost(Cause::Tired));
        }
        let touches = |exit: Vector| {
            let d = (exit - feet).abs();
            d.x <= EXIT_REACH.x && d.y <= EXIT_REACH.y
        };
        let walks = matches!(state, State::Walk | State::Stand);
        // Rescue comes first up to the tick in which the countdown of Clear all ends.
        let too_late =
            matches!(self.clearing, Some(Clearing::WindingDown(left)) if left < CLEAR_PATIENCE);
        if walks && !too_late && self.exit.is_some_and(touches) {
            return Some(End::Rescued);
        }
        self.winds_down(i)
    }

    /// Ends a walker when Clear all has counted down and the walker is on something or floats.
    ///
    /// Who flies against a cliff goes on until something carries it from below, or until it is
    /// stuck. So the picture of a resting walker never hangs in the air, unless nothing ended it for
    /// so long that it has to go anyway.
    fn winds_down(&self, i: usize) -> Option<End> {
        let Some(Clearing::WindingDown(left)) = self.clearing else {
            return None;
        };
        let Walker { feet, state, .. } = self.walkers[i];
        let afloat = matches!(state, State::Body { afloat: true, .. });
        let ends = match state {
            State::Body {
                body, calm, pushed, ..
            } => {
                let stuck = pushed.is_some() && calm >= CALM_ENOUGH;
                afloat || stuck || self.is_held_up(body, feet)
            }
            _ => self.carried(feet),
        };
        (ends || left == 0).then_some(End::Lost(Cause::Cleared { afloat }))
    }

    /// Whether ground, a crate or the catapult carries a body from below: it touches the body there,
    /// and is also below its middle. The edge of a step in a steep wall touches from below too, but
    /// only at the side, and the body goes on falling.
    fn is_held_up(&self, body: RigidBodyHandle, feet: Vector) -> bool {
        self.is_held_up_by(body, feet, |_| true)
    }

    /// The same, if only what moves with such a speed counts.
    fn is_held_up_by(
        &self,
        body: RigidBodyHandle,
        feet: Vector,
        counts: impl Fn(Vector) -> bool,
    ) -> bool {
        let (x, y) = (feet.x.floor() as i32, feet.y.floor() as i32);
        if !(y - 2..=y).any(|y| self.filled(x, y)) {
            return false;
        }
        let own = self.world.bodies[body].colliders()[0];
        contacts(&self.world, own).any(|(pair, _)| {
            // Contact normals point from the first collider to the second.
            let (towards, other) = if pair.collider1 == own {
                (1.0, pair.collider2)
            } else {
                (-1.0, pair.collider1)
            };
            let other = self.world.colliders[other].parent();
            let speed = other.map_or(Vector::ZERO, |b| self.world.bodies[b].linvel());
            let below = pair.solver_manifolds().iter().any(|manifold| {
                let touches = !manifold.data.solver_contacts.is_empty();
                touches && manifold.data.normal.y * towards < -PRESSES_DOWN
            });
            below && counts(speed)
        })
    }

    /// The count for tiring after this tick. It stands still while a walker is out of deep liquid
    /// but not on its feet yet, so bobbing does not restart it.
    fn tiredness(&self, i: usize) -> u32 {
        let walker = &self.walkers[i];
        match walker.state {
            _ if walker.can_swim() => 0,
            // It lies flat with about 5 cells of liquid round it, so `afloat` comes and goes.
            State::Body { .. } => {
                let reading = self.gauge.surface(walker.feet);
                let floats = |(surface, _)| {
                    surface - walker.feet.y >= DEPTH_TO_SETTLE
                        && self.is_deep(walker.feet, surface, DEPTH_TO_TIRE)
                };
                walker.tired + u32::from(reading.is_some_and(floats))
            }
            State::Fall { .. } | State::Recover { .. } => walker.tired,
            _ => 0,
        }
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
        // Liquid flows through a swimmer, and leaves gaps for a while.
        let afloat = depth >= limit || self.walkers[i].swims();
        if let Some(place) = self.swim(i, body) {
            self.world.remove_body(body);
            self.walkers[i].feet = place;
            self.walkers[i].set(State::Walk, self.tick);
            return;
        }
        let climbs = self.walkers[i].swim.is_some_and(|s| s.climb.is_some());
        let velocity = self.world.bodies[body].linvel();
        if self.walkers[i].covered && !climbs && velocity.y < PADDLE_SPEED {
            let rise = (velocity.y + PADDLE_STROKE).min(PADDLE_SPEED);
            self.world.bodies[body].set_linvel(Vector::new(velocity.x, rise), true);
        }
        let still = velocity.length() < CALM_SPEED && depth < DEPTH_TO_STAND;
        let footing = self.footing(feet).filter(|_| still);
        let rests = footing.is_some() || still && self.touches_support(body);
        self.land_softly(i, body, afloat || rests);
        let mut calm = if rests { calm + 1 } else { 0 };
        let mut upright = None;
        // A walker on the grid holds nothing up. A crate on it would sink and knock it down again.
        let loads = if calm >= CALM_TICKS || pushed.is_some() {
            self.loads(body)
        } else {
            vec![]
        };
        // Pressed down, it would not get far with one push. A shot or liquid moves it as usual.
        let slow = velocity.length() < CRAWL_SPEED + CALM_SPEED && depth < DEPTH_TO_STAND;
        let crawls = pushed.is_some() && !loads.is_empty() && slow;
        self.set_slippery(body, crawls);
        if crawls {
            let push = self.walkers[i].facing.sign() * CRAWL_SPEED;
            self.world.bodies[body].set_linvel(Vector::new(push, velocity.y), true);
        }
        let lies_for = self.tick - self.walkers[i].since + 1;
        if crawls && calm < CALM_TICKS && lies_for.is_multiple_of(CRAWL_TICKS) {
            pushed = Some(self.crawl(i, body, pushed, &loads));
        }
        if calm >= CALM_TICKS {
            let left = RECOVER_TICKS;
            upright = if footing.is_some() || !loads.is_empty() || self.is_crate_over(feet) {
                // Below a crate its own place is not free, but one beside the crate can be.
                self.clear_footing(body, feet, &loads)
                    .map(|place| (place, State::Recover { left }))
            } else {
                // It lies across a gap, so it slips in with its feet first.
                self.near(feet)
                    .find(|place| self.fits(*place))
                    .map(|place| (place, State::Fall { speed: 0.0 }))
            };
            if upright.is_none() {
                pushed = Some(self.crawl(i, body, pushed, &loads));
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

    /// One tick of Soft landing for a body, which turns upright below its open aid.
    ///
    /// The aid closes when something carries the body from below or throws it up, and when it `ends`
    /// for another reason. A crate that falls as fast itself carries nobody. Sliding down a wall does not close it: the walker would fall on without it.
    fn land_softly(&mut self, i: usize, body: RigidBodyHandle, ends: bool) {
        let velocity = self.world.bodies[body].linvel();
        let walker = &self.walkers[i];
        if !walker.open && !(walker.soft_landing && -velocity.y > OPENING_SPEED) {
            return;
        }
        let carries = |speed: Vector| -speed.y <= OPENING_SPEED;
        if ends || velocity.y >= 0.0 || self.is_held_up_by(body, walker.feet, carries) {
            self.walkers[i].open = false;
            return;
        }
        let down = self.walkers[i].brake(-velocity.y);
        let most = (velocity.x.abs() - DRIFT_BRAKE).max(DRIFT);
        let item = &mut self.world.bodies[body];
        item.set_linvel(Vector::new(velocity.x.clamp(-most, most), -down), true);
        item.set_angvel(item.rotation().angle() * UPRIGHT, true);
    }

    // ── Swimming ────────────────────────────────────────────────────────

    /// Moves a floating walker that can swim. Returns the place where it stands after a climb.
    fn swim(&mut self, i: usize, body: RigidBodyHandle) -> Option<Vector> {
        let mut swim = self.walkers[i].swim?;
        let slow = self.world.bodies[body].linvel().length() < CATCH_SPEED;
        let middle = self.world.bodies[body].translation();
        swim.clear = self.gauge.wets(middle, HEIGHT / 2.0 + 1.0) && (swim.clear || slow);
        let place = if let Some((place, left)) = swim.climb {
            self.climb_out(i, body, &mut swim, place, left)
        } else {
            let reading = self.gauge.surface(self.walkers[i].feet);
            let reading = reading.filter(|(surface, _)| {
                let feet = self.walkers[i].feet;
                swim.clear
                    && surface - feet.y >= DEPTH_TO_SETTLE
                    && self.is_deep(feet, *surface, DEPTH_TO_STAND)
            });
            match reading {
                Some((surface, flow)) => self.stroke(i, body, &mut swim, surface, flow),
                None => {
                    swim = Swim {
                        clear: swim.clear,
                        ..Swim::default()
                    };
                    self.world.bodies[body].set_gravity_scale(1.0, true);
                }
            }
            None
        };
        self.walkers[i].swim = Some(swim);
        place
    }

    /// One tick of swimming: with the flow and ahead, with the middle just below the surface.
    fn stroke(
        &mut self,
        i: usize,
        body: RigidBodyHandle,
        swim: &mut Swim,
        surface: f32,
        flow: Vector,
    ) {
        let Walker {
            feet,
            facing,
            under,
            ..
        } = self.walkers[i];
        if !swim.active {
            *swim = Swim {
                active: true,
                clear: swim.clear,
                surface,
                from: feet.x,
                ..Swim::default()
            };
        }
        swim.surface += (surface - swim.surface) * SURFACE_SHARE;
        if under == 0 {
            let place = self.bank(feet, facing, swim.surface);
            swim.climb = place.map(|place| (place, CLIMB_PATIENCE));
        }
        let item = &mut self.world.bodies[body];
        let (velocity, middle) = (item.linvel(), item.translation());
        let rise = ((surface - DRAUGHT - middle.y) * 4.0).clamp(-PADDLE_SPEED, PADDLE_SPEED);
        let lack = Vector::new(flow.x + facing.sign() * SWIM_SPEED, rise) - velocity;
        item.set_gravity_scale(0.0, true);
        item.set_linvel(velocity + lack.clamp(-SWIM_STROKE, SWIM_STROKE), true);
        // It comes upright.
        item.set_angvel(item.rotation().angle() * UPRIGHT, true);
        swim.ticks += 1;
        if swim.ticks >= SWIM_PATIENCE {
            let stopped = (feet.x - swim.from) * facing.sign() < 1.0;
            if stopped && swim.climb.is_none() && self.meets_solid(feet, facing) {
                self.walkers[i].facing = facing.turned();
            }
            swim.ticks = 0;
            swim.from = feet.x;
        }
    }

    /// One tick of climbing out: up beside the bank, then onto it.
    fn climb_out(
        &mut self,
        i: usize,
        body: RigidBodyHandle,
        swim: &mut Swim,
        place: Vector,
        left: u32,
    ) -> Option<Vector> {
        let Walker { feet, facing, .. } = self.walkers[i];
        let high = feet.y >= place.y;
        let below = |step: i32| place - Vector::new(0.0, step as f32);
        let free = self.fits(place) && (0..=MAX_STEP).any(|step| self.is_bank(below(step)));
        if free && high && (place.x - feet.x) * facing.sign() <= 0.5 {
            *swim = Swim::default();
            return Some(place);
        }
        if !free || left == 0 {
            // What stopped it for so long is something that it cannot climb.
            if free && self.meets_solid(feet, facing) {
                self.walkers[i].facing = facing.turned();
            }
            *swim = Swim {
                clear: swim.clear,
                ..Swim::default()
            };
            self.world.bodies[body].set_gravity_scale(1.0, true);
            return None;
        }
        swim.climb = Some((place, left - 1));
        let velocity = if high {
            Vector::new(facing.sign() * SWIM_SPEED, 0.0)
        } else {
            Vector::new(0.0, SWIM_SPEED)
        };
        let item = &mut self.world.bodies[body];
        let lack = velocity - item.linvel();
        item.set_linvel(item.linvel() + lack.clamp(-SWIM_STROKE, SWIM_STROKE), true);
        None
    }

    /// Whether liquid with this surface is so deep below a floating walker, down to ground or a
    /// crate. The walker mostly lies flat, so the depth above its lowest point says little.
    fn is_deep(&self, feet: Vector, surface: f32, depth: f32) -> bool {
        let column = feet.x.floor() as i32;
        let low = (surface - depth).floor() as i32;
        // A body that lies on the ground can reach a little into it.
        (low..feet.y.round() as i32).all(|y| !self.massive(column, y))
    }

    /// Whether something solid is directly ahead of a swimmer. A current can stop it as well.
    fn meets_solid(&self, feet: Vector, facing: Facing) -> bool {
        let low = feet.y.floor() as i32;
        (3..=5).any(|distance| {
            let column = (feet.x + facing.sign() * distance as f32).floor() as i32;
            (low..low + HEIGHT as i32).any(|y| self.filled(column, y))
        })
    }

    /// Where a swimmer can climb out: over the nearest ground or crate ahead that is at most
    /// `BANK` above the surface, or so little below it that liquid does not lift the walker again.
    /// The place is up to a step higher than that, if the body needs it to get past an edge.
    fn bank(&self, feet: Vector, facing: Facing, surface: f32) -> Option<Vector> {
        let low = (surface - DEPTH_TO_STAND).ceil() as i32;
        let high = (surface + BANK + GAUGE_ERROR).floor() as i32;
        (3..=6).find_map(|distance| {
            let at = |d: i32, y: i32| Vector::new(feet.x + facing.sign() * d as f32, y as f32);
            let ground = (low..=high).find(|y| {
                let place = at(distance, *y);
                self.is_bank(place) && self.fits(place)
            })?;
            (ground..=high.min(ground + MAX_STEP))
                .find(|y| (0..=distance).all(|d| self.body_fits(at(d, *y))))
                .map(|y| at(distance, y))
        })
    }

    /// Whether an upright body has room here. It is wider than a walker's feet, and round below.
    fn body_fits(&self, feet: Vector) -> bool {
        let left = (feet.x - CAPSULE_RADIUS).floor() as i32;
        let right = (feet.x + CAPSULE_RADIUS).ceil() as i32;
        (left..right).all(|x| {
            let away = (x as f32 - feet.x).max(feet.x - (x + 1) as f32).max(0.0);
            let half = (CAPSULE_RADIUS * CAPSULE_RADIUS - away * away)
                .max(0.0)
                .sqrt();
            let low = (feet.y + CAPSULE_RADIUS - half).floor() as i32;
            let high = (feet.y + HEIGHT - CAPSULE_RADIUS + half).ceil() as i32;
            (low..high).all(|y| !self.massive(x, y))
        })
    }

    /// Whether ground or a crate at rest carries a walker here.
    fn is_bank(&self, place: Vector) -> bool {
        let below = place.y.floor() as i32 - 1;
        let rests = |x: i32| {
            let at = Vector::new(x as f32 + 0.5, below as f32 + 0.5);
            self.crates.iter().any(|item| {
                let body = &self.world.bodies[item.body];
                let away = body.position().inverse_transform_point(at).abs();
                away.x.max(away.y) <= item.half + 0.5 && body.linvel().length() < CALM_SPEED
            })
        };
        foot(place.x).any(|x| {
            self.terrain.solid(x, below) || self.occupancy.at(x, below) == Cover::Crate && rests(x)
        })
    }

    /// Whether a body touches ground, a crate or the catapult.
    fn touches_support(&self, body: RigidBodyHandle) -> bool {
        let own = self.world.bodies[body].colliders();
        own.iter()
            .flat_map(|own| contacts(&self.world, *own))
            .flat_map(|(pair, _)| pair.solver_manifolds())
            .any(|manifold| !manifold.data.solver_contacts.is_empty())
    }

    /// The columns of each crate that rests on a body, from its left to its right end.
    pub(crate) fn loads(&self, body: RigidBodyHandle) -> Vec<(f32, f32)> {
        let own = self.world.bodies[body].colliders()[0];
        let rests = |(pair, other): &(&ContactPair, &Collider)| {
            // Contact normals point from the first collider to the second.
            let towards = if pair.collider1 == own { 1.0 } else { -1.0 };
            let above = pair.solver_manifolds().iter().any(|manifold| {
                let touches = !manifold.data.solver_contacts.is_empty();
                touches && manifold.data.normal.y * towards > PRESSES_DOWN
            });
            above && other.collision_groups().memberships == CRATE
        };
        contacts(&self.world, own)
            .filter(rests)
            .map(|(_, other)| {
                let area = other.compute_aabb();
                (area.mins.x, area.maxs.x)
            })
            .collect()
    }

    /// Whether a crate takes the room in which a walker would stand here, also without touching it.
    fn is_crate_over(&self, feet: Vector) -> bool {
        let low = feet.y.round() as i32;
        let crate_at = |x: i32, y: i32| self.occupancy.at(x, y) == Cover::Crate;
        foot(feet.x).any(|x| (low..low + HEIGHT as i32).any(|y| crate_at(x, y)))
    }

    /// The nearest place within a body's outline where it can stand clear of the crates on it.
    fn clear_footing(
        &self,
        body: RigidBodyHandle,
        feet: Vector,
        loads: &[(f32, f32)],
    ) -> Option<Vector> {
        let axis = self.world.bodies[body]
            .position()
            .transform_vector(Vector::Y);
        let reach = CAPSULE_HALF * axis.x.abs() + CAPSULE_RADIUS - HALF_FOOT;
        let clear = |place: &Vector| {
            let columns = foot(place.x);
            let (start, end) = (columns.start as f32, columns.end as f32);
            loads
                .iter()
                .all(|(left, right)| end <= *left || start >= *right)
        };
        // On whole columns its feet take the least room.
        let column = |d: i32| Vector::new(feet.x.round() + d as f32, feet.y);
        let beside = (0..=reach.ceil() as i32)
            .flat_map(|d| [column(d), column(-d)])
            .filter(|place| (place.x - feet.x).abs() <= reach);
        std::iter::once(feet)
            .chain(beside)
            .filter_map(|place| self.footing(place))
            .find(clear)
    }

    /// Lets a body slide without friction, or ends that. A walker that crawls out from below a crate
    /// would drag it along.
    pub(crate) fn set_slippery(&mut self, body: RigidBodyHandle, slippery: bool) {
        let own = self.world.bodies[body].colliders()[0];
        let (friction, rule) = if slippery {
            (0.0, CoefficientCombineRule::Min)
        } else {
            (FRICTION, CoefficientCombineRule::Average)
        };
        if self.world.colliders[own].friction() != friction {
            let own = &mut self.world.colliders[own];
            own.set_friction(friction);
            own.set_friction_combine_rule(rule);
        }
    }

    /// Moves a lying walker on, because it has no room to get up here. Below a crate it
    /// first tries the shorter way out. Returns its column.
    fn crawl(
        &mut self,
        i: usize,
        body: RigidBodyHandle,
        pushed: Option<f32>,
        loads: &[(f32, f32)],
    ) -> f32 {
        let middle = self.world.bodies[body].translation();
        let facing = match loads.first() {
            Some((left, right)) if pushed.is_none() => {
                if left + right > 2.0 * middle.x {
                    Facing::Left
                } else {
                    Facing::Right
                }
            }
            _ => self.walkers[i].facing,
        };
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
            let walker = &mut self.walkers[i];
            if let State::Body { afloat, .. } = &mut walker.state {
                *afloat = true;
            }
            if let Some(swim) = &mut walker.swim {
                swim.clear = speed < CATCH_SPEED;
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
            State::Tunnel { floor, worked } => self.tunnel(i, floor, worked + 1),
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
                walker.open = false;
                walker.set(State::Walk, tick);
            }
            None => {
                walker.feet.y = end;
                let speed = walker.brake(speed + GRAVITY * TICK);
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

    /// What stops a walker that goes on along the ground, up to so many cells ahead. It looks in
    /// steps, the first of which is one stride.
    fn ahead(&self, feet: Vector, facing: Facing, distance: f32) -> Ahead {
        let mut place = feet;
        let steps = std::iter::once(STRIDE).chain(std::iter::repeat(1.0));
        for step in steps.take(distance.ceil() as usize) {
            match self.advance(place, facing, step) {
                None => {
                    let front = place + Vector::new(facing.sign() * step, 0.0);
                    let floor = place.y.floor() as i32;
                    return if self.climb(front).is_none() && self.can_pass(front.x, floor) {
                        Ahead::Ground(floor)
                    } else {
                        Ahead::Obstacle
                    };
                }
                // Behind an edge it falls.
                Some(next) if !self.carried(next) => return Ahead::Nothing,
                Some(next) => place = next,
            }
        }
        Ahead::Nothing
    }

    /// Whether a passage can go through this column: neither rock nor a crate is in the room that a
    /// walker needs. Rock above that room stays and stops nobody.
    fn can_pass(&self, x: f32, floor: i32) -> bool {
        foot(x).all(|x| {
            (floor..floor + HEIGHT as i32).all(|y| {
                let rock = self.terrain.material(x, y) == Material::Rock;
                !rock && self.occupancy.at(x, y) != Cover::Crate
            })
        })
    }

    /// Whether a walker that goes on from here meets ground that it can tunnel through. Something
    /// else that stops it first, or an edge, hides the ground behind it.
    fn can_tunnel(&self, feet: Vector, facing: Facing) -> bool {
        let mut place = feet;
        for walked in 0.. {
            if self.faces_blocker(place, facing) {
                return false;
            }
            match self.ahead(place, facing, LOOK_AHEAD) {
                Ahead::Ground(floor) => match self.step_before(place, facing, floor) {
                    // Something can still stop it on the step.
                    Some(next) => {
                        place = next;
                        continue;
                    }
                    None => return true,
                },
                Ahead::Nothing if walked < TUNNEL_WALK => {}
                Ahead::Obstacle | Ahead::Nothing => return false,
            }
            match self.advance(place, facing, STRIDE) {
                Some(next) if self.carried(next) => place = next,
                _ => return false,
            }
        }
        false
    }

    /// The next stride of a walker when another step comes before the ground that it tunnels
    /// through at this height. The step must not lose its end.
    fn step_before(&self, feet: Vector, facing: Facing, floor: i32) -> Option<Vector> {
        if floor == feet.y.floor() as i32 {
            return None;
        }
        self.advance(feet, facing, STRIDE)
    }

    /// One tick of Tunnel: first up to the ground, then a column of it every few ticks.
    fn tunnel(&mut self, i: usize, floor: Option<i32>, worked: u32) -> State {
        let Walker { feet, facing, .. } = self.walkers[i];
        let turn = |sim: &mut Self| {
            sim.walkers[i].facing = facing.turned();
            State::Walk
        };
        if self.faces_blocker(feet, facing) {
            return turn(self);
        }
        let Some(floor) = floor else {
            return match self.ahead(feet, facing, LOOK_AHEAD) {
                Ahead::Ground(floor) => match self.step_before(feet, facing, floor) {
                    Some(next) => {
                        self.walkers[i].feet = next;
                        State::Tunnel {
                            floor: None,
                            worked,
                        }
                    }
                    None => State::Tunnel {
                        floor: Some(floor),
                        worked: 0,
                    },
                },
                Ahead::Obstacle => turn(self),
                // The ground that it saw is gone.
                Ahead::Nothing if worked > TUNNEL_WALK => State::Walk,
                Ahead::Nothing => {
                    let next = self.advance(feet, facing, STRIDE);
                    self.walkers[i].feet = next.unwrap_or(feet);
                    State::Tunnel {
                        floor: None,
                        worked,
                    }
                }
            };
        };
        if worked < TUNNEL_TICKS {
            return State::Tunnel {
                floor: Some(floor),
                worked,
            };
        }
        // Only what stops a walker counts, so it leaves a low step or a bridge behind the wall alone.
        // Walking turns it round at anything else.
        if !matches!(self.ahead(feet, facing, TUNNEL_LOOK), Ahead::Ground(_)) {
            return State::Walk;
        }
        // From its middle to where ground would stop those who follow it.
        let columns = match facing {
            Facing::Right => feet.x.floor() as i32..(feet.x + FRONT).ceil() as i32,
            Facing::Left => (feet.x - FRONT).floor() as i32..feet.x.ceil() as i32,
        };
        let rows = floor..floor + TUNNEL_HEIGHT;
        self.terrain.remove(columns, rows, &mut self.world);
        // On a higher step the top of the passage would shut it in.
        let highest = (floor + TUNNEL_HEIGHT) as f32 - HEIGHT;
        match self.advance(feet, facing, 1.0) {
            Some(place) if place.y <= highest => self.walkers[i].feet = place,
            _ => return turn(self),
        }
        State::Tunnel {
            floor: Some(floor),
            worked: 0,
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
