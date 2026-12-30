//! `walker-behaviour`. `super::step` checks "Count adds up" after every tick of every test.

use super::*;
use crate::simulation::{CrateKind, GRAVITY, MAX_WALKERS, Refusal};
use crate::walker::{Cause, Facing};

/// Flat ground at 64, with a block of this height from 100 on, and a walker before it.
fn before_a_step(height: usize) -> Simulation {
    let mut level = flat(256, 256, 64);
    level.ground.push((100..256, 64..64 + height, Earth));
    level.walkers = vec![Vector::new(80.0, 64.0)];
    start(&level)
}

#[test]
fn low_step() {
    let mut sim = before_a_step(4);
    run(&mut sim, 100);
    let walker = walker(&sim, 0);
    assert_eq!((walker.feet.y, walker.facing), (68.0, Facing::Right));
    assert!(walker.feet.x > 110.0);
}

#[test]
fn wall() {
    let mut sim = before_a_step(5);
    for _ in 0..100 {
        run(&mut sim, 1);
        // The outline, 3 cells to each side, never reaches into the wall.
        assert!(walker(&sim, 0).feet.x <= 97.0);
    }
    let walker = walker(&sim, 0);
    assert_eq!((walker.feet.y, walker.facing), (64.0, Facing::Left));
    assert!(walker.feet.x < 70.0);
}

#[test]
fn edge() {
    let mut level = flat(256, 256, 64);
    level.ground.push((0..100, 64..104, Earth));
    level.walkers = vec![Vector::new(80.0, 104.0)];
    let mut sim = start(&level);
    let mut fell = false;
    for _ in 0..150 {
        run(&mut sim, 1);
        fell |= matches!(walker(&sim, 0).state, State::Fall { .. });
    }
    let walker = walker(&sim, 0);
    assert!(fell);
    assert_eq!((walker.feet.y, walker.facing), (64.0, Facing::Right));
    assert!(walker.feet.x > 110.0);
}

/// In a gap narrower than its body, a walker stands still instead of turning in every tick.
#[test]
fn narrow_gap() {
    let mut level = flat(256, 256, 64);
    level.ground.push((0..256, 64..84, Earth));
    level.ground.push((98..103, 64..84, crate::Material::Empty));
    level.walkers = vec![Vector::new(100.5, 64.0)];
    let mut sim = start(&level);
    run(&mut sim, 60);
    let walker = walker(&sim, 0);
    assert_eq!((walker.state, walker.facing), (State::Stand, Facing::Right));
}

/// Lets a walker land at this speed. Returns how it was lost, if it was.
fn land(speed: f32, thrown: bool) -> Option<Cause> {
    let mut level = flat(256, 512, 64);
    let height = speed * speed / (2.0 * GRAVITY);
    level.walkers = vec![Vector::new(100.0, 64.0 + height)];
    let mut sim = start(&level);
    if thrown {
        sim.throw(0, Vector::ZERO);
    }
    let reports = run(&mut sim, 240);
    let lost = reports.iter().flat_map(|report| &report.lost);
    let causes: Vec<Cause> = lost.map(|loss| loss.cause).collect();
    assert_eq!(causes.len() as u32, sim.lost());
    causes.first().copied()
}

#[test]
fn survivable_landing() {
    assert_eq!(land(200.0, false), None);
    assert_eq!(land(200.0, true), None);
}

#[test]
fn deadly_landing() {
    assert_eq!(land(215.0, false), Some(Cause::Impact));
    assert_eq!(land(215.0, true), Some(Cause::Impact));
}

/// Where the line between the two runs, for a fall from rest.
#[test]
fn deadly_height() {
    let fall = |cells: f32| land((2.0 * GRAVITY * cells).sqrt(), false);
    assert_eq!(fall(136.0), None);
    assert_eq!(fall(137.0), Some(Cause::Impact));
}

