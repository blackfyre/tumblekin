//! Measurements for the physical gates. The tests and the `gates` program use the same ones.

use crate::scenes::{self, POOL_DEPTH, POOL_FLOOR, POOL_LEFT, POOL_WIDTH};
use crate::simulation::{Action, Simulation, Walker};
use rapier2d::prelude::Vector;

/// One measured value and whether it meets its limit from the specification.
pub struct Check {
    pub name: &'static str,
    pub value: String,
    pub limit: &'static str,
    pub pass: bool,
}

fn check(name: &'static str, value: impl ToString, limit: &'static str, pass: bool) -> Check {
    Check {
        name,
        value: value.to_string(),
        limit,
        pass,
    }
}

/// Average liquid level above the pool floor, from the highest particle in columns 4 cells wide.
///
/// Columns that overlap `skip` are left out, so that a floating body does not distort the level.
pub fn level(sim: &Simulation, skip: Option<(f32, f32)>) -> f32 {
    const COLUMN: usize = 4;
    let mut tops = [POOL_FLOOR as f32; POOL_WIDTH / COLUMN];
    for p in &sim.liquid.positions {
        let column = ((p.x - POOL_LEFT as f32) / COLUMN as f32).floor();
        if column >= 0.0 && (column as usize) < tops.len() {
            let top = &mut tops[column as usize];
            *top = top.max(p.y + 1.0);
        }
    }
    let kept: Vec<f32> = tops
        .iter()
        .enumerate()
        .filter(|(c, _)| {
            let left = (POOL_LEFT + c * COLUMN) as f32;
            skip.is_none_or(|(a, b)| left + COLUMN as f32 <= a || left >= b)
        })
        .map(|(_, top)| *top)
        .collect();
    kept.iter().sum::<f32>() / kept.len() as f32 - POOL_FLOOR as f32
}

pub fn run(sim: &mut Simulation, ticks: u32) {
    for _ in 0..ticks {
        sim.step(&[]);
    }
}

/// Depth of the undisturbed pool, averaged over one second after settling for `ticks`.
pub fn resting_depth(sim: &mut Simulation, ticks: u32) -> f32 {
    run(sim, ticks);
    average(sim, 60, |sim| level(sim, None))
}

pub fn average(sim: &mut Simulation, ticks: u32, value: impl Fn(&Simulation) -> f32) -> f32 {
    let mut sum = 0.0;
    for _ in 0..ticks {
        sim.step(&[]);
        sum += value(sim);
    }
    sum / ticks as f32
}

/// Share of a crate's area that lies below the horizontal line at `level`.
pub fn submerged_share(sim: &Simulation, index: usize, level: f32) -> f32 {
    let item = &sim.crates[index];
    let pose = sim.world.bodies[item.body].position();
    const N: i32 = 40;
    let mut below = 0;
    for a in 0..N {
        for b in 0..N {
            let unit = |i: i32| ((i as f32 + 0.5) / N as f32 * 2.0 - 1.0) * item.half;
            let p = pose.transform_point(Vector::new(unit(a), unit(b)));
            below += i32::from(p.y < level);
        }
    }
    below as f32 / (N * N) as f32
}

/// Horizontal extent of a crate with a margin for the bulge of liquid beside it.
pub fn extent(sim: &Simulation, index: usize) -> (f32, f32) {
    let item = &sim.crates[index];
    let pose = sim.world.bodies[item.body].position();
    let reach = item.half * (pose.rotation.re.abs() + pose.rotation.im.abs()) + 4.0;
    (pose.translation.x - reach, pose.translation.x + reach)
}

fn body_position(sim: &Simulation, index: usize) -> Vector {
    sim.world.bodies[sim.crates[index].body].translation()
}

/// F4 and F5: a 40 × 40 crate at half the liquid's density, 10 to 15 seconds after release.
pub fn floating(threads: usize) -> (Vec<Check>, Vec<Check>) {
    let mut sim = scenes::pool(16, threads);
    let before = resting_depth(&mut sim, 600);
    sim.add_crate(
        Vector::new(160.0, POOL_FLOOR as f32 + before + 20.0),
        40.0,
        0.5,
    );
    run(&mut sim, 600);
    let (mut after, mut share) = (0.0, 0.0);
    for _ in 0..300 {
        sim.step(&[]);
        let depth = level(&sim, Some(extent(&sim, 0)));
        after += depth / 300.0;
        share += submerged_share(&sim, 0, POOL_FLOOR as f32 + depth) / 300.0;
    }
    let rise = after - before;
    let f4 = check(
        "light crate: submerged share",
        format!("{share:.3}"),
        "0.40 to 0.60",
        (0.4..=0.6).contains(&share),
    );
    let f5 = check(
        "floating crate: level rise",
        format!("{rise:.2} cells ({before:.2} to {after:.2})"),
        "3 to 5 cells",
        (3.0..=5.0).contains(&rise),
    );
    (vec![f4], vec![f5])
}

