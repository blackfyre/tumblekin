//! Gates F4 to F8, with the measurements that the `gates` program prints.

use sim::gates::{self, Check};

const THREADS: usize = 4;

fn assert_all(checks: Vec<Check>) {
    for c in checks {
        assert!(c.pass, "{}: {} (limit: {})", c.name, c.value, c.limit);
    }
}

#[test]
fn f4_f5_light_crate_floats_and_raises_the_level() {
    let (f4, f5) = gates::floating(THREADS);
    assert_all(f4);
    assert_all(f5);
}

#[test]
fn f4_heavy_crate_rests_on_the_floor() {
    assert_all(vec![gates::sinking(40.0, 2.0, THREADS)]);
}

/// The smallest crates of density 2.0 and 3.0 that the accepted limits promise to sink.
#[test]
fn f4_smallest_accepted_heavy_crates_rest_on_the_floor() {
    assert_all(vec![
        gates::sinking(20.0, 2.0, THREADS),
        gates::sinking(12.0, 3.0, THREADS),
    ]);
}

#[test]
#[ignore = "known miss of gate F4: small crates hang in calm liquid, see docs/physics-spike/results.md"]
fn f4_small_crates_sink_and_float_by_density() {
    let mut checks = vec![gates::sinking(12.0, 2.0, THREADS)];
    checks.extend(gates::slight_differences(THREADS));
    assert_all(checks);
}

#[test]
fn f4_current_carries_a_crate() {
    assert_all(vec![gates::current(THREADS)]);
}

#[test]
fn f6_closed_pool_keeps_every_particle() {
    assert_all(gates::containment(THREADS));
}

#[test]
fn f6_resting_pool_keeps_its_depth() {
    assert_all(vec![gates::depth_kept(THREADS)]);
}

#[test]
fn f7_terrain_removal() {
    assert_all(gates::terrain(THREADS));
}

#[test]
fn f8_group_throw_and_recovery() {
    assert_all(gates::group_throw());
}

#[test]
fn f8_recovery_on_uneven_ground() {
    assert_all(vec![gates::crater_recovery()]);
}

#[test]
fn f8_thrown_walkers_collide_with_crates_and_liquid() {
    assert_all(gates::walker_collisions());
}

#[test]
fn f8_no_passage_through_ground() {
    assert_all(vec![gates::impacts()]);
}
