//! What a level contains when it starts.

use crate::supply::Supply;
use crate::terrain::Material;
use crate::{reference, sandbox, trial_soft_landing, trial_swim, trial_tunnel};
use rapier2d::prelude::Vector;
use std::ops::Range;

/// A square crate as a level places it.
#[derive(Clone, Debug)]
pub struct CrateSpec {
    pub centre: Vector,
    pub size: f32,
    /// Relative to the liquid's density. `openspec/specs/liquid-dynamics/` names the pairs of
    /// size and density that behave as their density suggests.
    pub density: f32,
}

/// A level at its start. Recordings refer to it by name.
#[derive(Clone, Debug)]
pub struct Level {
    pub name: &'static str,
    pub width: usize,
    pub height: usize,
    /// Rectangles of ground. A later one replaces an earlier one.
    pub ground: Vec<(Range<usize>, Range<usize>, Material)>,
    pub liquid: Vec<Vector>,
    pub crates: Vec<CrateSpec>,
    /// Feet of the walkers that are there from the start.
    pub walkers: Vec<Vector>,
    /// Feet of a walker that has just been spawned.
    pub hatch: Option<Vector>,
    /// Bottom centre of the exit.
    pub exit: Option<Vector>,
    /// The hinge of the catapult's arm. At rest the arm lies level, to the left of it.
    pub catapult: Option<(i32, i32)>,
    /// What the player can use, and how often.
    pub supply: Supply,
}

impl Level {
    /// A level without anything in it. Every skill and tool is offered without a limit.
    pub fn empty(name: &'static str, width: usize, height: usize) -> Self {
        Self {
            name,
            width,
            height,
            ground: vec![],
            liquid: vec![],
            crates: vec![],
            walkers: vec![],
            hatch: None,
            exit: None,
            catapult: None,
            supply: Supply::unlimited(),
        }
    }

    /// The first playable level.
    pub fn sandbox() -> Self {
        sandbox::level()
    }

    /// The level that a recording names.
    pub fn find(name: &str) -> Option<Self> {
        match name {
            sandbox::NAME => Some(sandbox::level()),
            trial_swim::NAME => Some(trial_swim::level()),
            trial_soft_landing::NAME => Some(trial_soft_landing::level()),
            trial_tunnel::NAME => Some(trial_tunnel::level()),
            reference::NAME => Some(reference::level()),
            _ => None,
        }
    }
}

/// Particles on a square lattice that fills a box from its lower left corner.
pub fn lattice(corner: Vector, columns: usize, rows: usize) -> Vec<Vector> {
    let at = |i: usize| 1.0 + 2.0 * i as f32;
    (0..rows)
        .flat_map(|y| (0..columns).map(move |x| corner + Vector::new(at(x), at(y))))
        .collect()
}