/// F4: a crate denser than the liquid reaches the floor and stays there.
pub fn sinking(size: f32, density: f32, threads: usize) -> Check {
    let mut sim = scenes::pool(16, threads);
    let depth = resting_depth(&mut sim, 300);
    let half = size / 2.0;
    sim.add_crate(
        Vector::new(160.0, POOL_FLOOR as f32 + depth + half),
        size,
        density,
    );
    // At rest on the floor: slow for a whole second, with its lowest corner at most one particle
    // diameter (2 cells) above the floor, because a film of liquid can stay trapped below it.
    let mut calm = 0;
    let mut rested = None;
    let mut gap = 0.0;
    for tick in 1..=600 {
        sim.step(&[]);
        let body = &sim.world.bodies[sim.crates[0].body];
        let turn = body.position().rotation;
        let low = body.translation().y - half * (turn.re.abs() + turn.im.abs());
        gap = low - POOL_FLOOR as f32;
        let still = gap <= 2.0 && body.linvel().length() < 2.0;
        calm = if still { calm + 1 } else { 0 };
        if calm == 60 && rested.is_none() {
            rested = Some(tick);
        }
    }
    check(
        if size < 20.0 {
            "small heavy crate: rests on the floor"
        } else {
            "heavy crate: rests on the floor"
        },
        match rested {
            Some(t) => format!("after {:.1} s, {gap:.2} cells above it", t as f32 / 60.0),
            None => format!("never, {gap:.2} cells above it after 10 s"),
        },
        "within 10 s and still there at 10 s, gap at most 2 cells",
        rested.is_some() && calm >= 60,
    )
}

/// F4: small crates that differ less from the liquid must also go where their density sends them.
pub fn slight_differences(threads: usize) -> Vec<Check> {
    let floor = POOL_FLOOR as f32;
    let mut sim = scenes::pool(16, threads);
    let depth = resting_depth(&mut sim, 300);
    sim.add_crate(Vector::new(160.0, floor + depth + 6.0), 12.0, 1.2);
    run(&mut sim, 1800);
    let gap = body_position(&sim, 0).y - 6.0 - floor;

    let mut sim = scenes::pool(16, threads);
    sim.add_crate(Vector::new(160.0, floor + 6.5), 12.0, 0.8);
    run(&mut sim, 1800);
    let top = body_position(&sim, 0).y + 6.0 - floor;
    let surface = level(&sim, Some(extent(&sim, 0)));
    vec![
        check(
            "small crate, density 1.2, released at the surface",
            format!("{gap:.1} cells above the floor after 30 s"),
            "at most 2 cells",
            gap <= 2.0,
        ),
        check(
            "small crate, density 0.8, released on the floor",
            format!("top at {top:.1} cells after 30 s, surface at {surface:.1}"),
            "top above the surface",
            top > surface,
        ),
    ]
}

/// F4: the current of a breached pool carries a floating 12 × 12 crate.
pub fn current(threads: usize) -> Check {
    let mut sim = scenes::pool(4, threads);
    let depth = resting_depth(&mut sim, 240);
    let surface = POOL_FLOOR as f32 + depth;
    sim.add_crate(Vector::new(160.0, surface + 6.0), 12.0, 0.5);
    run(&mut sim, 240);
    let start = body_position(&sim, 0).x;
    let wall = Vector::new((POOL_LEFT + POOL_WIDTH) as f32 + 2.0, surface - 40.0);
    sim.step(&[Action::Carve {
        centre: wall,
        radius: 32.0,
    }]);
    let mut furthest = 0f32;
    for _ in 1..300 {
        sim.step(&[]);
        furthest = furthest.max(body_position(&sim, 0).x - start);
    }
    check(
        "current: crate moves towards the breach",
        format!("{furthest:.1} cells"),
        "at least 40 cells in 5 s",
        furthest >= 40.0,
    )
}

