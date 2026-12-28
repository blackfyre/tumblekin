//! `walker-skills`, "Swim".

use super::*;
use crate::walker::{Cause, Facing, Skill};

/// A pool in level rock: 30 cells deep, from this column on.
const NEAR: f32 = 100.0;
const BED: f32 = 34.0;
const SURFACE: f32 = 64.0;

/// A pool of this width whose banks are so high above the surface.
fn wide(bank: usize, width: usize) -> Level {
    let (near, far) = (NEAR as usize, NEAR as usize + width);
    let top = SURFACE as usize + bank;
    let mut level = Level::empty("swim", far + 100, 256);
    level.ground = vec![
        (0..far + 100, 0..BED as usize, Rock),
        (0..near, 0..top, Rock),
        (far..far + 100, 0..top, Rock),
        // Kerbs, so that walkers stay in the level.
        (0..6, 0..140, Rock),
        (far + 94..far + 100, 0..140, Rock),
    ];
    level.liquid = lattice(Vector::new(NEAR, BED), width / 2, 15);
    level
}

fn learn(walker: u32) -> Action {
    let skill = Skill::Swim;
    Action::Assign { walker, skill }
}

/// Starts a level, and teaches every walker in it to swim.
fn swimmers(level: &Level) -> Simulation {
    let mut sim = Simulation::new(level, 0, THREADS);
    teach(&mut sim);
    sim
}

fn teach(sim: &mut Simulation) {
    let actions: Vec<Action> = sim.walkers().iter().map(|w| learn(w.id)).collect();
    assert_eq!(step(sim, &actions).refused, vec![]);
}

/// Advances until this holds, and returns the ticks that it took.
fn until(sim: &mut Simulation, most: u32, holds: impl Fn(&Simulation) -> bool) -> u32 {
    for tick in 0..most {
        if holds(sim) {
            return tick;
        }
        run(sim, 1);
    }
    panic!("not within {most} ticks: {:?}", sim.walkers());
}

/// "Across a pool".
#[test]
fn across_a_pool() {
    for x in [40.0, 47.3, 60.0, 71.7] {
        let mut level = wide(2, 120);
        level.walkers = vec![Vector::new(x, SURFACE + 2.0)];
        let mut sim = swimmers(&level);
        until(&mut sim, 200, |sim| walker(sim, 0).feet.x >= NEAR);
        let ticks = until(&mut sim, 15 * 60, |sim| {
            let walker = walker(sim, 0);
            assert_eq!(walker.facing, Facing::Right);
            walker.state == State::Walk && walker.feet.x > NEAR + 120.0
        });
        assert!(ticks > 5 * 60, "{ticks}"); // at 15 cells per second, not flying or walking
    }
}

/// Lets a floating walker swim from this column. Returns its speed before it comes near a bank,
/// whether it got out and walked on in the same direction, and how often it turned.
fn swim_from(bank: usize, x: f32, facing: Facing) -> (f32, bool, u32) {
    let mut level = wide(bank, 120);
    level.walkers = vec![Vector::new(x, SURFACE)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    sim.walkers[0].facing = facing;
    run(&mut sim, 300);
    assert!(is_body(walker(&sim, 0)));
    teach(&mut sim);
    let (mut places, mut turns, mut before) = (vec![], 0, facing);
    for _ in 0..1800 {
        run(&mut sim, 1);
        let walker = walker(&sim, 0);
        turns += u32::from(walker.facing != before);
        before = walker.facing;
        if !is_body(walker) {
            return (speed(&places), walker.facing == facing, turns);
        }
        let end = if facing == Facing::Right { 220.0 } else { NEAR };
        if turns == 0 && (walker.feet.x - end).abs() > 14.0 {
            places.push(walker.feet.x);
        }
    }
    (speed(&places), false, turns)
}

/// Mean speed, without the first half second.
fn speed(places: &[f32]) -> f32 {
    let last = places.len() - 1;
    (places[last] - places[30]).abs() * 60.0 / (last - 30) as f32
}

/// "Highest bank", and the speed of 15 cells per second in calm liquid.
#[test]
fn highest_bank() {
    let places = (0..5).flat_map(|i| {
        let x = 112.0 + 9.0 * i as f32;
        [(x, Facing::Right), (2.0 * NEAR + 120.0 - x, Facing::Left)]
    });
    for (x, facing) in places {
        let (speed, out, turns) = swim_from(4, x, facing);
        assert!((speed - 15.0).abs() < 1.0, "from {x}: {speed}");
        assert!(out && turns == 0, "from {x}: out {out}, {turns} turns");
        let (_, out, turns) = swim_from(6, x, facing);
        assert!(!out && turns >= 2, "from {x}: out {out}, {turns} turns");
    }
}

/// "Long swim".
#[test]
fn long_swim() {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(160.0, 141.0)];
    let mut sim = swimmers(&level);
    run(&mut sim, 120);
    for tick in 0..1800 {
        run(&mut sim, 1);
        let walker = walker(&sim, 0);
        assert!(walker.swims() && walker.under == 0, "{tick}: {walker:?}");
    }
}

