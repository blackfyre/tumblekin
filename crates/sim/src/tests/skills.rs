//! `walker-skills`, without the scenarios about the pointer.

use super::*;
use crate::simulation::Refusal;
use crate::terrain::Material;
use crate::walker::{Facing, Skill};

fn assign(walker: u32, skill: Skill) -> Action {
    Action::Assign { walker, skill }
}

#[test]
fn valid_assignment() {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(60.0, 64.0), Vector::new(61.0, 64.0)];
    let mut sim = start(&level);
    run(&mut sim, 5);
    act(&mut sim, assign(1, Skill::Dig));
    assert!(matches!(walker(&sim, 1).state, State::Dig { .. }));
    assert_eq!(walker(&sim, 0).state, State::Walk);
}

#[test]
fn refused_assignment() {
    let refused = |sim: &mut Simulation, id: u32, reason: Refusal| {
        for skill in [Skill::Dig, Skill::Bridge, Skill::Block] {
            let report = step(sim, &[assign(id, skill)]);
            assert_eq!(report.refused, vec![(0, reason)]);
        }
    };
    let mut level = pool_level(16);
    let place = |x: f32, y: f32| Vector::new(x, y);
    level.walkers = vec![place(300.0, 100.0), place(320.0, 60.0), place(160.0, 145.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    sim.throw(1, Vector::ZERO);
    run(&mut sim, 1);
    assert!(matches!(walker(&sim, 0).state, State::Fall { .. }));
    refused(&mut sim, 0, Refusal::NotOnGround);
    refused(&mut sim, 1, Refusal::NotOnGround);
    run(&mut sim, 200);
    let State::Body { afloat: true, .. } = walker(&sim, 2).state else {
        panic!("not afloat: {:?}", walker(&sim, 2));
    };
    refused(&mut sim, 2, Refusal::NotOnGround);
    refused(&mut sim, 99, Refusal::NoSuchWalker);
    // The ground at the bottom is rock.
    assert_eq!(walker(&sim, 0).feet.y, 8.0);
    let report = step(&mut sim, &[assign(0, Skill::Dig)]);
    assert_eq!(report.refused, vec![(0, Refusal::NotPossible)]);
    assert!(!matches!(walker(&sim, 0).state, State::Dig { .. }));
}

#[test]
fn breaks_through() {
    let mut level = Level::empty("floors", 256, 256);
    level.ground = vec![(0..256, 0..16, Earth), (0..256, 60..80, Earth)];
    level.walkers = vec![Vector::new(100.0, 80.0)];
    let mut sim = start(&level);
    run(&mut sim, 1);
    act(&mut sim, assign(0, Skill::Dig));
    let mut fell = false;
    for _ in 0..240 {
        run(&mut sim, 1);
        fell |= matches!(walker(&sim, 0).state, State::Fall { .. });
    }
    assert!(fell);
    let walker = walker(&sim, 0);
    assert_eq!((walker.state, walker.feet.y), (State::Walk, 16.0));
}

#[test]
fn digs_down_to_rock() {
    let mut level = flat(256, 256, 64);
    level.ground.push((0..256, 0..40, Rock));
    level.walkers = vec![Vector::new(100.0, 64.0)];
    let mut sim = start(&level);
    run(&mut sim, 1);
    act(&mut sim, assign(0, Skill::Dig));
    run(&mut sim, 200);
    let walker = walker(&sim, 0);
    assert_eq!(walker.feet.y, 40.0);
    assert!(matches!(walker.state, State::Walk | State::Stand));
    let rock = sim
        .terrain()
        .cells()
        .iter()
        .filter(|c| **c == Material::Rock);
    assert_eq!(rock.count(), 256 * 40);
}

fn bridge_cells(sim: &Simulation) -> usize {
    let cells = sim.terrain().cells().iter();
    cells.filter(|cell| **cell == Material::Bridge).count()
}

#[test]
fn complete_bridge() {
    for facing in [Facing::Right, Facing::Left] {
        let mut level = flat(512, 256, 64);
        level.walkers = vec![Vector::new(256.0, 64.0)];
        let mut sim = start(&level);
        sim.walkers[0].facing = facing;
        run(&mut sim, 2);
        act(&mut sim, assign(0, Skill::Bridge));
        run(&mut sim, 12 * 48 - 1);
        assert_eq!(bridge_cells(&sim), 12 * 12); // 12 steps of 6 × 2 cells
        let builder = walker(&sim, 0);
        assert_eq!((builder.state, builder.facing), (State::Walk, facing));
        assert_eq!(builder.feet.y, 64.0 + 24.0);

        // Another walker goes up all 12 steps.
        let side = if facing == Facing::Right { -20.0 } else { 20.0 };
        sim.add_walker(Vector::new(256.0 + side, 64.0));
        sim.walkers[1].facing = facing;
        let highest = (0..200)
            .map(|_| {
                run(&mut sim, 1);
                walker(&sim, 1).feet.y
            })
            .fold(0.0, f32::max);
        assert_eq!(highest, 88.0, "{facing:?}");
    }
}

#[test]
fn blocked_bridge() {
    let mut level = flat(256, 256, 64);
    level.ground.push((120..256, 64..200, Earth));
    level.walkers = vec![Vector::new(100.0, 64.0)];
    let mut sim = start(&level);
    run(&mut sim, 1);
    act(&mut sim, assign(0, Skill::Bridge));
    run(&mut sim, 48 * 5);
    let cells = bridge_cells(&sim);
    assert!((12..12 * 12).contains(&cells), "{cells} cells");
    let walker = walker(&sim, 0);
    assert_eq!((walker.state, walker.facing), (State::Walk, Facing::Left));
    run(&mut sim, 48 * 3);
    assert_eq!(bridge_cells(&sim), cells);
}

/// Liquid that a new step would enclose goes to the nearest free place.
#[test]
fn bridge_in_shallow_liquid() {
    let mut level = flat(256, 256, 64);
    level.ground.push((0..256, 64..90, Rock));
    level.ground.push((60..200, 64..90, Material::Empty));
    level.liquid = lattice(Vector::new(60.0, 64.0), 70, 1);
    level.walkers = vec![Vector::new(100.0, 64.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    run(&mut sim, 1);
    act(&mut sim, assign(0, Skill::Bridge));
    for _ in 0..200 {
        run(&mut sim, 1);
        for p in sim.liquid().positions() {
            assert!(!sim.terrain().solid_at(*p), "in the bridge at {p}");
        }
    }
    assert!(bridge_cells(&sim) >= 24);
    assert_eq!(sim.liquid().positions().len(), 70);
}

fn with_a_blocker() -> Simulation {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(120.0, 64.0), Vector::new(80.0, 64.0)];
    let mut sim = start(&level);
    run(&mut sim, 1);
    act(&mut sim, assign(0, Skill::Block));
    sim
}

#[test]
fn turns_the_crowd() {
    let mut sim = with_a_blocker();
    let x = walker(&sim, 0).feet.x;
    run(&mut sim, 100);
    assert_eq!(walker(&sim, 0).feet.x, x);
    let other = walker(&sim, 1);
    assert_eq!(other.facing, Facing::Left);
    assert!(other.feet.x < x - 6.0);
    // Released, it walks on.
    act(&mut sim, Action::Release { walker: 0 });
    run(&mut sim, 10);
    assert_eq!(walker(&sim, 0).state, State::Walk);
    let report = step(&mut sim, &[Action::Release { walker: 0 }]);
    assert_eq!(report.refused, vec![(0, Refusal::NotPossible)]);
}

#[test]
fn ground_removed_below_a_blocker() {
    let mut sim = with_a_blocker();
    let carve = Action::Carve {
        x: 120,
        y: 60,
        radius: 16,
    };
    act(&mut sim, carve);
    assert!(matches!(walker(&sim, 0).state, State::Fall { .. }));
    run(&mut sim, 60);
    assert_eq!(walker(&sim, 0).state, State::Walk);
}

/// "A body or liquid moves it": a crate that falls on a blocker ends its skill.
#[test]
fn crate_moves_a_blocker() {
    let mut sim = with_a_blocker();
    sim.add_crate(Vector::new(121.0, 100.0), 12.0, 3.0);
    run(&mut sim, 40);
    assert!(is_body(walker(&sim, 0)), "{:?}", walker(&sim, 0));
}