/// F6: a closed pool with walls 4 cells thick, while a crate falls into it every 5 seconds.
pub fn containment(threads: usize) -> Vec<Check> {
    let mut sim = scenes::pool(4, threads);
    let (left, right) = (POOL_LEFT as f32, (POOL_LEFT + POOL_WIDTH) as f32);
    let (mut outside, mut in_solid, mut broken) = (0, 0, 0);
    for tick in 0..3600u32 {
        if tick % 300 == 60 {
            let k = tick / 300;
            let centre = Vector::new(80.0 + 14.0 * k as f32, 260.0);
            sim.add_crate(centre, 12.0, [0.3, 0.8, 2.0][k as usize % 3]);
        }
        sim.step(&[]);
        for (p, v) in sim.liquid.positions.iter().zip(&sim.liquid.velocities) {
            broken += u32::from(!p.is_finite() || !v.is_finite());
            in_solid += u32::from(sim.terrain.solid_at(*p));
            outside += u32::from(p.x < left || p.x > right || p.y < POOL_FLOOR as f32);
        }
    }
    let count = sim.liquid.len();
    vec![
        check(
            "closed pool: particles after 3,600 ticks",
            count,
            "exactly 5,000",
            count == 5000,
        ),
        check("closed pool: non-finite values", broken, "0", broken == 0),
        check(
            "closed pool: particles outside, all ticks",
            outside,
            "0",
            outside == 0,
        ),
        check(
            "closed pool: particles inside terrain, all ticks",
            in_solid,
            "0",
            in_solid == 0,
        ),
    ]
}

/// F6: the undisturbed pool keeps its depth.
pub fn depth_kept(threads: usize) -> Check {
    let mut sim = scenes::pool(16, threads);
    let depth = resting_depth(&mut sim, 600);
    let change = (depth / POOL_DEPTH as f32 - 1.0) * 100.0;
    check(
        "resting pool: change in depth after 10 s",
        format!("{change:+.2} %"),
        "within 5 %",
        change.abs() <= 5.0,
    )
}

fn ground(width: usize, height: usize, top: usize) -> Simulation {
    Simulation::new(width, height, 1, vec![], |t| t.fill(0..width, 0..top))
}

/// F7: exact removal, free passage, falling crate and dam breach.
pub fn terrain(threads: usize) -> Vec<Check> {
    let mut sim = ground(1024, 512, 256);
    let before = sim.terrain.cells().to_vec();
    let centre = Vector::new(512.3, 250.7);
    sim.step(&[Action::Carve {
        centre,
        radius: 32.0,
    }]);
    let wrong = (0..before.len())
        .filter(|&i| {
            let cell = Vector::new((i % 1024) as f32 + 0.5, (i / 1024) as f32 + 0.5);
            let inside = (cell - centre).length() <= 32.0;
            sim.terrain.cells()[i] != if inside { 0 } else { before[i] }
        })
        .count();

    // A crate falls down a shaft that is carved after the crate has come to rest.
    let mut sim = ground(256, 256, 128);
    sim.add_crate(Vector::new(128.0, 134.0), 12.0, 1.0);
    run(&mut sim, 300);
    let rest = body_position(&sim, 0).y;
    let asleep = sim.world.bodies[sim.crates[0].body].is_sleeping();
    sim.step(&[Action::Carve {
        centre: Vector::new(128.0, 110.0),
        radius: 32.0,
    }]);
    let mut started = None;
    for tick in 1..=10 {
        if started.is_none() && body_position(&sim, 0).y < rest - 0.01 {
            started = Some(tick);
        }
        sim.step(&[]);
    }
    // Free fall for the ticks so far, compared with the crate's path through the removed area.
    run(&mut sim, 10);
    let fallen = rest - body_position(&sim, 0).y;
    let free = 0.5 * 156.96 * (21.0f32 / 60.0).powi(2);

    let mut sim = scenes::pool(4, threads);
    run(&mut sim, 120);
    let wall = POOL_LEFT + POOL_WIDTH;
    let centre = Vector::new(wall as f32 + 2.0, POOL_FLOOR as f32 + 8.0);
    let mut passed = None;
    for tick in 1..=30 {
        let carve = Action::Carve {
            centre,
            radius: 8.0,
        };
        sim.step(if tick == 1 {
            std::slice::from_ref(&carve)
        } else {
            &[]
        });
        let out = |p: &Vector| p.x > (wall + 4) as f32 && p.y < POOL_FLOOR as f32 + 16.0;
        if passed.is_none() && sim.liquid.positions.iter().any(out) {
            passed = Some(tick);
        }
    }
    let height = (0..40).filter(|y| !sim.terrain.solid(wall as i32 + 2, POOL_FLOOR as i32 + y));
    let height = height.count();
    let ticks = |t: Option<u32>| t.map_or("never".into(), |t| format!("{t} ticks"));
    vec![
        check("carve: wrong cells", wrong, "0", wrong == 0),
        check(
            "sleeping crate starts to fall",
            format!("{} (asleep before: {asleep})", ticks(started)),
            "within 10 ticks",
            started.is_some(),
        ),
        check(
            "fall through the removed area, compared with free fall",
            format!("{:.1} % after 21 ticks", fallen / free * 100.0),
            "95 to 105 %",
            (0.95..=1.05).contains(&(fallen / free)),
        ),
        check(
            "dam breach: first particle outside",
            format!("{}, opening {height} cells high", ticks(passed)),
            "within 30 ticks, opening of 16 cells",
            passed.is_some() && height == 16,
        ),
    ]
}