/// A swimmer in the middle of a long channel that faces a current of this speed. Returns how far
/// it got in 120 ticks, and whether it turned round.
fn against_current(speed: f32) -> (f32, bool) {
    let mut level = Level::empty("channel", 1024, 256);
    level.ground = vec![
        (0..1024, 0..40, Rock),
        (0..16, 0..256, Rock),
        (1008..1024, 0..256, Rock),
    ];
    level.liquid = lattice(Vector::new(16.0, 40.0), 496, 8);
    level.walkers = vec![Vector::new(512.0, 57.0)];
    let mut sim = swimmers(&level);
    until(&mut sim, 200, |sim| walker(sim, 0).swims());
    let flow = Vector::new(-speed, 0.0);
    for _ in 0..30 {
        sim.liquid.set_flow(flow);
        run(&mut sim, 1);
    }
    let from = walker(&sim, 0).feet.x;
    let mut turned = false;
    for _ in 0..120 {
        sim.liquid.set_flow(flow);
        run(&mut sim, 1);
        turned |= walker(&sim, 0).facing == Facing::Left;
    }
    assert!(walker(&sim, 0).swims());
    (walker(&sim, 0).feet.x - from, turned)
}

/// "Strong current" and "Held up by a current".
#[test]
fn currents() {
    let (moved, _) = against_current(40.0);
    assert!((-60.0..-40.0).contains(&moved), "{moved}");
    let (moved, turned) = against_current(15.0);
    assert!(moved.abs() < 4.0 && !turned, "{moved}, turned: {turned}");
}

/// "Held under", and "Swimmer without air" of "Drowning": a bell under water, open below, holds
/// the swimmer below its ceiling.
#[test]
fn held_under() {
    let mut level = pool_level(16);
    for (columns, rows) in [(130..190, 90..110), (130..140, 70..90), (180..190, 70..90)] {
        let inside = |p: &Vector| {
            let (x, y) = (columns.start as f32 - 1.0, rows.start as f32 - 1.0);
            let (right, top) = (columns.end as f32 + 1.0, rows.end as f32 + 1.0);
            (x..right).contains(&p.x) && (y..top).contains(&p.y)
        };
        level.liquid.retain(|p| !inside(p));
        level.ground.push((columns, rows, Rock));
    }
    level.walkers = vec![Vector::new(160.0, 79.0)];
    let mut sim = swimmers(&level);
    let mut under = 0;
    let loss = loop {
        let report = step(&mut sim, &[]);
        if let [loss] = report.lost[..] {
            break loss;
        }
        under = walker(&sim, 0).under;
        assert!(sim.tick() < 900, "{:?}", walker(&sim, 0));
    };
    assert_eq!((loss.cause, under), (Cause::Drowned, 299));
}

/// A swimmer that plunges into deep liquid at 300 cells per second comes up and swims.
#[test]
fn swims_after_a_plunge() {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(200.0, 160.0)];
    let mut sim = swimmers(&level);
    sim.throw(0, Vector::new(0.0, -300.0));
    run(&mut sim, 900);
    let walker = walker(&sim, 0);
    assert!(walker.swims() && walker.under == 0, "{walker:?}");
}

