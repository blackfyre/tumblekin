//! Tests of the specifications in `openspec/specs/` and of the change `add-sandbox-level`.
//! Each test names its scenario.

mod bucket;
mod catapult;
mod clear;
mod crates;
mod liquid;
mod load;
mod parts;
mod replay;
mod sandbox;
mod skills;
mod soft_landing;
mod supply;
mod swim;
mod terrain;
mod tunnel;
mod walkers;

use crate::level::{Level, lattice};
use crate::simulation::{Action, Report, Simulation};
use crate::terrain::Material::{Earth, Rock};
use crate::walker::{State, Walker};
use rapier2d::prelude::*;

const THREADS: usize = 4;

const POOL_LEFT: usize = 60;
const POOL_WIDTH: usize = 200;
const POOL_FLOOR: usize = 40;
const POOL_DEPTH: usize = 100;
const LEFT: f32 = POOL_LEFT as f32;
const RIGHT: f32 = (POOL_LEFT + POOL_WIDTH) as f32;
const FLOOR: f32 = POOL_FLOOR as f32;

/// A pool 200 cells wide and 100 deep with 5,000 particles, between walls of this thickness.
fn pool_level(wall: usize) -> Level {
    let (left, right) = (POOL_LEFT, POOL_LEFT + POOL_WIDTH);
    let mut level = Level::empty("pool", 448, 384);
    level.ground = vec![
        (
            left - wall..right + wall,
            POOL_FLOOR - wall..POOL_FLOOR,
            Earth,
        ),
        (left - wall..left, POOL_FLOOR..320, Earth),
        (right..right + wall, POOL_FLOOR..320, Earth),
        (0..448, 0..8, Rock),
    ];
    level.liquid = lattice(Vector::new(LEFT, FLOOR), POOL_WIDTH / 2, POOL_DEPTH / 2);
    level
}

fn pool(wall: usize) -> Simulation {
    Simulation::new(&pool_level(wall), 0, THREADS)
}

/// Flat ground of this height.
fn flat(width: usize, height: usize, top: usize) -> Level {
    let mut level = Level::empty("flat", width, height);
    level.ground = vec![(0..width, 0..top, Earth)];
    level
}

/// Walkers spread over the floor of the bucket, where they stay, and moved by this share of the
/// distance between two of them.
fn in_bucket(hinge: (i32, i32), count: usize, shift: f32) -> Vec<Vector> {
    let end = hinge.0 as f32 - crate::catapult::ARM_LENGTH;
    let at = |k: usize| 4.1 + 16.8 * (k as f32 + shift) / count as f32;
    (0..count)
        .map(|k| Vector::new(end + at(k), hinge.1 as f32 + 2.0))
        .collect()
}

fn start(level: &Level) -> Simulation {
    Simulation::new(level, 0, 1)
}

/// Advances without actions, and checks after every tick that no walker is missing.
fn run(sim: &mut Simulation, ticks: u32) -> Vec<Report> {
    (0..ticks).map(|_| step(sim, &[])).collect()
}

fn step(sim: &mut Simulation, actions: &[Action]) -> Report {
    let report = sim.step(actions);
    let active = sim.walkers().len() as u32;
    assert_eq!(sim.spawned(), active + sim.rescued() + sim.lost());
    report
}

/// Applies one action, which must not be refused.
fn act(sim: &mut Simulation, action: Action) {
    assert_eq!(step(sim, &[action]).refused, vec![], "{action:?}");
}

fn walker(sim: &Simulation, id: u32) -> &Walker {
    let found = sim.walkers().iter().find(|walker| walker.id == id);
    found.unwrap_or_else(|| panic!("walker {id} is not active"))
}

fn is_body(walker: &Walker) -> bool {
    matches!(walker.state, State::Body { .. })
}

fn crate_middle(sim: &Simulation, index: usize) -> Vector {
    sim.crate_pose(&sim.crates()[index]).translation
}

/// Height of a crate's lowest corner above the pool's floor.
fn crate_gap(sim: &Simulation, index: usize) -> f32 {
    let item = &sim.crates()[index];
    let pose = sim.crate_pose(item);
    let turn = pose.rotation;
    pose.translation.y - item.half * (turn.re.abs() + turn.im.abs()) - FLOOR
}

/// Average depth of the pool, from the highest particle in columns 4 cells wide. Columns near
/// the crate with number `skip` are left out.
fn depth(sim: &Simulation, skip: Option<usize>) -> f32 {
    const COLUMN: usize = 4;
    let skip = skip.map(|index| {
        let item = &sim.crates()[index];
        let pose = sim.crate_pose(item);
        let turn = pose.rotation;
        let reach = item.half * (turn.re.abs() + turn.im.abs()) + 4.0;
        (pose.translation.x - reach, pose.translation.x + reach)
    });
    let mut tops = [FLOOR; POOL_WIDTH / COLUMN];
    for p in sim.liquid().positions() {
        let column = ((p.x - LEFT) / COLUMN as f32).floor();
        if column >= 0.0 && (column as usize) < tops.len() {
            let top = &mut tops[column as usize];
            *top = top.max(p.y + 1.0);
        }
    }
    let kept = tops.iter().enumerate().filter(|(column, _)| {
        let left = (POOL_LEFT + column * COLUMN) as f32;
        skip.is_none_or(|(a, b)| left + COLUMN as f32 <= a || left >= b)
    });
    let (sum, count) = kept.fold((0.0, 0), |(sum, n), (_, top)| (sum + top, n + 1));
    sum / count as f32 - FLOOR
}

/// Share of a crate's area below the horizontal line at `level`.
fn submerged_share(sim: &Simulation, index: usize, level: f32) -> f32 {
    const N: i32 = 40;
    let item = &sim.crates()[index];
    let pose = sim.crate_pose(item);
    let at = |i: i32| ((i as f32 + 0.5) / N as f32 * 2.0 - 1.0) * item.half;
    let points = (0..N * N).map(|i| pose.transform_point(Vector::new(at(i % N), at(i / N))));
    points.filter(|p| p.y < level).count() as f32 / (N * N) as f32
}