/// F8: a group throw over flat ground, and the recovery of the walkers.
pub fn group_throw() -> Vec<Check> {
    let mut sim = ground(1024, 512, 64);
    sim.add_catapult(Vector::new(200.0, 72.0));
    sim.add_walkers((0..10).map(|i| Vector::new(20.0 + 3.0 * i as f32, 64.0)));
    run(&mut sim, 60);
    sim.step(&[Action::Load { count: 10 }]);
    run(&mut sim, 60);
    sim.step(&[Action::Fire]);
    let mut first_touch: [Option<f32>; 10] = [None; 10];
    let mut recovered_at = None;
    for tick in 1..=600u32 {
        for (walker, touch) in sim.walkers.iter().zip(&mut first_touch) {
            let feet = sim.feet(walker).unwrap_or(Vector::ZERO);
            if touch.is_none() && feet.y < 64.5 {
                *touch = Some((feet.x - 200.0).abs());
            }
        }
        let upright = |w: &Walker| match w {
            Walker::Standing { feet } => {
                feet.y == 64.0 && !sim.terrain.solid_at(*feet + Vector::new(0.0, 0.5))
            }
            _ => false,
        };
        if recovered_at.is_none() && sim.walkers.iter().all(upright) {
            recovered_at = Some(tick);
        }
        sim.step(&[]);
    }
    let landed = first_touch.iter().flatten().count();
    let nearest = first_touch
        .iter()
        .flatten()
        .copied()
        .fold(f32::MAX, f32::min);
    let furthest = first_touch.iter().flatten().copied().fold(0.0, f32::max);
    vec![
        check(
            "group throw: first touch from the pivot",
            format!("{landed} of 10 landed, {nearest:.0} to {furthest:.0} cells away"),
            "10 landed, each at least 100 cells away",
            landed == 10 && nearest >= 100.0,
        ),
        check(
            "recovery: all 10 standing again",
            recovered_at.map_or("never".into(), |t| {
                format!("after {:.1} s", t as f32 / 60.0)
            }),
            "within 10 s",
            recovered_at.is_some(),
        ),
        check(
            "handover: largest position change",
            format!(
                "feet {:.3} cells (not limited: the middle rises {:.2} cells on standing up)",
                sim.largest_handover, sim.largest_rise
            ),
            "at most 1 cell",
            sim.largest_handover <= 1.0,
        ),
    ]
}

/// F8: walkers that come to rest on uneven ground recover as well.
pub fn crater_recovery() -> Check {
    let mut sim = ground(256, 256, 128);
    sim.step(&[Action::Carve {
        centre: Vector::new(128.0, 128.0),
        radius: 32.0,
    }]);
    sim.add_walkers((0..10).map(|i| Vector::new(104.0 + 5.0 * i as f32, 140.0)));
    run(&mut sim, 600);
    let standing = sim
        .walkers
        .iter()
        .filter(|w| matches!(w, Walker::Standing { .. }))
        .count();
    check(
        "recovery in a crater of radius 32",
        format!("{standing} of 10 standing after 10 s"),
        "10",
        standing == 10,
    )
}

