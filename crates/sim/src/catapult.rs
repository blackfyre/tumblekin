//! The catapult: an arm on a hinge that throws what lies in its bucket, stops at a crossbar, and
//! then winds itself again. Rules and numbers: `launch-mechanics`.

use crate::occupancy::{Cover, Occupancy};
use crate::simulation::{ARM, CRATE, SUBSTEPS, WALKER, groups};
use rapier2d::prelude::*;

/// From the hinge to the end of the arm.
pub const ARM_LENGTH: f32 = 60.0;
const ARM_HALF_THICKNESS: f32 = 2.0;
/// Length of the bucket, which begins at the end of the arm, with a lip inside each end.
const BUCKET: f32 = 24.0;
const LIP_THICKNESS: f32 = 2.0;
/// Heights of the outer and the inner lip. The outer one carries the walkers round in the swing.
/// Both are there for bodies only. Walkers on their feet pass them.
const LIP_HEIGHTS: [f32; 2] = [8.0, 3.0];
/// Nothing is built and no crate is placed this close above the arm.
const ROOM_ABOVE: f32 = 3.0;
/// Walkers that stay in the bucket turn round this far from its outer and its inner end.
const TURN: [f32; 2] = [4.0, 3.0];
/// Length of the outer side of the bucket when it lies folded down before the end of the arm.
const FOLDED: f32 = LIP_HEIGHTS[0];
/// Where a walker in the bucket reaches up to, from the middle of the arm's thickness.
const HEADS: f32 = ARM_HALF_THICKNESS + crate::walker::HEIGHT;
/// Angle of the arm at the crossbar, in radians.
pub(crate) const RAISED: f32 = 1.15;
/// How the motor drives the arm. The speed is in radians per second.
struct Drive {
    speed: f32,
    damping: f32,
    force: f32,
}

/// Strong enough that the arm turns at the same speed whatever it carries. So every load flies
/// equally far. The speed is the highest of the swing, and sets how far.
const THROW: Drive = Drive {
    speed: -2.8,
    damping: 4000.0,
    force: 1.0e10,
};
/// Share of its full energy that the arm has when it starts. It gains most of the rest at the
/// beginning, as from twisted ropes.
const START: f32 = 0.3;
/// The arm has hit the crossbar when it is this close to it, in radians.
const HIT: f32 = 0.005;
/// The two bounces off the crossbar: how far back, in radians, and how many ticks.
const BOUNCES: [(f32, f32); 2] = [(0.12, 16.0), (0.036, 10.0)];
/// Holds the arm to the curve of the bounces.
const HOLD_STIFFNESS: f32 = 400_000.0;
const HOLD_DAMPING: f32 = 1300.0;
/// Weak enough that the arm does not crush what lies below it.
const RETURN: Drive = Drive {
    speed: 0.5,
    damping: 20.0,
    force: 6.0e7,
};
const TICKS_RAISED: u32 = 60;
const TICKS_WINDING: u32 = 60;
/// A walker this far from the middle of the arm's thickness cannot touch it, nor its lips.
const CLEAR: f32 = 16.0;
/// While liquid carries the arm, the winch doubles its strength up to this many times.
const DOUBLINGS: u32 = 5;
/// The returning arm has to come down by `PROGRESS`, in radians, in each `PATIENCE` ticks. On its
/// slowest way, through deep water, it does five times as much.
const PATIENCE: u32 = 60;
const PROGRESS: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Wound, with the arm at rest.
    Ready,
    /// Throwing or raised, for `left` more ticks. `struck` counts the substeps since the arm hit
    /// the crossbar.
    Up { left: u32, struck: u32 },
    Returning {
        /// Ticks until its progress is looked at again.
        left: u32,
        /// Its angle at the last look.
        angle: f32,
        /// How often the winch has doubled its strength.
        doubled: u32,
    },
    /// At rest and being wound, for this many more ticks.
    Winding(u32),
}

pub struct Catapult {
    pub(crate) arm: RigidBodyHandle,
    pivot: (i32, i32),
    joint: ImpulseJointHandle,
    phase: Phase,
    /// The outer lip. It touches nothing while the bucket is open.
    side: ColliderHandle,
    open: bool,
    /// The arm ignores the liquid until the next shot: see [`Self::pass_liquid`].
    passes_liquid: bool,
}

/// Centres, measured from the middle of the arm, and half extents of its three boxes: the beam, the
/// outer lip and the inner one.
pub(crate) fn boxes() -> [(Vector, Vector); 3] {
    let half = ARM_LENGTH / 2.0;
    let lip = |from_end: f32, height: f32| {
        let centre = Vector::new(from_end - half, ARM_HALF_THICKNESS + height / 2.0);
        (centre, Vector::new(LIP_THICKNESS / 2.0, height / 2.0))
    };
    [
        (Vector::ZERO, Vector::new(half, ARM_HALF_THICKNESS)),
        lip(LIP_THICKNESS / 2.0, LIP_HEIGHTS[0]),
        lip(BUCKET - LIP_THICKNESS / 2.0, LIP_HEIGHTS[1]),
    ]
}

