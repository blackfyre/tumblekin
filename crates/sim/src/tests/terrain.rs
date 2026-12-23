//! `destructible-terrain`, and the display-free part of `simulation-timestep`.

use super::*;
use crate::pacer::Pacer;
use crate::terrain::Material;

#[test]
fn circular_removal() {
    let mut sim = start(&flat(1024, 512, 256));
    let before = sim.terrain().cells().to_vec();
    let (x, y, radius) = (512, 250, 32);
    act(&mut sim, Action::Carve { x, y, radius });
    for (i, cell) in sim.terrain().cells().iter().enumerate() {
        let centre = Vector::new((i % 1024) as f32 + 0.5, (i / 1024) as f32 + 0.5);
        let inside = (centre - Vector::new(x as f32, y as f32)).length() <= radius as f32;
        let expected = if inside { Material::Empty } else { before[i] };
        assert_eq!(*cell, expected, "at {centre}");
    }
}

#[test]
fn rock_stays() {
    let mut level = flat(256, 256, 64);
    level.ground.push((0..256, 40..48, Rock));
    let mut sim = start(&level);
    let carve = |y| Action::Carve {
        x: 128,
        y,
        radius: 8,
    };
    act(&mut sim, carve(48));
    assert_eq!(sim.terrain().material(128, 47), Material::Rock);
    assert_eq!(sim.terrain().material(128, 48), Material::Empty);
    assert_eq!(sim.terrain().material(128, 52), Material::Empty);
}

/// Also "a body moving through the removed area meets no obstacle".
#[test]
fn ground_removed_under_a_resting_crate() {
    let mut sim = start(&flat(256, 256, 128));
    sim.add_crate(Vector::new(128.0, 134.0), 12.0, 1.0);
    run(&mut sim, 300);
    let rest = crate_middle(&sim, 0).y;
    let carve = Action::Carve {
        x: 128,
        y: 110,
        radius: 32,
    };
    act(&mut sim, carve);
    run(&mut sim, 9);
    assert!(crate_middle(&sim, 0).y < rest - 0.01, "still at rest");
    run(&mut sim, 11);
    let fallen = rest - crate_middle(&sim, 0).y;
    let free = 0.5 * 156.96 * (21.0f32 / 60.0).powi(2);
    assert!(
        (0.95..=1.05).contains(&(fallen / free)),
        "{fallen} of {free}"
    );
}

#[test]
fn dam_breach() {
    let mut sim = pool(4);
    run(&mut sim, 120);
    let (x, y) = (RIGHT as i32 + 2, FLOOR as i32 + 8);
    act(&mut sim, Action::Carve { x, y, radius: 8 });
    let open = (0..40).filter(|up| !sim.terrain().solid(x, FLOOR as i32 + up));
    assert_eq!(open.count(), 16);
    let passed = |sim: &Simulation| {
        let out = |p: &Vector| p.x > RIGHT + 4.0 && p.y < FLOOR + 16.0;
        sim.liquid().positions().iter().any(out)
    };
    let tick = (1..30).find(|_| {
        run(&mut sim, 1);
        passed(&sim)
    });
    assert!(tick.is_some(), "no particle passed within 30 ticks");
}

/// `simulation-timestep`, "Slow frame". A tick has no length that a caller could change.
#[test]
fn slow_frame() {
    let mut pacer = Pacer::default();
    let frames = |pacer: &mut Pacer, count: u32| -> u32 {
        (0..count).map(|_| pacer.ticks(1.0 / 60.0)).sum()
    };
    assert_eq!(frames(&mut pacer, 60), 60);
    assert!(
        pacer.ticks(0.2) <= 3,
        "the simulation must not catch up at once"
    );
    assert!((60..=61).contains(&frames(&mut pacer, 60)));
    // Frames of slightly uneven length do not alternate between no tick and two.
    let uneven = (0..60).map(|i| pacer.ticks(if i % 2 == 0 { 0.0165 } else { 0.0168 }));
    assert!(uneven.into_iter().all(|ticks| ticks == 1));
}
