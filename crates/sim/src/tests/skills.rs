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
        for skill in [Skill::Dig, Skill::Bridge, Skill::Block, Skill::Tunnel] {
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

/// "Learnt in any state", "Learnt twice", and the part of "Several learnt skills" that Swim has.
#[test]
fn learnt_in_any_state() {
    let mut level = pool_level(16);
    level.walkers = vec![
        Vector::new(300.0, 8.0),
        Vector::new(320.0, 8.0),
        Vector::new(160.0, 145.0),
        Vector::new(340.0, 8.0),
    ];
    level.ground.push((290..310, 2..8, Earth));
    level.ground.push((440..448, 8..60, Rock));
    let mut sim = Simulation::new(&level, 0, THREADS);
    run(&mut sim, 200);
    sim.walkers[0].feet.x = 300.0;
    sim.throw(1, Vector::new(0.0, 100.0));
    act(&mut sim, assign(0, Skill::Dig));
    let is_afloat = |w: &Walker| matches!(w.state, State::Body { afloat: true, .. });
    assert!(is_body(walker(&sim, 1)) && !is_afloat(walker(&sim, 1)));
    assert!(is_afloat(walker(&sim, 2)));
    let report = step(&mut sim, &[0, 1, 2].map(|id| assign(id, Skill::Swim)));
    assert_eq!(report.refused, vec![]);
    let can_swim: Vec<bool> = sim.walkers().iter().map(Walker::can_swim).collect();
    assert_eq!(can_swim, [true, true, true, false]);
    assert!(matches!(walker(&sim, 0).state, State::Dig { .. }));
    assert!(is_body(walker(&sim, 1)));

    for id in 0..3 {
        let refused = step(&mut sim, &[assign(id, Skill::Swim)]).refused;
        assert_eq!(refused, vec![(0, Refusal::NotPossible)]);
    }
    run(&mut sim, 60);
    let digger = walker(&sim, 0);
    assert!(digger.can_swim() && !matches!(digger.state, State::Dig { .. }));
}

/// "Learnt twice": the refused assignment leaves the state as it was.
#[test]
fn learning_twice_changes_nothing() {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(60.0, 64.0)];
    let (mut one, mut two) = (start(&level), start(&level));
    act(&mut one, assign(0, Skill::Swim));
    act(&mut two, assign(0, Skill::Swim));
    let refused = step(&mut two, &[assign(0, Skill::Swim)]).refused;
    assert_eq!(refused, vec![(0, Refusal::NotPossible)]);
    run(&mut one, 1);
    assert_eq!(one.hash(), two.hash());
    let mut without = start(&level);
    run(&mut without, 2);
    assert_ne!(one.hash(), without.hash());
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

/// Whether any part of a walker's outline is more than a cell deep in ground.
fn in_ground(sim: &Simulation) -> bool {
    sim.walkers().iter().any(|walker| {
        let middle = sim.walker_pose(walker).translation;
        sim.terrain().solid_at(middle) || sim.terrain().solid_at(walker.feet + Vector::Y * 1.5)
    })
}

/// "Somebody below the next step": at any distance the bridge never shuts a walker in.
#[test]
fn bridge_does_not_trap_a_blocking_walker() {
    for gap in 7..=20 {
        let mut level = flat(512, 256, 64);
        level.walkers = vec![
            Vector::new(230.0, 64.0),
            Vector::new(230.0 - gap as f32, 64.0),
        ];
        let mut sim = start(&level);
        run(&mut sim, 1);
        act(&mut sim, assign(0, Skill::Block));
        act(&mut sim, assign(1, Skill::Bridge));
        for _ in 0..700 {
            run(&mut sim, 1);
            assert!(!sim.walkers().iter().any(is_body), "gap {gap}");
        }
        assert!(!in_ground(&sim), "gap {gap}");
    }
}

#[test]
fn bridge_in_a_crowd_traps_nobody() {
    for shift in 0..4 {
        let mut level = flat(256, 256, 64);
        level.ground.push((0..40, 64..200, Earth));
        level.ground.push((200..256, 64..200, Earth));
        level.walkers = (0..30)
            .map(|i| Vector::new(50.0 + 4.7 * i as f32 + shift as f32, 64.0))
            .collect();
        let mut sim = start(&level);
        run(&mut sim, 20);
        act(&mut sim, assign(12, Skill::Bridge));
        for tick in 0..1800 {
            run(&mut sim, 1);
            let bodies = sim.walkers().iter().filter(|w| is_body(w)).count();
            assert_eq!(bodies, 0, "shift {shift}, tick {tick}");
        }
        assert!(!in_ground(&sim), "shift {shift}");
        let built = sim.terrain().cells().contains(&Material::Bridge);
        assert!(built, "shift {shift}: no step was laid");
    }
}

/// "Steady crowd": walkers turn round before the next step, so the builder is not held up.
#[test]
fn steady_crowd_does_not_stop_the_builder() {
    for from in [150.0, 160.0, 170.0] {
        let mut level = flat(256, 256, 64);
        level.ground.push((0..20, 64..200, Earth));
        level.ground.push((200..256, 64..200, Earth));
        level.hatch = Some(Vector::new(40.0, 64.0));
        let mut sim = start(&level);
        let (mut held, mut before) = (0, None);
        for tick in 0..2400 {
            let spawn = tick % 30 == 0 && tick < 900;
            step(&mut sim, if spawn { &[Action::Spawn] } else { &[] });
            // Near the wall, the crowd comes back at once.
            if walker(&sim, 0).feet.x >= from && before.is_none() && tick < 400 {
                act(&mut sim, assign(0, Skill::Bridge));
            }
            let now = walker(&sim, 0).state;
            held += u32::from(matches!(now, State::Bridge { .. }) && before == Some(now));
            before = matches!(now, State::Bridge { .. }).then_some(now);
            assert!(
                !sim.walkers().iter().any(is_body),
                "from {from}, tick {tick}"
            );
        }
        assert!(held <= 60, "from {from}: waited {held} ticks");
        let built = sim.terrain().cells().iter();
        assert!(built.filter(|c| **c == Material::Bridge).count() > 60);
    }
}

/// "Shut in before the builder": a walker goes to and fro between a wall and the steps, always in
/// the place of the next step. The builder gives up after 300 ticks.
#[test]
fn builder_does_not_wait_for_ever() {
    let mut longest = 0;
    for (wall, behind) in (20..=30).flat_map(|wall| (30..=40).map(move |b| (wall, b))) {
        let mut level = flat(300, 256, 64);
        level.ground.push((0..6, 64..120, Rock));
        level.ground.push((108 + wall..118 + wall, 64..104, Earth));
        level.walkers = [0, behind]
            .map(|b| Vector::new(70.0 - b as f32, 64.0))
            .to_vec();
        let mut sim = start(&level);
        while walker(&sim, 0).feet.x < 108.0 {
            run(&mut sim, 1);
        }
        act(&mut sim, assign(0, Skill::Bridge));
        for _ in 0..1200 {
            run(&mut sim, 1);
            if let State::Bridge { waited, .. } = walker(&sim, 0).state {
                longest = longest.max(waited);
            }
        }
        let now = walker(&sim, 0).state;
        assert!(
            !matches!(now, State::Bridge { .. }),
            "wall {wall}, {behind} behind"
        );
    }
    assert_eq!(longest, 299, "one of these cases waits until the end");
}

/// "Turns the crowd" also holds for a walker that bridges.
#[test]
fn bridging_walker_turns_at_a_blocking_one() {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(130.0, 64.0), Vector::new(114.0, 64.0)];
    let mut sim = start(&level);
    run(&mut sim, 1);
    act(&mut sim, assign(0, Skill::Block));
    act(&mut sim, assign(1, Skill::Bridge));
    for _ in 0..240 {
        run(&mut sim, 1);
        assert!(walker(&sim, 1).feet.x < 130.0);
    }
    assert_eq!(walker(&sim, 1).facing, Facing::Left);
    assert_eq!(walker(&sim, 0).state, State::Block);
}