/// F8: a thrown walker is stopped by a crate and slowed by liquid.
pub fn walker_collisions() -> Vec<Check> {
    let mut sim = ground(512, 256, 64);
    sim.add_crate(Vector::new(300.0, 84.0), 40.0, 2.0);
    sim.add_walkers([Vector::new(200.0, 80.0)]);
    sim.launch(0, Vector::new(500.0, 0.0));
    let mut furthest = f32::MIN;
    for _ in 0..60 {
        sim.step(&[]);
        let crate_x = body_position(&sim, 0).x;
        let walker = sim.feet(&sim.walkers[0]).unwrap_or(Vector::ZERO);
        furthest = furthest.max(walker.x - crate_x);
    }

    let mut pool = scenes::pool(16, 4);
    run(&mut pool, 120);
    pool.add_walkers([Vector::new(160.0, 150.0)]);
    pool.launch(0, Vector::new(0.0, -400.0));
    run(&mut pool, 15);
    let speed = match pool.walkers[0] {
        Walker::Thrown { body, .. } => pool.world.bodies[body].linvel().length(),
        _ => 0.0,
    };
    vec![
        check(
            "thrown walker against a crate",
            format!("stays {:.1} cells before the crate's middle", -furthest),
            "stays on its side of the crate",
            furthest < 0.0,
        ),
        check(
            "thrown walker at 400 cells per second into liquid",
            format!("{speed:.0} cells per second after 15 ticks"),
            "at most 200",
            speed <= 200.0,
        ),
    ]
}

/// F8: walkers thrown at terrain 4 cells thick, at 960 cells per second.
pub fn impacts() -> Check {
    let mut passed = 0;
    let mut shots = 0;
    for thickness_at in [128usize, 129, 131] {
        for phase in 0..8 {
            for vertical in [false, true] {
                shots += 1;
                let mut sim = Simulation::new(256, 256, 1, vec![], |t| {
                    if vertical {
                        t.fill(0..256, thickness_at..thickness_at + 4);
                    } else {
                        t.fill(thickness_at..thickness_at + 4, 0..256);
                    }
                });
                // The distance varies by part of a substep's travel, so that hits differ in phase.
                let back = 40.0 + phase as f32 * 0.27;
                let edge = thickness_at as f32;
                let (feet, velocity) = if vertical {
                    (
                        Vector::new(128.0, edge + 4.0 + back),
                        Vector::new(0.0, -960.0),
                    )
                } else {
                    (Vector::new(edge - back, 200.0), Vector::new(960.0, 0.0))
                };
                sim.add_walkers([feet]);
                sim.launch(0, velocity);
                let mut through = false;
                for _ in 0..60 {
                    sim.step(&[]);
                    if let Walker::Thrown { body, .. } = sim.walkers[0] {
                        let p = sim.world.bodies[body].translation();
                        through |= if vertical {
                            p.y < edge
                        } else {
                            p.x > edge + 4.0
                        };
                    }
                }
                passed += u32::from(through);
            }
        }
    }
    check(
        "impact at 960 cells per second on 4 cells of ground",
        format!("{passed} of {shots} passed through"),
        "0",
        passed == 0,
    )
}

/// F1: the state hash after each tick of the reference scene, as bytes.
///
/// With `late`, the first shot happens one tick later. A comparison must notice this.
pub fn trace(threads: usize, ticks: u32, late: bool) -> Vec<u8> {
    let (mut sim, mut script) = scenes::reference(threads);
    if late {
        let shot = script
            .iter_mut()
            .find(|(_, action)| *action == Action::Fire);
        shot.expect("the script contains a shot").0 += 1;
    }
    let mut hashes = Vec::with_capacity(ticks as usize * 8);
    for tick in 0..ticks {
        sim.step(&scenes::actions_at(&script, tick));
        hashes.extend(sim.hash().to_le_bytes());
    }
    hashes
}

/// F1: the first tick whose hashes differ, or the first tick that only one trace has.
pub fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    let at = a
        .as_chunks::<8>()
        .0
        .iter()
        .zip(b.as_chunks::<8>().0)
        .position(|(x, y)| x != y);
    at.or((a.len() != b.len()).then_some(a.len().min(b.len()) / 8))
}