/// Speed of the swing at this share of the way to the crossbar, as a share of the highest.
fn swing(part: f32) -> f32 {
    let rest = 1.0 - part.clamp(0.0, 1.0);
    (START + (1.0 - START) * (1.0 - rest * rest)).sqrt()
}

/// How far the arm is from the crossbar, so many ticks after it hit it.
fn bounce(ticks: f32) -> f32 {
    let mut since = ticks;
    for (height, long) in BOUNCES {
        if since < long {
            return height * 4.0 * since * (long - since) / (long * long);
        }
        since -= long;
    }
    0.0
}

impl Catapult {
    pub(crate) fn new(pivot: (i32, i32), world: &mut PhysicsWorld) -> Self {
        let hinge = Vector::new(pivot.0 as f32, pivot.1 as f32);
        let half = Vector::new(ARM_LENGTH / 2.0, 0.0);
        let base = world.insert_body(RigidBodyBuilder::fixed().translation(hinge));
        let arm = world.insert_body(RigidBodyBuilder::dynamic().translation(hinge - half));
        let [_, side, _] = boxes().map(|(centre, size)| {
            let part = ColliderBuilder::cuboid(size.x, size.y)
                .translation(centre)
                .density(1.0)
                .friction(0.8)
                .collision_groups(groups(ARM, CRATE | WALKER));
            world.insert_collider(part, Some(arm))
        });
        let joint = RevoluteJointBuilder::new()
            .local_anchor1(Vector::ZERO)
            .local_anchor2(half)
            .limits([-RAISED, 0.0])
            .motor_velocity(RETURN.speed, RETURN.damping)
            .motor_max_force(RETURN.force);
        Self {
            arm,
            pivot,
            joint: world.insert_impulse_joint(base, arm, joint),
            phase: Phase::Ready,
            side,
            open: false,
            passes_liquid: false,
        }
    }

    /// Whether it can fire now, also with an open bucket: the shot closes it.
    pub fn is_ready(&self) -> bool {
        self.phase == Phase::Ready
    }

    /// The column in the middle of the outer side of its bucket.
    pub(crate) fn outer_side(&self) -> f32 {
        self.pivot().x - ARM_LENGTH + LIP_THICKNESS / 2.0
    }

    /// Whether the outer side of its bucket is folded down, so that walkers can walk out.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the bucket, or closes it. Returns false while the arm is away.
    ///
    /// The side keeps its mass, so the arm turns as if nothing had happened. When it closes, it
    /// pushes away what lies in its place: the player has no tool that removes a crate.
    pub(crate) fn turn_side(&mut self, world: &mut PhysicsWorld) -> bool {
        if self.is_away() {
            return false;
        }
        // What sleeps there has to notice that the side is gone, or that it is back.
        let place = world.colliders[self.side].compute_aabb().loosened(1.0);
        let there: Vec<RigidBodyHandle> = world
            .colliders
            .iter()
            .filter(|(_, other)| other.compute_aabb().intersects(&place))
            .filter_map(|(_, other)| other.parent())
            .filter(|body| *body != self.arm && world.bodies[*body].is_dynamic())
            .collect();
        for body in there {
            world.bodies[body].wake_up(true);
        }
        self.open = !self.open;
        world.colliders[self.side].set_collision_groups(if self.open {
            groups(Group::NONE, Group::NONE)
        } else {
            groups(ARM, CRATE | WALKER)
        });
        true
    }

    /// Whether a point is on the bucket, up to the heads of the walkers in it, or on its folded
    /// side. For the player's aim only.
    pub(crate) fn is_on_bucket(&self, world: &PhysicsWorld, point: Vector) -> bool {
        let arm = world.bodies[self.arm].position();
        let at = arm.inverse_transform_point(point) + Vector::new(ARM_LENGTH / 2.0, 0.0);
        let bucket =
            (0.0..=BUCKET).contains(&at.x) && (-ARM_HALF_THICKNESS..=HEADS).contains(&at.y);
        let side =
            self.open && (-FOLDED..0.0).contains(&at.x) && at.y.abs() <= 2.0 * ARM_HALF_THICKNESS;
        bucket || side
    }

    pub fn pivot(&self) -> Vector {
        Vector::new(self.pivot.0 as f32, self.pivot.1 as f32)
    }

    /// How far it is wound, from 0 to 1: `catapult-tension` in the asset library.
    pub fn tension(&self) -> f32 {
        match self.phase {
            Phase::Ready => 1.0,
            Phase::Up { .. } | Phase::Returning { .. } => 0.0,
            Phase::Winding(left) => 1.0 - left as f32 / TICKS_WINDING as f32,
        }
    }