/// "Thrown into the pool".
#[test]
fn thrown_into_the_pool() {
    let mut level = flat(1024, 512, 64);
    level
        .ground
        .push((260..500, 24..64, crate::Material::Empty));
    level.ground.push((0..6, 64..140, Rock));
    level.ground.push((1018..1024, 64..140, Rock));
    level.liquid = lattice(Vector::new(260.0, 24.0), 120, 19);
    level.catapult = Some((200, 72));
    level.walkers = in_bucket((200, 72), 10, 0.5);
    let mut sim = swimmers(&level);
    act(&mut sim, Action::Fire);
    let mut first = [None; 10];
    let (mut swam, mut out) = (0, 0);
    // They land close together, and two of them turn at the far bank and swim back.
    for _ in 0..2100 {
        run(&mut sim, 1);
        for walker in sim.walkers() {
            let first = &mut first[walker.id as usize];
            if walker.swims() && first.is_none() {
                *first = Some((sim.tick(), walker.feet.x));
            }
            // Two seconds later it has come some way in the direction it faces.
            if first.is_some_and(|(tick, _)| sim.tick() == tick + 120) {
                let way = walker.feet.x - first.unwrap().1;
                assert_eq!(walker.facing, Facing::Right);
                assert!(way > 10.0 || !is_body(walker), "{way}: {walker:?}");
                swam += 1;
            }
        }
    }
    out += sim.walkers().iter().filter(|w| !is_body(w)).count();
    assert!(swam >= 8, "{swam} fell into the pool");
    assert_eq!((out, sim.lost()), (10, 0));
}

/// A crate at rest is a bank like any other.
#[test]
fn climbs_onto_a_crate_at_rest() {
    let mut level = wide(30, 300);
    level.walkers = vec![Vector::new(130.0, SURFACE)];
    let mut sim = swimmers(&level);
    // It stands on the bed and is about 2 cells above the surface, which it has raised.
    sim.add_crate(Vector::new(200.0, BED + 18.0), 36.0, 5.0);
    until(&mut sim, 900, |sim| {
        let feet = walker(sim, 0).feet;
        walker(sim, 0).state == State::Walk && feet.y > SURFACE && feet.x > 180.0
    });
}

/// The practice level with liquid poured until the pool's surface is so high.
fn full_pool(surface: f32) -> Simulation {
    let mut sim = Simulation::new(&Level::sandbox(), 0, THREADS);
    run(&mut sim, 120);
    let height = |sim: &Simulation| {
        let top = |c: usize| {
            let left = 576.0 + 4.0 * c as f32;
            let p = sim.liquid().positions().iter();
            p.filter(|p| p.x >= left && p.x < left + 4.0 && p.y < 230.0)
                .fold(0f32, |top, p| top.max(p.y + 1.0))
        };
        let mut tops: Vec<f32> = (0..12).map(top).collect();
        tops.sort_by(f32::total_cmp);
        tops[6]
    };
    let mut poured = 0;
    while height(&sim) < surface {
        for _ in 0..4 {
            let x = 585 + 6 * (poured % 6);
            act(&mut sim, Action::Pour { x, y: 225 });
            poured += 1;
            run(&mut sim, 15);
        }
        run(&mut sim, 300);
        assert!(poured < 100);
    }
    sim
}

/// "Swimmers in the full pool" of `sandbox-level`: at least 9 of 10 get out in 30 seconds.
#[test]
fn swimmers_leave_the_full_practice_pool() {
    for surface in [200.0, 201.0, 202.0, 203.0] {
        let mut sim = full_pool(surface);
        for i in 0..10 {
            sim.add_walker(Vector::new(582.0 + 4.0 * i as f32, surface + 2.0));
        }
        for walker in sim.walkers.iter_mut().step_by(2) {
            walker.facing = Facing::Left;
        }
        teach(&mut sim);
        let mut out = std::collections::BTreeSet::new();
        for _ in 0..1800 {
            run(&mut sim, 1);
            let dry = |w: &&Walker| !is_body(w) && !(573.0..626.0).contains(&w.feet.x);
            out.extend(sim.walkers().iter().filter(dry).map(|w| w.id));
        }
        assert!(out.len() >= 9, "surface {surface}: {} out", out.len());
    }
}

