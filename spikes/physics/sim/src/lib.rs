//! Simulation core of the physics feasibility spike. Never shipped.
//!
//! Lengths are in terrain cells, with 16 cells per simulated metre. Nothing here reads a clock,
//! draws random numbers, or knows about the engine that displays it.

pub mod gates;
pub mod kernel;
pub mod liquid;
pub mod pacer;
pub mod scenes;
pub mod simulation;
pub mod terrain;

pub use rapier2d::prelude::{RigidBodyHandle, Vector};
pub use simulation::{Action, Simulation};
