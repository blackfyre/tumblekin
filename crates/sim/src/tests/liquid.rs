//! `liquid-dynamics`. The limits are in "Known limits of buoyancy".

use super::*;

/// "Light body floats" and "Floating body raises the level".
#[test]
fn large_light_crate_floats_and_raises_the_level() {
    let mut sim = pool(16);
    run(&mut sim, 540);
    let average = |sim: &mut Simulation| {
        let sum = (0..60).map(|_| {
            sim.step(&[]);
            depth(sim, None)
        });
        sum.sum::<f32>() / 60.0
    };
    let before = average(&mut sim);
    assert!((before / POOL_DEPTH as f32 - 1.0).abs() <= 0.05, "{before}"); // rest keeps volume
    sim.add_crate(Vector::new(160.0, FLOOR + before + 20.0), 40.0, 0.5);
    run(&mut sim, 600);
    let (mut after, mut share) = (0.0, 0.0);
    for _ in 0..300 {
        sim.step(&[]);
        let level = depth(&sim, Some(0));
        after += level / 300.0;
        share += submerged_share(&sim, 0, FLOOR + level) / 300.0;
    }
    assert!((0.4..=0.6).contains(&share), "submerged share {share}");
    assert!(
        (3.0..=5.0).contains(&(after - before)),
        "{before} to {after}"
    );
}

fn sinks(size: f32, density: f32) {
    let mut sim = pool(16);
    run(&mut sim, 300);
    let surface = FLOOR + depth(&sim, None);
    sim.add_crate(Vector::new(160.0, surface + size / 2.0), size, density);
    run(&mut sim, 600);
    let gap = crate_gap(&sim, 0);
    assert!(
        gap <= 2.0,
        "{size} at {density}: {gap} cells above the floor"
    );
}

/// "Heavy body sinks", at the ends of the accepted range.
#[test]
fn heavy_crates_sink() {
    sinks(40.0, 2.0);
    sinks(20.0, 2.0);
    sinks(12.0, 3.0);
}

fn floats(size: f32, density: f32) {
    let mut sim = pool(16);
    run(&mut sim, 300);
    let surface = FLOOR + depth(&sim, None);
    sim.add_crate(Vector::new(160.0, surface + size / 2.0), size, density);
    run(&mut sim, 1500);
    let share = submerged_share(&sim, 0, FLOOR + depth(&sim, Some(0)));
    assert!(
        (share - density).abs() <= 0.1,
        "{size} at {density}: {share}"
    );
}

/// "Small light body floats", at the corners of the accepted range.
#[test]
fn small_crate_of_low_density_floats() {
    floats(12.0, 0.3);
}

#[test]
fn small_crate_of_high_density_floats() {
    floats(12.0, 0.9);
}

#[test]
fn large_crate_of_low_density_floats() {
    floats(40.0, 0.3);
}

#[test]
fn large_crate_of_high_density_floats() {
    floats(40.0, 0.9);
}

#[test]
fn current_carries_a_body() {
    let mut sim = pool(4);
    run(&mut sim, 240);
    let surface = FLOOR + depth(&sim, None);
    sim.add_crate(Vector::new(160.0, surface + 6.0), 12.0, 0.5);
    run(&mut sim, 240);
    let from = crate_middle(&sim, 0).x;
    let carve = Action::Carve {
        x: RIGHT as i32 + 2,
        y: surface as i32 - 40,
        radius: 32,
    };
    act(&mut sim, carve);
    let furthest = (1..300)
        .map(|_| {
            sim.step(&[]);
            crate_middle(&sim, 0).x - from
        })
        .fold(0.0, f32::max);
    assert!(furthest >= 40.0, "moved {furthest} cells");
}

/// "Closed pool under disturbance" and "Thin wall holds".
#[test]
fn closed_pool_keeps_its_liquid() {
    let mut sim = pool(4);
    for tick in 0..3600u32 {
        if tick % 300 == 60 {
            let k = tick / 300;
            let centre = Vector::new(80.0 + 14.0 * k as f32, 260.0);
            sim.add_crate(centre, 12.0, [0.3, 0.8, 2.0][k as usize % 3]);
        }
        sim.step(&[]);
        for (p, v) in sim
            .liquid()
            .positions()
            .iter()
            .zip(sim.liquid().velocities())
        {
            assert!(p.is_finite() && v.is_finite(), "tick {tick}: {p}, {v}");
            assert!(
                !sim.terrain().solid_at(*p),
                "tick {tick}: in the ground at {p}"
            );
            let inside = p.x >= LEFT && p.x <= RIGHT && p.y >= FLOOR;
            assert!(inside, "tick {tick}: outside at {p}");
        }
    }
    assert_eq!(sim.liquid().positions().len(), 5000);
}

#[test]
fn poured_liquid_goes_only_where_there_is_room() {
    let mut level = flat(128, 128, 32);
    level.liquid = lattice(Vector::new(0.0, 32.0), 10, 10);
    let mut sim = start(&level);
    act(&mut sim, Action::Pour { x: 60, y: 60 });
    assert_eq!(sim.liquid().positions().len(), 112);
    for (x, y) in [(60, 10), (-50, 60), (i32::MAX, i32::MIN)] {
        let refused = step(&mut sim, &[Action::Pour { x, y }]).refused;
        assert_eq!(refused, vec![(0, crate::Refusal::NotFree)]);
    }
    assert_eq!(sim.liquid().positions().len(), 112);
}

#[test]
fn liquid_limit_holds() {
    let mut level = pool_level(16);
    level.liquid.truncate(4990);
    let mut sim = Simulation::new(&level, 0, THREADS);
    act(&mut sim, Action::Pour { x: 160, y: 250 });
    assert_eq!(sim.liquid().positions().len(), 5000);
    let refused = step(&mut sim, &[Action::Pour { x: 160, y: 300 }]).refused;
    assert_eq!(refused, vec![(0, crate::Refusal::LiquidLimit)]);
}

/// The picture asks through the grid whether liquid reaches a body. The answer is that of a look
/// at every particle, also at the edges of the pool, in its spray and outside the level.
#[test]
fn liquid_that_reaches_a_body() {
    let mut level = Level::find("trial-swim").unwrap();
    level.walkers = [160.0, 176.0, 192.0]
        .map(|x| Vector::new(x, 332.0))
        .to_vec();
    let mut sim = Simulation::new(&level, 1, 1);
    let mut answers = [0, 0];
    for tick in 0..240 {
        sim.step(&[]);
        if tick % 8 > 0 {
            continue;
        }
        let grid = (0..60).flat_map(|x| (0..60).map(move |y| (x, y)));
        let places = grid.map(|(x, y)| Vector::new(x as f32 * 8.3 - 20.0, y as f32 * 9.1 - 20.0));
        let bodies = sim.walkers().iter().map(|walker| walker.feet);
        for feet in places.chain(bodies) {
            let near =
                |p: &&Vector| (p.x - feet.x).abs() < 9.0 && (-1.0..11.0).contains(&(p.y - feet.y));
            let all = sim.liquid().positions().iter().filter(near).count() >= 3;
            assert_eq!(sim.liquid_reaches(feet), all, "tick {tick}, {feet}");
            answers[usize::from(all)] += 1;
        }
    }
    assert!(answers.iter().all(|n| *n > 100), "{answers:?}");
}