    /// Whether the arm lies level, so that walkers can stand on it.
    fn at_rest(&self, world: &PhysicsWorld) -> bool {
        // The sine of the angle. 0.01 moves the end of the arm by less than one cell.
        world.bodies[self.arm].position().rotation.im.abs() < 0.01
    }

    fn set_motor(&self, drive: Drive, world: &mut PhysicsWorld) {
        if let Some(joint) = world.impulse_joints.get_mut(self.joint, true) {
            joint
                .data
                .set_motor_velocity(JointAxis::AngX, drive.speed, drive.damping)
                .set_motor_max_force(JointAxis::AngX, drive.force);
        }
    }

    pub(crate) fn fire(&mut self, world: &mut PhysicsWorld) {
        self.passes_liquid = false;
        self.phase = Phase::Up {
            left: TICKS_RAISED,
            struck: 0,
        };
        self.drive(world);
    }

    /// Turns the arm while it throws, and lets it bounce off the crossbar. Runs before each
    /// substep, so that the way of the arm depends on nothing but its angle and the time.
    pub(crate) fn drive(&mut self, world: &mut PhysicsWorld) {
        let angle = self.angle(world);
        let Phase::Up { struck, .. } = &mut self.phase else {
            return;
        };
        if *struck == 0 && angle < RAISED - HIT {
            let speed = THROW.speed * swing(angle / RAISED);
            self.set_motor(Drive { speed, ..THROW }, world);
            return;
        }
        *struck += 1;
        let target = RAISED - bounce(*struck as f32 / SUBSTEPS as f32);
        if let Some(joint) = world.impulse_joints.get_mut(self.joint, true) {
            joint
                .data
                .set_motor(JointAxis::AngX, -target, 0.0, HOLD_STIFFNESS, HOLD_DAMPING)
                .set_motor_max_force(JointAxis::AngX, THROW.force);
        }
    }

    /// Runs once in each tick, after the bodies have moved.
    pub(crate) fn update(&mut self, world: &mut PhysicsWorld, occupancy: &mut Occupancy) {
        let at_rest = self.at_rest(world);
        self.phase = match self.phase {
            Phase::Ready => Phase::Ready,
            Phase::Up { left: 1, .. } => {
                self.set_motor(RETURN, world);
                Phase::Returning {
                    left: PATIENCE,
                    angle: self.angle(world),
                    doubled: 0,
                }
            }
            Phase::Up { left, struck } => Phase::Up {
                left: left - 1,
                struck,
            },
            Phase::Returning { .. } if at_rest => Phase::Winding(TICKS_WINDING),
            Phase::Returning {
                left: 0, doubled, ..
            } => Phase::Returning {
                left: PATIENCE,
                angle: self.angle(world),
                doubled,
            },
            Phase::Returning {
                left,
                angle,
                doubled,
            } => Phase::Returning {
                left: left - 1,
                angle,
                doubled,
            },
            Phase::Winding(1) => Phase::Ready,
            Phase::Winding(left) => Phase::Winding(left - 1),
        };
        if at_rest {
            let middle = self.pivot() - Vector::new(ARM_LENGTH / 2.0, 0.0);
            let [beam, side, inner] = boxes();
            let side = (!self.open).then_some(side);
            for (centre, half) in [Some(beam), side, Some(inner)].into_iter().flatten() {
                let pose = Pose::from_translation(middle + centre);
                occupancy.add_box(&pose, half, Cover::Arm);
            }
        }
    }

    /// Whether a box reaches into the place of the resting arm, with the bucket closed. An open one
    /// has to find that place free when it closes.
    pub(crate) fn needs(&self, low: Vector, high: Vector) -> bool {
        let middle = self.pivot() - Vector::new(ARM_LENGTH / 2.0, 0.0);
        let [(beam, half), lips @ ..] = boxes();
        let above = Vector::new(0.0, ROOM_ABOVE);
        let reaches = |bottom: Vector, top: Vector| {
            low.x < top.x && high.x > bottom.x && low.y < top.y && high.y > bottom.y
        };
        reaches(middle + beam - half, middle + beam + half + above)
            || lips
                .iter()
                .any(|(centre, half)| reaches(middle + *centre - *half, middle + *centre + *half))
    }