/// 20 swimmers in one pool with falling crates. Returns how many got out, and all hashes.
fn crowd(threads: usize) -> (usize, Vec<u64>) {
    let mut level = wide(4, 200);
    level.walkers = (0..20)
        .map(|i| Vector::new(NEAR + 12.0 + 9.0 * i as f32, SURFACE))
        .collect();
    let mut sim = Simulation::new(&level, 0, threads);
    for walker in sim.walkers.iter_mut().step_by(2) {
        walker.facing = Facing::Left;
    }
    teach(&mut sim);
    let mut out = std::collections::BTreeSet::new();
    let mut hashes = vec![];
    for tick in 0..900 {
        if tick % 120 == 60 && tick < 600 {
            let density = if tick % 240 == 60 { 3.0 } else { 0.3 };
            let x = 130.0 + (tick / 120) as f32 * 15.0;
            sim.add_crate(Vector::new(x, 150.0), 12.0, density);
        }
        run(&mut sim, 1);
        let dry = |w: &&Walker| w.state == State::Walk && w.feet.y >= SURFACE + 4.0;
        out.extend(sim.walkers().iter().filter(dry).map(|w| w.id));
        hashes.push(sim.hash());
    }
    (out.len(), hashes)
}

/// The number of threads never changes a tick with swimmers, also with crates in the water.
#[test]
fn swimmers_are_repeatable() {
    let (out, one) = crowd(1);
    assert!(out > 0);
    for threads in [4, 16] {
        assert!(one == crowd(threads).1, "{threads} threads");
    }
}

/// Average level of the closed pool in 5 seconds. Before that, this many walkers that can swim
/// fall in from 40 cells above it, and have been swimming for 10 seconds.
fn pool_with_swimmers(count: u32) -> f32 {
    let mut sim = pool(16);
    run(&mut sim, 540);
    for i in 0..count {
        let x = LEFT + 10.0 + 20.0 * i as f32;
        sim.add_walker(Vector::new(x, FLOOR + POOL_DEPTH as f32 + 40.0));
    }
    teach(&mut sim);
    let swim = |sim: &Simulation| sim.walkers().iter().all(Walker::swims);
    // The run without walkers takes as many ticks.
    run(&mut sim, 240);
    for _ in 0..600 {
        run(&mut sim, 1);
        assert!(swim(&sim), "{:?}", sim.walkers());
    }
    let levels = (0..300).map(|_| {
        run(&mut sim, 1);
        depth(&sim, None)
    });
    let sum: f32 = levels.sum();
    assert!(swim(&sim));
    sum / 300.0
}

/// "Swimmers do not raise the level" of `liquid-dynamics`. Measured: swimmers change it by
/// 0.05 cells, and 10 walkers that only float raise it by 2.2 to 3.2.
#[test]
fn swimmers_do_not_raise_the_level() {
    let (before, after) = (pool_with_swimmers(0), pool_with_swimmers(10));
    assert!((after - before).abs() < 1.0, "{before} to {after}");
}

/// "Swimmer that plunges in" of `liquid-dynamics`.
#[test]
fn a_plunging_swimmer_pushes_liquid_aside() {
    let mut calm = pool(16);
    run(&mut calm, 600);
    let mut sim = pool(16);
    run(&mut sim, 600);
    sim.add_walker(Vector::new(160.0, FLOOR + depth(&sim, None) + 6.0));
    sim.throw(0, Vector::new(0.0, -180.0));
    let mut most = 0f32;
    let mut ticks = 0;
    let mut actions = vec![learn(0)];
    while walker(&sim, 0).meets_liquid() {
        step(&mut sim, &actions);
        actions.clear();
        run(&mut calm, 1);
        ticks += 1;
        assert!(ticks < 120, "it never swims: {:?}", walker(&sim, 0));
        // The liquid keeps its particles in no fixed order, so each is compared with the nearest.
        let others = calm.liquid().positions();
        let moved = |p: &Vector| {
            let far = others.iter().map(|o| (*o - *p).length_squared());
            far.fold(f32::MAX, f32::min).sqrt()
        };
        let moved = sim.liquid().positions().iter().map(moved);
        most = moved.fold(most, f32::max);
    }
    let speed = sim.body_velocities()[0].1.length();
    assert!(speed < 60.0, "it swims at {speed}");
    assert!(ticks > 3 && most > 1.0, "{most} cells in {ticks} ticks");
}
