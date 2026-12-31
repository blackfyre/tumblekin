//! The rules and state of the game, advanced one tick at a time.
//!
//! [`Simulation::step`] is the only entry point that changes the state. The game, replays and
//! tests all use it. Lengths are in cells and y grows upwards. Nothing here reads the clock,
//! uses randomness or knows how the game is drawn.

mod catapult;
mod hash;
mod kernel;
mod level;
mod liquid;
mod occupancy;
mod pacer;
pub mod reference;
pub mod replay;
pub mod sandbox;
mod simulation;
mod supply;
mod terrain;
#[cfg(test)]
mod tests;
pub mod trial_soft_landing;
pub mod trial_swim;
pub mod trial_tunnel;
mod walker;

pub use catapult::Catapult;
pub use level::{CrateSpec, Level, lattice};
pub use liquid::Liquid;
pub use pacer::Pacer;
pub use rapier2d::prelude::{Pose, Vector};
pub use simulation::{
    Action, BrokenCrate, CLEAR_COUNTDOWN, Clearing, Crate, CrateKind, Loss, MAX_CRATES,
    MAX_PARTICLES, MAX_WALKERS, Part, Refusal, Report, Simulation, TICKS_PER_SECOND,
};
pub use supply::{Item, Offer, Supply};
pub use terrain::{Material, Terrain};
pub use walker::{Cause, Facing, SURVIVABLE_FALL, Skill, State, Walker};