    /// Whether the bucket keeps a walker from this step: whoever is in it stays in it until the
    /// catapult throws it. It keeps nobody while the arm is away. An open one keeps them only from
    /// its inner end, so they turn there and walk out at the outer one.
    ///
    /// `can_fire` states whether the player has a shot left in this level, now or later. Without one
    /// it keeps nobody: see "Nobody stays for good" in `launch-mechanics`.
    pub(crate) fn keeps(&self, feet: Vector, to: Vector, can_fire: bool) -> bool {
        let outer = -ARM_LENGTH + TURN[0];
        let inner = -ARM_LENGTH + BUCKET - TURN[1];
        let (from, to) = (feet - self.pivot(), to - self.pivot());
        let on_floor = (from.y - ARM_HALF_THICKNESS).abs() < 1.0;
        let inside = from.x > outer && from.x < inner;
        can_fire
            && !self.is_away()
            && on_floor
            && inside
            && (to.x <= outer && !self.open || to.x >= inner)
    }

    /// Whether the arm lets a walker with its middle here through, given whether it did so before.
    /// The arm is no obstacle from below. While it throws, it catches everybody that it meets.
    pub(crate) fn lets_through(&self, world: &PhysicsWorld, middle: Vector, before: bool) -> bool {
        let at = world.bodies[self.arm]
            .position()
            .inverse_transform_point(middle);
        let near = at.x.abs() <= ARM_LENGTH / 2.0 + CLEAR && at.y.abs() <= CLEAR;
        let throws = matches!(self.phase, Phase::Up { .. });
        near && (before || at.y < 0.0 && !throws)
    }

    /// Whether a crate between these columns would be hit by the moving arm, or would stop it on
    /// its way back.
    pub(crate) fn sweeps(&self, left: f32, right: f32) -> bool {
        let pivot = self.pivot().x;
        self.is_away() && left < pivot && right > pivot - ARM_LENGTH
    }

    /// Whether the arm is raised or on its way back.
    pub fn is_away(&self) -> bool {
        matches!(self.phase, Phase::Up { .. } | Phase::Returning { .. })
    }

    /// Whether something has stopped the arm on its way back. True for one tick at a time.
    pub(crate) fn is_stopped(&self, world: &PhysicsWorld) -> bool {
        match self.phase {
            Phase::Returning { left: 0, angle, .. } => angle - self.angle(world) < PROGRESS,
            _ => false,
        }
    }

    /// Whether the arm ignores the liquid: see [`Self::pass_liquid`].
    pub(crate) fn passes_liquid(&self) -> bool {
        self.passes_liquid
    }

    /// Lets the arm ignore the liquid until the next shot. For liquid that is shut in below it, by a
    /// step of a bridge for example: it cannot give way, however hard the winch pulls. If it acted on
    /// the arm again before the shot, it would lift it, and walkers would walk past the bank below it.
    pub(crate) fn pass_liquid(&mut self) {
        self.passes_liquid = true;
    }

    #[cfg(test)]
    pub(crate) fn set_passes_liquid(&mut self, passes: bool) {
        self.passes_liquid = passes;
    }

    /// Lets the winch pull twice as hard. Returns false when it cannot.
    pub(crate) fn pull_harder(&mut self, world: &mut PhysicsWorld) -> bool {
        let Phase::Returning { doubled, .. } = &mut self.phase else {
            return false;
        };
        if *doubled == DOUBLINGS {
            return false;
        }
        *doubled += 1;
        let times = (1 << *doubled) as f32;
        self.set_motor(
            Drive {
                speed: RETURN.speed,
                damping: RETURN.damping * times,
                force: RETURN.force * times,
            },
            world,
        );
        true
    }

    /// How far the arm is raised, in radians.
    pub(crate) fn angle(&self, world: &PhysicsWorld) -> f32 {
        -world.bodies[self.arm].position().rotation.angle()
    }

    /// How far the arm is raised, from 0 to 1: `catapult-angle` in the asset library.
    pub(crate) fn raised(&self, world: &PhysicsWorld) -> f32 {
        (self.angle(world) / RAISED).clamp(0.0, 1.0)
    }

    /// The count of the bounce, for tests that change it.
    #[cfg(test)]
    pub(crate) fn struck(&mut self) -> &mut u32 {
        match &mut self.phase {
            Phase::Up { struck, .. } => struck,
            phase => panic!("no throw: {phase:?}"),
        }
    }

    /// The phase, and whether the bucket is open, as numbers for the state hash.
    pub(crate) fn state_code(&self) -> [u64; 2] {
        let [phase, more] = self.phase_code();
        let sides = u64::from(self.passes_liquid) << 41 | u64::from(self.open) << 40;
        [sides | phase, more]
    }

    fn phase_code(&self) -> [u64; 2] {
        match self.phase {
            Phase::Ready => [0, 0],
            Phase::Returning {
                left,
                angle,
                doubled,
            } => {
                let counts = u64::from(doubled) << 16 | u64::from(left);
                [3 << 32 | counts, u64::from(angle.to_bits())]
            }
            Phase::Up { left, struck } => [1 << 32 | u64::from(left), u64::from(struck)],
            Phase::Winding(left) => [2 << 32 | u64::from(left), 0],
        }
    }
}