/// "Bridge on the catapult": no step is built in the place of the resting arm.
#[test]
fn no_bridge_on_the_arm() {
    let mut level = flat(512, 256, 64);
    level.catapult = Some((200, 72));
    level.walkers = vec![Vector::new(150.0, 74.0)];
    let mut sim = start(&level);
    run(&mut sim, 2);
    act(&mut sim, assign(0, Skill::Bridge));
    let mut turned = false;
    for _ in 0..60 {
        run(&mut sim, 1);
        // It is in the bucket, so it turns again at the outer end.
        turned |= walker(&sim, 0).facing == Facing::Left;
    }
    assert!(turned);
    assert_eq!(walker(&sim, 0).state, State::Walk);
    assert!(!sim.terrain().cells().contains(&Material::Bridge));
}

/// "Liquid moves it": a blocking walker does not hold its place against a flood.
#[test]
fn liquid_moves_a_blocking_walker() {
    let mut sim = Simulation::new(&pool_level(16), 0, THREADS);
    let liquid = std::mem::replace(&mut sim.liquid, crate::Liquid::new(vec![]));
    sim.add_walker(Vector::new(160.0, FLOOR));
    run(&mut sim, 2);
    act(&mut sim, assign(0, Skill::Block));
    run(&mut sim, 5);
    assert_eq!(walker(&sim, 0).state, State::Block);
    sim.liquid = liquid;
    run(&mut sim, 5);
    assert!(is_body(walker(&sim, 0)));
}
