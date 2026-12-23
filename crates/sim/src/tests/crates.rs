//! `sandbox-level`, "Crates on offer".

use super::*;
use crate::simulation::{CrateKind, MAX_CRATES, Refusal};

fn place(kind: CrateKind, x: i32, y: i32) -> Action {
    Action::Crate { kind, x, y }
}

fn refuse(sim: &mut Simulation, x: i32, y: i32, reason: Refusal) {
    let count = sim.crates().len();
    let report = step(sim, &[place(CrateKind::Light, x, y)]);
    assert_eq!(report.refused, vec![(0, reason)], "at {x}, {y}");
    assert_eq!(sim.crates().len(), count);
}

#[test]
fn light_crate_above_the_water() {
    let mut sim = pool(16);
    run(&mut sim, 300);
    let surface = FLOOR + depth(&sim, None);
    act(&mut sim, place(CrateKind::Light, 160, surface as i32 + 20));
    run(&mut sim, 1200);
    let share = submerged_share(&sim, 0, FLOOR + depth(&sim, Some(0)));
    assert!((0.1..0.9).contains(&share), "submerged share {share}");
}

#[test]
fn heavy_crate_above_the_water() {
    let mut sim = pool(16);
    run(&mut sim, 300);
    let surface = FLOOR + depth(&sim, None);
    act(&mut sim, place(CrateKind::Heavy, 160, surface as i32 + 20));
    run(&mut sim, 600);
    let gap = crate_gap(&sim, 0);
    assert!(gap <= 2.0, "{gap} cells above the floor");
}

/// "Below the surface", and the other places that are not free.
#[test]
fn crate_only_where_the_square_is_free() {
    let mut sim = pool(16);
    run(&mut sim, 60);
    refuse(&mut sim, 160, 80, Refusal::NotFree);
    let surface = (FLOOR + depth(&sim, None)) as i32;
    refuse(&mut sim, 160, surface + 4, Refusal::NotFree);

    let mut level = flat(512, 256, 64);
    level.walkers = vec![Vector::new(60.0, 64.0)];
    level.catapult = Some((300, 100));
    let mut sim = start(&level);
    refuse(&mut sim, 60, 74, Refusal::NotFree); // a walker
    refuse(&mut sim, 120, 69, Refusal::NotFree); // one row of ground
    refuse(&mut sim, 270, 103, Refusal::NotFree); // the arm
    refuse(&mut sim, 5, 100, Refusal::NotFree); // the edge of the level
    refuse(&mut sim, i32::MAX, i32::MIN, Refusal::NotFree);
    act(&mut sim, place(CrateKind::Light, 120, 70));
    refuse(&mut sim, 131, 81, Refusal::NotFree); // another crate
    act(&mut sim, place(CrateKind::Light, 132, 70));

    // Two in one tick: the second has to see the first.
    let same = place(CrateKind::Heavy, 200, 100);
    let report = step(&mut sim, &[same, same]);
    assert_eq!(report.refused, vec![(1, Refusal::NotFree)]);
}

#[test]
fn crate_limit_holds() {
    let mut sim = start(&flat(512, 256, 16));
    for i in 0..MAX_CRATES as i32 {
        act(&mut sim, place(CrateKind::Light, 20 + 13 * i, 22));
    }
    refuse(&mut sim, 200, 200, Refusal::CrateLimit);
}
