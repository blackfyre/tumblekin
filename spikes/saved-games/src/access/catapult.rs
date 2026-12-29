use super::*;
use crate::save::{Bits, Motion, SavedCatapult, SavedPhase};

impl Catapult {
    pub fn saved(&self, world: &PhysicsWorld) -> SavedCatapult {
        let motor = world
            .impulse_joints
            .get(self.joint)
            .map_or([0.0; 3], |joint| {
                let motor = &joint.data.motors[JointAxis::AngX as usize];
                [motor.target_vel, motor.damping, motor.max_force]
            });
        SavedCatapult {
            pivot: self.pivot,
            phase: match self.phase {
                Phase::Ready => SavedPhase::Ready,
                Phase::Up(left) => SavedPhase::Up { left },
                Phase::Returning {
                    left,
                    angle,
                    doubled,
                } => SavedPhase::Returning {
                    left,
                    angle: Bits(angle),
                    doubled,
                },
                Phase::Winding(left) => SavedPhase::Winding { left },
            },
            arm: Motion::of(&world.bodies[self.arm]),
            motor: motor.map(Bits),
        }
    }

    pub fn restore(&mut self, saved: &SavedCatapult, world: &mut PhysicsWorld) {
        self.phase = match saved.phase {
            SavedPhase::Ready => Phase::Ready,
            SavedPhase::Up { left } => Phase::Up(left),
            SavedPhase::Returning {
                left,
                angle,
                doubled,
            } => Phase::Returning {
                left,
                angle: angle.0,
                doubled,
            },
            SavedPhase::Winding { left } => Phase::Winding(left),
        };
        saved.arm.give_to(&mut world.bodies[self.arm]);
        let [speed, damping, force] = saved.motor.map(|bits| bits.0);
        let drive = Drive {
            speed,
            damping,
            force,
        };
        self.set_motor(drive, world);
    }

    /// The part of `update` that covers cells.
    pub fn cover(&self, world: &PhysicsWorld, occupancy: &mut Occupancy) {
        if self.at_rest(world) {
            let middle = self.pivot() - Vector::new(ARM_LENGTH / 2.0, 0.0);
            for (centre, half) in boxes() {
                let pose = Pose::from_translation(middle + centre);
                occupancy.add_box(&pose, half, Cover::Arm);
            }
        }
    }

    pub fn handles(&self) -> (RigidBodyHandle, ImpulseJointHandle) {
        (self.arm, self.joint)
    }

    pub fn set_handles(&mut self, (arm, joint): (RigidBodyHandle, ImpulseJointHandle)) {
        self.arm = arm;
        self.joint = joint;
    }

    pub fn phase_name(&self) -> &'static str {
        match self.phase {
            Phase::Ready => "ready",
            Phase::Up(_) => "up",
            Phase::Returning { .. } => "returning",
            Phase::Winding(_) => "winding",
        }
    }
}