/// A walker that liquid rising from both sides has covered.
fn drowning() -> Simulation {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(160.0, FLOOR)];
    Simulation::new(&level, 0, THREADS)
}

#[test]
fn submerged_too_long() {
    let mut sim = drowning();
    run(&mut sim, 299);
    assert_eq!(walker(&sim, 0).under, 299);
    let report = step(&mut sim, &[]);
    assert_eq!(report.lost[0].cause, Cause::Drowned);
    assert_eq!(sim.lost(), 1);
}

#[test]
fn comes_up_for_air() {
    let mut sim = drowning();
    run(&mut sim, 299);
    let liquid = std::mem::replace(&mut sim.liquid, crate::Liquid::new(vec![]));
    run(&mut sim, 1);
    assert_eq!(walker(&sim, 0).under, 0);
    sim.liquid = liquid;
    // With the old count it would be lost in the next tick.
    run(&mut sim, 299);
    assert_eq!(sim.lost(), 0);
}

/// "Held under a ceiling": the ceiling does not hide the water round the head.
#[test]
fn drowns_below_a_ceiling() {
    for gap in [0.2, 1.0, 3.0] {
        let mut level = pool_level(16);
        level.ground.push((90..230, 90..110, Rock));
        level
            .liquid
            .retain(|p| !((89.0..231.0).contains(&p.x) && (89.0..111.0).contains(&p.y)));
        level.walkers = vec![Vector::new(160.0, 80.0 - gap)];
        let mut sim = Simulation::new(&level, 0, THREADS);
        let reports = run(&mut sim, 600);
        let lost = reports.iter().flat_map(|report| &report.lost);
        let causes: Vec<Cause> = lost.map(|loss| loss.cause).collect();
        assert_eq!(causes, [Cause::Drowned], "gap {gap}");
    }
}

/// "Buried under crates": a crate on the head pushes the liquid away, but gives no air.
#[test]
fn drowns_below_crates() {
    let mut level = Level::empty("shaft", 256, 256);
    level.ground = vec![
        (0..256, 0..200, Rock),
        (120..134, 40..200, crate::Material::Empty),
    ];
    level.walkers = vec![Vector::new(127.0, 40.0)];
    level.crates = [58.0, 71.0, 84.0]
        .map(|y| crate::level::CrateSpec {
            centre: Vector::new(127.0, y),
            size: 12.0,
            density: 2.0,
        })
        .to_vec();
    level.liquid = lattice(Vector::new(120.0, 92.0), 7, 40);
    let mut sim = Simulation::new(&level, 0, THREADS);
    let reports = run(&mut sim, 900);
    let lost = reports.iter().flat_map(|report| &report.lost);
    let causes: Vec<Cause> = lost.map(|loss| loss.cause).collect();
    assert_eq!(causes, [Cause::Drowned]);
}

/// Runs until a drowning would have happened, and expects that nobody drowns.
fn breathes(level: &Level, case: &str, actions: impl Fn(u32) -> Vec<Action>) {
    let mut sim = Simulation::new(level, 0, THREADS);
    for tick in 0..450 {
        step(&mut sim, &actions(tick));
    }
    assert_eq!(sim.lost(), 0, "{case}");
}

/// "Air beside liquid": neither the ceiling of a tunnel nor a wall lets liquid through, however
/// thin they are.
#[test]
fn breathes_behind_thin_ground() {
    for height in 10..=16 {
        let mut level = Level::empty("tunnel", 256, 256);
        let roof = 60 + height;
        level.ground = vec![
            (0..256, 0..60, Rock),
            (0..256, roof..roof + 1, Rock),
            (0..40, 60..200, Rock),
            (216..256, 60..200, Rock),
        ];
        level.liquid = lattice(Vector::new(40.0, roof as f32 + 1.0), 88, 15);
        level.walkers = vec![Vector::new(100.0, 60.0)];
        breathes(&level, &format!("tunnel {height} high"), |_| vec![]);
    }
    let mut level = Level::empty("wall", 256, 256);
    level.ground = vec![
        (0..256, 0..60, Rock),
        (120..121, 60..200, Rock),
        (240..256, 60..200, Rock),
    ];
    level.liquid = lattice(Vector::new(121.0, 60.0), 59, 20);
    level.walkers = vec![Vector::new(118.0, 60.0)];
    let skill = crate::Skill::Block;
    breathes(&level, "wall", |tick| match tick {
        1 => vec![Action::Assign { walker: 0, skill }],
        _ => vec![],
    });
}

