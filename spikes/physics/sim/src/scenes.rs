//! The reference scene (F1, F2, F3) and the small scenes for the physical gates.

use crate::simulation::{Action, Script, Simulation};
use rapier2d::prelude::Vector;

/// Particles on a square lattice with one particle per 4 cells², filling a box from its corner.
pub fn block(corner: Vector, columns: usize, rows: usize) -> Vec<Vector> {
    let at = |i: usize, spacing: f32| 1.0 + spacing * i as f32;
    (0..rows)
        .flat_map(|y| (0..columns).map(move |x| corner + Vector::new(at(x, 2.0), at(y, 2.0))))
        .collect()
}

pub const POOL_LEFT: usize = 60;
pub const POOL_WIDTH: usize = 200;
pub const POOL_FLOOR: usize = 40;
pub const POOL_DEPTH: usize = 100;

/// A pool 200 cells wide and 100 deep with 5,000 particles, between walls of the given thickness.
pub fn pool(wall: usize, threads: usize) -> Simulation {
    let corner = Vector::new(POOL_LEFT as f32, POOL_FLOOR as f32);
    let particles = block(corner, POOL_WIDTH / 2, POOL_DEPTH / 2);
    Simulation::new(448, 384, threads, particles, |terrain| {
        let (left, right) = (POOL_LEFT, POOL_LEFT + POOL_WIDTH);
        terrain.fill(left - wall..right + wall, POOL_FLOOR - wall..POOL_FLOOR);
        terrain.fill(left - wall..left, POOL_FLOOR..320);
        terrain.fill(right..right + wall, POOL_FLOOR..320);
        terrain.fill(0..448, 0..8);
    })
}

/// The scene that gates F1, F2 and F3 run, and the actions of its 3,600 ticks.
pub fn reference(threads: usize) -> (Simulation, Script) {
    // A pool behind a breakable dam on the left, a plain in the middle, a plateau with the
    // catapult on the right.
    let particles = block(Vector::new(100.0, 64.0), 100, 50);
    let mut sim = Simulation::new(1024, 512, threads, particles, |t| {
        t.fill(0..1024, 0..64);
        t.fill(0..16, 64..512);
        t.fill(1008..1024, 64..512);
        t.fill(0..1024, 508..512); // lid, so that splashes stay and the load remains 5,000 particles
        t.fill(16..100, 64..200); // bank that holds the pool on the left
        t.fill(300..316, 64..200); // dam
        t.fill(420..470, 64..84); // blocks on the plain
        t.fill(540..560, 64..100);
        t.fill(680..1008, 64..120); // plateau
    });
    sim.add_catapult(Vector::new(800.0, 128.0));
    let plateau = (0..60).map(|i| Vector::new(830.0 + 2.9 * i as f32, 120.0));
    let bank = (0..20).map(|i| Vector::new(24.0 + 3.5 * i as f32, 200.0));
    let plain = (0..20).map(|i| Vector::new(580.0 + 4.0 * i as f32, 64.0));
    sim.add_walkers(plateau.chain(bank).chain(plain));

    let mut script = Script::new();
    for i in 0..30u32 {
        // Half of the crates fall into the pool, half are stacked on the plain.
        let k = (i / 2) as f32;
        let centre = if i % 2 == 0 {
            Vector::new(110.0 + 12.7 * k, 190.0 + 16.0 * (i % 4) as f32)
        } else {
            Vector::new(335.0 + 14.0 * (k % 5.0), 71.0 + 13.0 * (k / 5.0).floor())
        };
        let density = [0.3, 0.5, 0.8, 1.2, 2.0][i as usize % 5];
        script.push((
            0,
            Action::Crate {
                centre,
                size: 12.0,
                density,
            },
        ));
    }
    for i in 0..6u32 {
        script.push((60 + 600 * i, Action::Load { count: 10 }));
        script.push((120 + 600 * i, Action::Fire));
    }
    // One circle every 5 seconds. The third breaches the pool.
    let circles = [
        (440.0, 84.0),
        (900.0, 120.0),
        (308.0, 90.0),
        (550.0, 90.0),
        (350.0, 60.0),
        (700.0, 110.0),
        (60.0, 200.0),
        (600.0, 60.0),
        (960.0, 100.0),
        (460.0, 50.0),
        (308.0, 170.0),
        (500.0, 60.0),
    ];
    for (i, (x, y)) in circles.into_iter().enumerate() {
        let action = Action::Carve {
            centre: Vector::new(x, y),
            radius: 32.0,
        };
        script.push((299 + 300 * i as u32, action));
    }
    script.sort_by_key(|(tick, _)| *tick);
    (sim, script)
}

/// The actions of one tick.
pub fn actions_at(script: &Script, tick: u32) -> Vec<Action> {
    script
        .iter()
        .filter(|(t, _)| *t == tick)
        .map(|(_, action)| *action)
        .collect()
}
