//! The catapult: an arm on a hinge that throws what touches it, and then winds itself again.

use crate::occupancy::{Cover, Occupancy};
use rapier2d::prelude::*;

/// From the hinge to the end of the arm.
pub const ARM_LENGTH: f32 = 72.0;
const ARM_HALF_THICKNESS: f32 = 2.0;
const LIP_HEIGHT: f32 = 3.0;
/// Middle of each lip, from the end of the arm. Walkers that stand between them slide less.
const LIPS: [f32; 2] = [1.0, 39.0];
/// Angle of the raised arm, in radians.
const RAISED: f32 = 0.85;
/// How the motor drives the arm. The speed is in radians per second.
struct Drive {
    speed: f32,
    damping: f32,
    force: f32,
}

/// Strong enough that the arm turns at the same speed whatever it carries. So every load flies
/// equally far. The speed sets how far.
const THROW: Drive = Drive {
    speed: -2.5,
    damping: 400.0,
    force: 1.0e10,
};
/// Weak enough that the arm does not crush what lies below it.
const RETURN: Drive = Drive {
    speed: 0.5,
    damping: 20.0,
    force: 6.0e7,
};
const TICKS_RAISED: u32 = 60;
const TICKS_WINDING: u32 = 60;
/// A walker this far from the middle of the arm's thickness cannot touch it.
const CLEAR: f32 = 12.0;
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
    /// Throwing or raised, for this many more ticks.
    Up(u32),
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
}

/// Centres, measured from the middle of the arm, and half extents of its three boxes.
pub(crate) fn boxes() -> [(Vector, Vector); 3] {
    let half = ARM_LENGTH / 2.0;
    let lip = |x: f32| {
        let y = ARM_HALF_THICKNESS + LIP_HEIGHT / 2.0;
        (Vector::new(x - half, y), Vector::new(1.0, LIP_HEIGHT / 2.0))
    };
    let beam = Vector::new(half, ARM_HALF_THICKNESS);
    [(Vector::ZERO, beam), lip(LIPS[0]), lip(LIPS[1])]
}

impl Catapult {
    pub(crate) fn new(
        pivot: (i32, i32),
        world: &mut PhysicsWorld,
        groups: InteractionGroups,
    ) -> Self {
        let hinge = Vector::new(pivot.0 as f32, pivot.1 as f32);
        let half = Vector::new(ARM_LENGTH / 2.0, 0.0);
        let base = world.insert_body(RigidBodyBuilder::fixed().translation(hinge));
        let arm = world.insert_body(RigidBodyBuilder::dynamic().translation(hinge - half));
        for (centre, size) in boxes() {
            let part = ColliderBuilder::cuboid(size.x, size.y)
                .translation(centre)
                .density(1.0)
                .friction(0.8)
                .collision_groups(groups);
            world.insert_collider(part, Some(arm));
        }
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
        }
    }

    pub fn is_ready(&self) -> bool {
        self.phase == Phase::Ready
    }

    pub fn pivot(&self) -> Vector {
        Vector::new(self.pivot.0 as f32, self.pivot.1 as f32)
    }

    /// How far it is wound, from 0 to 1: `catapult-tension` in the asset library.
    pub fn tension(&self) -> f32 {
        match self.phase {
            Phase::Ready => 1.0,
            Phase::Up(_) | Phase::Returning { .. } => 0.0,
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
        self.phase = Phase::Up(TICKS_RAISED);
        self.set_motor(THROW, world);
    }

    /// Runs once in each tick, after the bodies have moved.
    pub(crate) fn update(&mut self, world: &mut PhysicsWorld, occupancy: &mut Occupancy) {
        let at_rest = self.at_rest(world);
        self.phase = match self.phase {
            Phase::Ready => Phase::Ready,
            Phase::Up(1) => {
                self.set_motor(RETURN, world);
                Phase::Returning {
                    left: PATIENCE,
                    angle: self.angle(world),
                    doubled: 0,
                }
            }
            Phase::Up(left) => Phase::Up(left - 1),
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
            for (centre, half) in boxes() {
                let pose = Pose::from_translation(middle + centre);
                occupancy.add_box(&pose, half, Cover::Arm);
            }
        }
    }

    /// Whether a box reaches into the place of the resting arm.
    pub(crate) fn needs(&self, low: Vector, high: Vector) -> bool {
        let pivot = self.pivot();
        let top = pivot.y + ARM_HALF_THICKNESS + LIP_HEIGHT;
        low.x < pivot.x
            && high.x > pivot.x - ARM_LENGTH
            && low.y < top
            && high.y > pivot.y - ARM_HALF_THICKNESS
    }

    /// Whether the arm lets a walker with its middle here through, given whether it did so before.
    /// The arm is no obstacle from below. While it throws, it catches everybody that it meets.
    pub(crate) fn lets_through(&self, world: &PhysicsWorld, middle: Vector, before: bool) -> bool {
        let at = world.bodies[self.arm]
            .position()
            .inverse_transform_point(middle);
        let near = at.x.abs() <= ARM_LENGTH / 2.0 + CLEAR && at.y.abs() <= CLEAR;
        let throws = matches!(self.phase, Phase::Up(_));
        near && (before || at.y < 0.0 && !throws)
    }

    /// Whether a crate between these columns would be hit by the moving arm, or would stop it on
    /// its way back.
    pub(crate) fn sweeps(&self, left: f32, right: f32) -> bool {
        let pivot = self.pivot().x;
        self.is_away() && left < pivot && right > pivot - ARM_LENGTH
    }

    pub(crate) fn is_away(&self) -> bool {
        matches!(self.phase, Phase::Up(_) | Phase::Returning { .. })
    }

    /// Whether something has stopped the arm on its way back. True for one tick at a time.
    pub(crate) fn is_stopped(&self, world: &PhysicsWorld) -> bool {
        match self.phase {
            Phase::Returning { left: 0, angle, .. } => angle - self.angle(world) < PROGRESS,
            _ => false,
        }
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
    fn angle(&self, world: &PhysicsWorld) -> f32 {
        -world.bodies[self.arm].position().rotation.angle()
    }

    /// How far the arm is raised, from 0 to 1: `catapult-angle` in the asset library.
    pub(crate) fn raised(&self, world: &PhysicsWorld) -> f32 {
        (self.angle(world) / RAISED).clamp(0.0, 1.0)
    }

    /// The phase as numbers for the state hash.
    pub(crate) fn phase_code(&self) -> [u64; 2] {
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
            Phase::Up(left) => [1 << 32 | u64::from(left), 0],
            Phase::Winding(left) => [2 << 32 | u64::from(left), 0],
        }
    }
}