/// "Air beside liquid": a thin stream that falls on a walker leaves it air.
#[test]
fn breathes_in_a_stream() {
    let mut level = flat(512, 256, 40);
    level.walkers = vec![Vector::new(256.0, 40.0)];
    let skill = crate::Skill::Block;
    breathes(&level, "stream", |tick| match tick {
        5 => vec![Action::Assign { walker: 0, skill }],
        _ if tick >= 20 && tick % 4 == 0 => vec![Action::Pour { x: 258, y: 70 }],
        _ => vec![],
    });
}

/// "Under water": a walker paddles up from the floor of a pool 80 cells deep and from a plunge.
#[test]
fn paddles_up() {
    let mut level = pool_level(16);
    level.liquid.truncate(POOL_WIDTH / 2 * 40);
    level.walkers = vec![Vector::new(120.0, FLOOR), Vector::new(200.0, 160.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    sim.throw(1, Vector::new(0.0, -300.0));
    let mut longest = 0;
    for _ in 0..590 {
        run(&mut sim, 1);
        longest = sim.walkers().iter().fold(longest, |t, w| t.max(w.under));
    }
    assert_eq!(sim.lost(), 0);
    assert!(longest > 60, "never under water: {longest}");
    for walker in sim.walkers() {
        assert_eq!(walker.under, 0);
        assert!(walker.feet.y > FLOOR + 60.0, "{walker:?}");
    }
}

/// A walker that falls into deep water floats with its head above the surface.
#[test]
fn floats_after_falling_in() {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(160.0, 160.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    run(&mut sim, 600);
    let walker = walker(&sim, 0);
    let State::Body { afloat, .. } = walker.state else {
        panic!("{walker:?}");
    };
    assert!(afloat);
    assert!(walker.feet.y > FLOOR + 80.0, "{walker:?}");
}

/// A walker that floats in a calm, deep pool.
fn afloat() -> Simulation {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(160.0, 141.0)];
    Simulation::new(&level, 0, THREADS)
}

fn floats(sim: &Simulation) -> bool {
    let feet = walker(sim, 0).feet;
    let surface = sim.gauge.surface(feet).map(|(surface, _)| surface);
    is_body(walker(sim, 0)) && surface.is_some_and(|surface| surface - feet.y >= 3.0)
}

/// Advances until the walker has tired for so many ticks.
fn tire(sim: &mut Simulation, ticks: u32) {
    while walker(sim, 0).tired < ticks {
        let lost = step(sim, &[]).lost;
        assert_eq!(lost, vec![]);
        assert!(sim.tick() < 3000, "{:?}", walker(sim, 0));
    }
}

/// "Left alone".
#[test]
fn tires_when_left_alone() {
    let mut sim = afloat();
    let mut ticks = 0;
    let loss = loop {
        let report = step(&mut sim, &[]);
        if let [loss] = report.lost[..] {
            break loss;
        }
        ticks += u32::from(floats(&sim));
        assert!(ticks < 600 && walker(&sim, 0).under < 60);
    };
    assert_eq!((ticks, loss.cause), (599, Cause::Tired));
}

/// "Bobbing": the count never restarts, and it stands still above the surface.
#[test]
fn bobbing_does_not_rest() {
    let mut sim = afloat();
    run(&mut sim, 60);
    let (mut before, mut dry) = (walker(&sim, 0).tired, 0);
    for tick in 0..500 {
        if tick % 100 == 0 {
            let State::Body { body, .. } = walker(&sim, 0).state else {
                panic!("not a body");
            };
            sim.world.bodies[body].set_linvel(Vector::new(0.0, 90.0), true);
        }
        run(&mut sim, 1);
        let now = walker(&sim, 0).tired;
        assert_eq!(now - before, u32::from(floats(&sim)), "in tick {tick}");
        before = now;
        dry += u32::from(!floats(&sim));
    }
    assert!(dry > 100, "above the surface for only {dry} ticks");
    let reports = run(&mut sim, 600);
    let causes: Vec<Cause> = reports
        .iter()
        .flat_map(|r| &r.lost)
        .map(|l| l.cause)
        .collect();
    assert_eq!(causes, [Cause::Tired]);
}

/// "Saved in time".
#[test]
fn swim_saves_a_tired_walker() {
    let mut sim = afloat();
    tire(&mut sim, 590);
    let skill = crate::Skill::Swim;
    act(&mut sim, Action::Assign { walker: 0, skill });
    run(&mut sim, 1200);
    assert_eq!((walker(&sim, 0).tired, sim.lost()), (0, 0));
}

/// "On its feet": the count goes on until the walker stands, and then restarts.
#[test]
fn rests_on_its_feet() {
    let mut sim = afloat();
    tire(&mut sim, 500);
    sim.liquid = crate::Liquid::new(vec![]);
    while walker(&sim, 0).state != State::Walk {
        assert_eq!(walker(&sim, 0).tired, 500);
        run(&mut sim, 1);
    }
    run(&mut sim, 10);
    assert_eq!(walker(&sim, 0).tired, 0);
    let shallower = lattice(Vector::new(LEFT, FLOOR), POOL_WIDTH / 2, 15);
    sim.liquid = crate::Liquid::new(shallower);
    tire(&mut sim, 599);
    assert_eq!(step(&mut sim, &[]).lost[0].cause, Cause::Tired);
}

/// "Shallow water": in liquid 6.5 cells deep a thrown walker floats, but does not tire.
#[test]
fn does_not_tire_in_shallow_water() {
    for x in [60.0, 128.0, 190.0] {
        let mut level = Level::empty("puddle", 256, 128);
        level.ground = vec![
            (0..256, 0..32, Earth),
            (0..40, 32..128, Earth),
            (216..256, 32..128, Earth),
        ];
        level.liquid = lattice(Vector::new(40.0, 32.0), 88, 4);
        level.liquid.truncate(286); // 6.5 cells on a width of 176
        level.walkers = vec![Vector::new(x, 50.0)];
        let mut sim = Simulation::new(&level, 0, THREADS);
        sim.throw(0, Vector::ZERO);
        let (mut ticks, mut waves) = (0, 0);
        for _ in 0..2000 {
            run(&mut sim, 1);
            ticks += u32::from(floats(&sim));
            if sim.tick() == 1000 {
                waves = walker(&sim, 0).tired;
            }
        }
        // The waves of its fall are deeper for a moment. In calm liquid the count stands still.
        let tired = walker(&sim, 0).tired;
        assert!(ticks >= 1900 && waves < 200, "{ticks}, {waves}");
        assert_eq!(tired, waves);
    }
}

#[test]
fn swept_away() {
    let mut level = pool_level(4);
    level.width = 1024;
    level.ground = vec![
        (0..1024, 0..POOL_FLOOR, Earth),
        (56..60, POOL_FLOOR..320, Earth),
        (260..264, POOL_FLOOR..320, Earth),
    ];
    level.walkers = vec![Vector::new(340.0, FLOOR)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    sim.walkers[0].facing = Facing::Left; // walks towards the dam
    let carve = |y| Action::Carve {
        x: 262,
        y,
        radius: 32,
    };
    step(&mut sim, &[carve(60), carve(110)]);
    let mut caught = None;
    let mut furthest = 0f32;
    for _ in 0..240 {
        run(&mut sim, 1);
        let walker = walker(&sim, 0);
        if caught.is_none() && is_body(walker) {
            caught = Some(walker.feet.x);
        }
        furthest = furthest.max(walker.feet.x);
    }
    let caught = caught.expect("the liquid never carried the walker");
    assert!(furthest > caught + 20.0, "from {caught} only to {furthest}");
}

/// A walker at the waterline changes its state once, not in every tick.
#[test]
fn no_flicker_at_the_waterline() {
    for depth in [2usize, 4, 5, 6, 8] {
        let mut level = Level::empty("puddle", 256, 128);
        level.ground = vec![
            (0..256, 0..32, Earth),
            (0..40, 32..128, Earth),
            (216..256, 32..128, Earth),
        ];
        let count = 88 * depth / 2;
        level.liquid = lattice(Vector::new(40.0, 32.0), 88, depth.div_ceil(2));
        level.liquid.truncate(count);
        level.walkers = vec![Vector::new(128.0, 32.0)];
        let mut sim = Simulation::new(&level, 0, THREADS);
        run(&mut sim, 120);
        let (mut changes, mut before) = (0, is_body(walker(&sim, 0)));
        for _ in 0..200 {
            run(&mut sim, 1);
            let now = is_body(walker(&sim, 0));
            changes += u32::from(now != before);
            before = now;
        }
        assert!(changes <= 2, "{changes} changes at depth {depth}");
    }
}

#[test]
fn reaches_the_exit() {
    let mut level = flat(256, 256, 64);
    level.hatch = Some(Vector::new(60.0, 80.0));
    level.exit = Some(Vector::new(160.0, 64.0));
    let mut sim = start(&level);
    act(&mut sim, Action::Spawn);
    act(&mut sim, Action::Spawn);
    let reports = run(&mut sim, 300);
    let rescued: Vec<u32> = reports.into_iter().flat_map(|r| r.rescued).collect();
    assert_eq!(rescued, [0, 1]);
    assert_eq!((sim.rescued(), sim.lost(), sim.walkers().len()), (2, 0, 0));
}

/// "Under its own control": the exit does not take a walker that is a body.
#[test]
fn exit_ignores_bodies() {
    let mut level = flat(256, 256, 64);
    level.exit = Some(Vector::new(100.0, 64.0));
    level.walkers = vec![Vector::new(100.0, 64.0)];
    let mut sim = start(&level);
    sim.throw(0, Vector::ZERO);
    run(&mut sim, 20);
    assert_eq!(sim.rescued(), 0);
    run(&mut sim, 120); // it gets up again
    assert_eq!(sim.rescued(), 1);
}

#[test]
fn leaves_the_level() {
    let mut level = flat(128, 128, 64);
    level.walkers = vec![Vector::new(100.0, 64.0)];
    let mut sim = start(&level);
    let reports = run(&mut sim, 300);
    let causes: Vec<Cause> = reports
        .iter()
        .flat_map(|report| &report.lost)
        .map(|loss| loss.cause)
        .collect();
    assert_eq!(causes, [Cause::LeftLevel]);
}

#[test]
fn walker_limit() {
    let mut level = flat(512, 256, 64);
    level.hatch = Some(Vector::new(60.0, 80.0));
    let mut sim = start(&level);
    for _ in 0..MAX_WALKERS {
        act(&mut sim, Action::Spawn);
    }
    let refused = step(&mut sim, &[Action::Spawn]).refused;
    assert_eq!(refused, vec![(0, Refusal::WalkerLimit)]);
    assert_eq!(sim.walkers().len(), MAX_WALKERS);
}

/// "Hatch is not free": ground, a bridge or a crate in the hatch's place refuses a spawn.
#[test]
fn spawn_needs_a_free_hatch() {
    let hatch = Vector::new(60.0, 80.0);
    let mut level = flat(256, 256, 64);
    level.hatch = Some(hatch);
    let mut sim = start(&level);
    act(&mut sim, Action::Spawn);
    act(&mut sim, Action::Spawn); // other walkers are not in the way
    run(&mut sim, 120);
    let kind = crate::CrateKind::Heavy;
    act(&mut sim, Action::Crate { kind, x: 60, y: 90 });
    let refused = step(&mut sim, &[Action::Spawn]).refused;
    assert_eq!(refused, vec![(0, Refusal::NotFree)]);
    run(&mut sim, 120); // the crate falls to the ground
    act(&mut sim, Action::Spawn);
    assert_eq!(sim.walkers().len(), 3);

    level.ground.push((58..66, 84..86, Earth));
    let mut sim = start(&level);
    let refused = step(&mut sim, &[Action::Spawn]).refused;
    assert_eq!(refused, vec![(0, Refusal::NotFree)]);
}

/// "Bridge at the hatch": no step reaches into the hatch's place, so every walker that enters
/// stays on the grid.
#[test]
fn no_bridge_through_the_hatch() {
    let mut near = 0;
    for from in 0..40 {
        let mut level = flat(256, 256, 64);
        level.ground.push((0..10, 64..200, Rock));
        level.ground.push((246..256, 64..200, Rock));
        level.hatch = Some(Vector::new(140.0, 74.0));
        level.walkers = vec![Vector::new(90.0 + from as f32, 64.0)];
        let mut sim = start(&level);
        run(&mut sim, 2);
        let skill = crate::Skill::Bridge;
        act(&mut sim, Action::Assign { walker: 0, skill });
        run(&mut sim, 700);
        let bridge = |x, y| sim.terrain().material(x, y) == crate::Material::Bridge;
        assert!(
            !(74..84).any(|y| (137..143).any(|x| bridge(x, y))),
            "{from}"
        );
        near += u32::from((66..90).any(|y| (125..155).any(|x| bridge(x, y))));
        for _ in 0..5 {
            act(&mut sim, Action::Spawn);
            run(&mut sim, 20);
        }
        run(&mut sim, 300);
        assert!(!sim.walkers().iter().any(is_body), "from {from}");
    }
    assert!(near > 20, "{near}");
}

/// Crates: a walker turns round before one, stands on one, and is moved by one that hits it.
#[test]
fn walkers_and_crates() {
    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(60.0, 64.0), Vector::new(110.0, 80.0)];
    let mut sim = start(&level);
    sim.add_crate(Vector::new(110.0, 70.0), 12.0, 3.0);
    run(&mut sim, 15);
    let on_top = walker(&sim, 1);
    assert_eq!((on_top.feet.y, is_body(on_top)), (76.0, false));
    run(&mut sim, 85);
    assert_eq!(walker(&sim, 0).facing, Facing::Left);
    assert_eq!(walker(&sim, 1).feet.y, 64.0); // walked down

    let mut level = flat(256, 256, 64);
    level.walkers = vec![Vector::new(100.0, 64.0)];
    let mut sim = start(&level);
    sim.add_crate(Vector::new(125.0, 71.0), 12.0, 3.0);
    let body = sim.crates[0].body;
    sim.world.bodies[body].set_linvel(Vector::new(-150.0, 0.0), true);
    run(&mut sim, 12);
    assert!(is_body(walker(&sim, 0)), "{:?}", walker(&sim, 0));
}

/// The outlines in the asset library and the shapes in this crate have to agree. Asset files
/// count y downwards.
#[test]
fn outlines_match_the_asset_library() {
    let points = |text: &str| -> Vec<(f32, f32)> {
        let numbers = text
            .lines()
            .filter(|line| !line.starts_with('#'))
            .flat_map(|line| line.split(['[', ']', ',', ' ']))
            .filter_map(|word| word.parse().ok());
        let numbers: Vec<f32> = numbers.collect();
        numbers.chunks(2).map(|pair| (pair[0], -pair[1])).collect()
    };
    let near = |a: f32, b: f32| (a - b).abs() < 0.002;

    let capsule = |points: &[(f32, f32)], middle: f32| {
        let (radius, half) = (crate::walker::CAPSULE_RADIUS, crate::walker::CAPSULE_HALF);
        for (x, y) in points {
            let y = y - middle;
            let d = Vector::new(*x, y - y.clamp(-half, half));
            assert!(near(d.length(), radius), "{x}, {y}");
        }
    };
    let body = points(include_str!(
        "../../../../assets/collision/walker-body.toml"
    ));
    capsule(&body, 0.0);
    assert_eq!(body.len(), 14);
    let own = points(include_str!("../../../../assets/collision/walker.toml"));
    capsule(&own, crate::walker::HEIGHT / 2.0);

    let square = points(include_str!("../../../../assets/collision/crate.toml"));
    assert_eq!(square, [(-6.0, 6.0), (6.0, 6.0), (6.0, -6.0), (-6.0, -6.0)]);

    // Every corner of the arm's outline is a corner of one of its boxes.
    let arm = points(include_str!(
        "../../../../assets/collision/catapult-arm.toml"
    ));
    assert_eq!(arm.len(), 10);
    // With an open bucket it has the same corners without those of the outer lip.
    let open = points(include_str!(
        "../../../../assets/collision/catapult-arm-open.toml"
    ));
    let [_, (lip, half), _] = crate::catapult::boxes();
    assert_eq!(open.len(), 8);
    assert!(open.iter().all(|(_, y)| *y < lip.y + half.y));
    let middle = -crate::catapult::ARM_LENGTH / 2.0;
    for (x, y) in arm.into_iter().chain(open) {
        let corner = |(centre, half): (Vector, Vector)| {
            let d = (Vector::new(x - middle, y) - centre).abs();
            near(d.x, half.x) && near(d.y, half.y)
        };
        assert!(crate::catapult::boxes().into_iter().any(corner), "{x}, {y}");
    }
}

/// "Shallow water": a walker on the ground keeps walking up to a depth of 8 cells. One that
/// lies in less than 6 cells gets up.
#[test]
fn separate_depths_for_floating_and_standing() {
    let layers = |rows: usize| crate::Liquid::new(lattice(Vector::new(40.0, 32.0), 88, rows));
    let mut level = Level::empty("puddle", 256, 128);
    level.ground = vec![
        (0..256, 0..32, Earth),
        (0..40, 32..128, Earth),
        (216..256, 32..128, Earth),
    ];
    level.walkers = vec![Vector::new(128.0, 32.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    let mut after = |rows: usize| {
        sim.liquid = layers(rows);
        run(&mut sim, 300);
        is_body(walker(&sim, 0))
    };
    assert!(!after(3), "carried away at a depth of 6");
    assert!(after(5), "not carried away at a depth of 10");
    assert!(!after(2), "did not get up at a depth of 4");
}

/// A crate in a pit that is hardly wider lies on the walker, also over its feet. As soon as there
/// is room for its feet beside the crate, it gets up there. The crate is 12 cells wide.
#[test]
fn gets_up_beside_a_crate_in_a_narrow_pit() {
    for width in 16..=18 {
        for kind in [CrateKind::Light, CrateKind::Heavy] {
            for x in (106..=94 + width).step_by(2) {
                let mut level = flat(256, 512, 64);
                let right = 100 + width as usize;
                level.ground.push((0..100, 64..110, Earth));
                level.ground.push((right..256, 64..110, Earth));
                level.walkers = vec![Vector::new(100.0 + width as f32 / 2.0, 64.0)];
                let mut sim = start(&level);
                run(&mut sim, 30);
                act(&mut sim, Action::Crate { kind, x, y: 90 });
                run(&mut sim, 1200);
                let walker = walker(&sim, 0);
                assert!(
                    !is_body(walker),
                    "{width} wide, {kind:?} at {x}: {walker:?}"
                );
            }
        }
    }
}

fn lying(sim: &Simulation) -> usize {
    sim.walkers().iter().filter(|w| is_body(w)).count()
}

/// Lets crates fall into a pit with walkers, one a second, and counts who is down after a minute.
fn in_a_pit(width: usize, count: usize, crates: &[(CrateKind, i32, i32)]) -> (Simulation, usize) {
    let mut level = flat(256, 512, 64);
    level.ground.push((0..100, 64..110, Earth));
    level.ground.push((100 + width..256, 64..110, Earth));
    let gap = (width as f32 - 6.0) / count as f32;
    level.walkers = (0..count)
        .map(|k| Vector::new(103.0 + gap * (k as f32 + 0.5), 64.0))
        .collect();
    let mut sim = start(&level);
    run(&mut sim, 30);
    for &(kind, x, y) in crates {
        act(&mut sim, Action::Crate { kind, x, y });
        run(&mut sim, 60);
    }
    run(&mut sim, 3600);
    let down = lying(&sim);
    (sim, down)
}

/// Each line fails without one of the rules: a walker pushed for good at a crate that only stood
/// beside it; one lay below a crate that did not touch it, and did not look beside it; and some pushed
/// one way for good, because others knocked them about.
#[test]
fn several_crates_hold_nobody_down() {
    use CrateKind::{Heavy, Light};
    let cases: [(usize, usize, &[_]); 3] = [
        (30, 1, &[(Light, 121, 104), (Heavy, 115, 102)]),
        (24, 1, &[(Heavy, 106, 159), (Light, 117, 146)]),
        (
            60,
            10,
            &[(Heavy, 133, 130), (Heavy, 130, 137), (Light, 141, 148)],
        ),
    ];
    for (width, count, crates) in cases {
        let (_, down) = in_a_pit(width, count, crates);
        assert_eq!(down, 0, "{width} wide");
    }
}

/// "Crate in a narrow pit": a pit of 14 cells has no room beside a crate, so it holds walkers down.
/// Without the crate they get up.
#[test]
fn walkers_in_a_narrow_pit_get_up_without_the_crate() {
    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for count in [1, 10] {
            let (mut sim, down) = in_a_pit(14, count, &[(kind, 107, 90)]);
            assert!(down > 0, "{kind:?} on {count}: nothing to free");
            let item = sim.crates.remove(0);
            sim.world.remove_body(item.body);
            run(&mut sim, 600);
            assert_eq!(lying(&sim), 0, "{kind:?} on {count}");
        }
    }
}

/// Nobody gets up below a crate that rests on it: the crate would sink and knock it down again.
/// Without a catapult, between two walls 30 cells apart.
#[test]
fn crate_on_a_crowd_lets_everybody_get_up() {
    let mut level = flat(256, 512, 64);
    level.ground.push((0..100, 64..100, Earth));
    level.ground.push((130..256, 64..100, Earth));
    level.walkers = (0..10)
        .map(|k| Vector::new(105.0 + 2.0 * k as f32, 64.0))
        .collect();
    let mut down = vec![];
    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for x in (106..=124).step_by(3) {
            for y in [90, 110, 160] {
                let mut sim = start(&level);
                run(&mut sim, 30);
                act(&mut sim, Action::Crate { kind, x, y });
                run(&mut sim, 600);
                assert_eq!(sim.lost(), 0);
                let lying = sim.walkers().iter().filter(|w| is_body(w)).count();
                if lying > 0 {
                    down.push(format!("{kind:?} at {x}, {y}: {lying}"));
                }
            }
        }
    }
    assert!(down.is_empty(), "{} of 42: {down:?}", down.len());
}
