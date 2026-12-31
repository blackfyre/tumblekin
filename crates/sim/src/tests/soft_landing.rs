//! `walker-skills`, "Soft landing" and "When the aid closes".

use super::*;
use crate::simulation::{GRAVITY, TICKS_PER_SECOND};
use crate::walker::{Cause, Skill};

fn learn(walker: u32) -> Action {
    let skill = Skill::SoftLanding;
    Action::Assign { walker, skill }
}

/// Starts a level, and gives every walker in it Soft landing.
fn learned(level: &Level) -> Simulation {
    let mut sim = start(level);
    let actions: Vec<Action> = sim.walkers().iter().map(|w| learn(w.id)).collect();
    assert_eq!(step(&mut sim, &actions).refused, vec![]);
    sim
}

/// The speed downwards of a walker in the air.
fn down(sim: &Simulation, walker: &Walker) -> Option<f32> {
    match walker.state {
        State::Fall { speed } => Some(speed),
        State::Body { body, .. } => Some(-sim.world.bodies[body].linvel().y),
        _ => None,
    }
}

/// Rock 40 cells high, and a ledge that ends in column 100 so many cells above it.
fn ledge(height: usize) -> Level {
    let mut level = Level::empty("ledge", 256, 512);
    level.ground = vec![
        (0..256, 0..40, Rock),
        (250..256, 0..60, Rock),
        (0..100, 0..40 + height, Rock),
    ];
    level.walkers = vec![Vector::new(90.0, (40 + height) as f32)];
    level
}

/// "Any height", and "Low drop".
#[test]
fn walks_off_a_ledge() {
    for (height, opens) in [(400, true), (180, true), (15, false)] {
        let mut sim = learned(&ledge(height));
        let (mut opened, mut last, mut before) = (false, 0.0, 0.0);
        for _ in 0..600 {
            run(&mut sim, 1);
            let walker = walker(&sim, 0);
            let falls = matches!(walker.state, State::Fall { .. });
            assert!(falls || !walker.aid_is_open(), "it closes on the ground");
            if let Some(speed) = down(&sim, walker) {
                last = speed;
                // "Fall by 10 in each tick until it is 60."
                if walker.aid_is_open() && opened {
                    assert!(
                        (speed - (before - 10.0f32).max(60.0)).abs() < 0.01,
                        "{speed}"
                    );
                }
                assert!(speed <= 80.0);
                before = speed;
            }
            opened |= walker.aid_is_open();
        }
        assert_eq!(opened, opens, "{height} cells");
        assert_eq!(walker(&sim, 0).feet.y, 40.0);
        // The last tick before the ground adds a little speed.
        assert!(
            !opens || last + GRAVITY / TICKS_PER_SECOND as f32 <= 65.0,
            "{last}"
        );
    }
    let mut sim = start(&ledge(180));
    run(&mut sim, 600);
    assert_eq!(sim.lost(), 1, "without the skill");
}

/// "Too late", and "Help in a fall".
#[test]
fn help_in_the_last_moment_comes_too_late() {
    for (height, lost) in [(5.0, 1), (60.0, 0)] {
        for thrown in [false, true] {
            let mut level = Level::empty("fall", 256, 256);
            level.ground = vec![(0..256, 0..40, Rock)];
            level.walkers = vec![Vector::new(100.0, 40.0 + height)];
            let mut sim = start(&level);
            if thrown {
                sim.throw(0, Vector::new(0.0, -240.0));
            } else {
                sim.walkers[0].state = State::Fall { speed: 240.0 };
            }
            let mut causes = vec![];
            for tick in 0..60 {
                let actions = if tick == 0 { vec![learn(0)] } else { vec![] };
                let report = step(&mut sim, &actions);
                assert_eq!(report.refused, vec![]);
                causes.extend(report.lost.iter().map(|loss| loss.cause));
            }
            let expected = vec![Cause::Impact; lost];
            assert_eq!(causes, expected, "{height} cells, thrown: {thrown}");
        }
    }
}

/// Fires a catapult with so many walkers that have Soft landing, over ground that lies `drop` cells
/// lower. Returns how far from the hinge each first touched it.
fn shot(count: usize, shift: f32, drop: usize) -> Vec<f32> {
    let mut level = flat(1024, 512, 64);
    level.ground.push((0..230, 0..64 + drop, Earth));
    level.catapult = Some((200, 72 + drop as i32));
    level.walkers = in_bucket((200, 72 + drop as i32), count, shift);
    let mut sim = learned(&level);
    run(&mut sim, 1);
    fly(sim, 200.0)
}

/// Fires, and returns how far from the hinge in this column each walker first touches the ground.
/// All survive, open their aid, and get up.
fn fly(mut sim: Simulation, hinge: f32) -> Vec<f32> {
    let count = sim.walkers().len();
    act(&mut sim, Action::Fire);
    let (mut landed, mut opened) = (vec![None; count], vec![false; count]);
    let up = |w: &Walker| !is_body(w) && !w.aid_is_open();
    while !sim.walkers().iter().all(up) {
        assert!(sim.tick() < 1500, "not up: {:?}", sim.walkers());
        run(&mut sim, 1);
        for walker in sim.walkers() {
            let i = walker.id as usize;
            opened[i] |= walker.aid_is_open();
            if walker.feet.y < 64.5 {
                landed[i].get_or_insert(walker.feet.x - hinge);
            }
        }
    }
    assert_eq!(sim.lost(), 0);
    assert_eq!(opened, vec![true; count]);
    let down = landed.into_iter().map(|way| way.expect("everybody lands"));
    down.collect()
}

/// "Shot over level ground" and "Shot onto low ground".
#[test]
fn shot_from_the_catapult() {
    for drop in [0, 100] {
        let mut landed = vec![];
        for (count, places) in [(1, 28), (5, 7), (10, 7), (20, 7)] {
            for place in 0..places {
                landed.extend(shot(count, place as f32 / places as f32, drop));
            }
        }
        let [least, most] = spread(&format!("ground {drop} lower"), landed);
        if drop == 0 {
            assert!(least >= 160.0 && most <= 230.0, "{least} to {most}");
        }
    }
}

/// "Shot over level ground" for crowds of 10 that walked into the bucket, each shot at another
/// moment.
#[test]
fn shot_of_a_crowd_that_walked_in() {
    let mut landed = vec![];
    for shot in 0..32 {
        let mut level = flat(1024, 512, 64);
        level.ground.push((0..200, 64..74, Earth));
        level.ground.push((0..10, 74..120, Rock));
        level.catapult = Some((260, 72));
        level.walkers = (0..10)
            .map(|k| Vector::new(194.0 - 6.0 * k as f32, 74.0))
            .collect();
        let mut sim = learned(&level);
        run(&mut sim, 160 + 14 * shot);
        landed.extend(fly(sim, 260.0));
    }
    let [least, most] = spread("walked in", landed);
    assert!(least >= 160.0 && most <= 230.0, "{least} to {most}");
}

/// Prints how the places are spread, and returns the nearest and the farthest.
fn spread(case: &str, mut landed: Vec<f32>) -> [f32; 2] {
    landed.sort_by(f32::total_cmp);
    let at = |share: usize| landed[(landed.len() - 1) * share / 100];
    let [least, low, middle, high, most] = [0, 10, 50, 90, 100].map(at);
    println!("{case}: {least:.1} | {low:.1} {middle:.1} {high:.1} | {most:.1}");
    [least, most]
}

/// "Against a wall": the aid does not protect from a wall. "Along a wall": after a softer hit the
/// walker sinks along the wall with its aid open.
#[test]
fn against_a_wall() {
    for (speed, lost) in [(215.0, 1), (150.0, 0)] {
        let mut level = Level::empty("wall", 512, 512);
        level.ground = vec![(0..512, 0..40, Rock), (140..160, 0..512, Rock)];
        level.walkers = vec![Vector::new(130.0, 400.0)];
        let mut sim = learned(&level);
        sim.throw(0, Vector::new(speed, 0.0));
        let (mut closed, mut fastest) = (0, 0f32);
        for _ in 0..500 {
            run(&mut sim, 1);
            let Some(walker) = sim.walkers().first() else {
                break;
            };
            fastest = fastest.max(down(&sim, walker).unwrap_or(0.0));
            closed += u32::from(walker.feet.y < 370.0 && walker.feet.y > 45.0)
                * u32::from(!walker.aid_is_open());
        }
        assert_eq!(sim.lost(), lost, "at {speed} cells per second");
        assert!(fastest <= 80.0 && closed == 0, "{fastest}, {closed} ticks");
    }
}

/// "Into water".
#[test]
fn into_water() {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(160.0, 350.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    act(&mut sim, learn(0));
    let (mut opened, mut causes) = (false, vec![]);
    for _ in 0..1200 {
        let report = run(&mut sim, 1);
        causes.extend(report.iter().flat_map(|r| &r.lost).map(|loss| loss.cause));
        let Some(walker) = sim.walkers().first() else {
            break;
        };
        opened |= walker.aid_is_open();
        let afloat = matches!(walker.state, State::Body { afloat: true, .. });
        assert!(!(afloat && walker.aid_is_open()));
        assert!(walker.tired == 0 || !walker.aid_is_open());
    }
    assert!(opened);
    assert_eq!(causes, [Cause::Tired]);
}

/// Landing on a crate and on the resting arm of the catapult closes the aid too.
#[test]
fn closes_on_crates_and_on_the_catapult() {
    for thrown in [false, true] {
        let mut level = flat(256, 512, 64);
        level.catapult = Some((200, 72));
        level.walkers = vec![Vector::new(60.0, 300.0), Vector::new(180.0, 300.0)];
        let mut sim = learned(&level);
        sim.add_crate(Vector::new(60.0, 70.0), 12.0, 3.0);
        if thrown {
            (0..2).for_each(|i| sim.throw(i, Vector::ZERO));
        }
        run(&mut sim, 60);
        assert!(sim.walkers().iter().all(Walker::aid_is_open));
        while sim.walkers().iter().any(Walker::aid_is_open) {
            run(&mut sim, 1);
            assert!(sim.tick() < 400);
        }
        let high = sim.walkers().iter().map(|w| w.feet.y);
        assert!(high.clone().all(|y| (73.0..78.0).contains(&y)), "{high:?}");
    }
}

/// "Thrown while it sinks": a shot throws a walker that sinks onto the arm as high as any other.
#[test]
fn thrown_up_with_an_open_aid() {
    let mut level = flat(1024, 512, 64);
    level.catapult = Some((200, 72));
    level.walkers = vec![Vector::new(150.0, 140.0)];
    let mut sim = learned(&level);
    sim.throw(0, Vector::new(0.0, -90.0));
    while walker(&sim, 0).feet.y > 78.0 {
        run(&mut sim, 1);
    }
    assert!(walker(&sim, 0).aid_is_open());
    act(&mut sim, Action::Fire);
    let (mut highest, mut again) = (0f32, false);
    for _ in 0..500 {
        run(&mut sim, 1);
        let walker = walker(&sim, 0);
        highest = highest.max(walker.feet.y);
        let rises = down(&sim, walker).is_some_and(|speed| speed < 0.0);
        assert!(!(rises && walker.aid_is_open()));
        again |= highest > 120.0 && walker.aid_is_open();
    }
    assert!(highest > 120.0 && again, "{highest}");
}

/// "On a crate that falls": a walker lies on a crate whose ground is removed. The crate falls with
/// it and carries nobody, so the aid opens.
#[test]
fn falls_together_with_a_crate() {
    for density in [0.3, 3.0] {
        for wait in [0, 5, 15] {
            for learns in [true, false] {
                let mut level = Level::empty("platform", 256, 512);
                level.ground = vec![(0..256, 0..20, Rock), (80..120, 400..410, Earth)];
                level.walkers = vec![Vector::new(100.0, 440.0)];
                let mut sim = if learns {
                    learned(&level)
                } else {
                    start(&level)
                };
                sim.add_crate(Vector::new(100.0, 416.0), 12.0, density);
                sim.throw(0, Vector::ZERO);
                while sim.walkers()[0].feet.y > 424.0 || down(&sim, walker(&sim, 0)) > Some(1.0) {
                    run(&mut sim, 1);
                    assert!(sim.tick() < 300);
                }
                run(&mut sim, wait);
                let (x, y, radius) = (100, 405, 30);
                act(&mut sim, Action::Carve { x, y, radius });
                run(&mut sim, 700);
                assert_eq!(sim.lost(), u32::from(!learns), "{density}, {wait}");
            }
        }
    }
}

/// "Upright below the aid".
#[test]
fn turns_upright_below_the_aid() {
    for side in [-1.5, 1.5] {
        let mut level = Level::empty("fall", 256, 512);
        level.ground = vec![(0..256, 0..40, Rock)];
        level.walkers = vec![Vector::new(100.0, 280.0)];
        let mut sim = learned(&level);
        sim.throw(0, Vector::ZERO);
        let State::Body { body, .. } = walker(&sim, 0).state else {
            panic!("thrown");
        };
        let item = &mut sim.world.bodies[body];
        let place = item.translation();
        item.set_position(Pose::new(place, side), true);
        while !walker(&sim, 0).aid_is_open() {
            run(&mut sim, 1);
        }
        assert!(sim.world.bodies[body].rotation().angle().abs() > 1.0);
        while walker(&sim, 0).feet.y > 60.0 {
            run(&mut sim, 1);
        }
        let angle = sim.world.bodies[body].rotation().angle();
        assert!(angle.abs() < 0.1, "{angle}");
    }
}

/// "Under a heavy crate": it catches up with a walker that sinks, and the impact is deadly.
#[test]
fn pressed_down_by_a_heavy_crate() {
    for (falls, lost) in [(true, 1), (false, 0)] {
        let mut level = Level::empty("fall", 256, 512);
        level.ground = vec![(0..256, 0..40, Rock)];
        level.walkers = vec![Vector::new(100.0, 170.0)];
        let mut sim = learned(&level);
        sim.throw(0, Vector::ZERO);
        if falls {
            sim.add_crate(Vector::new(100.0, 250.0), 12.0, 3.0);
        }
        let mut causes = vec![];
        for _ in 0..400 {
            let report = run(&mut sim, 1);
            causes.extend(report.iter().flat_map(|r| &r.lost).map(|loss| loss.cause));
        }
        assert_eq!(causes, vec![Cause::Impact; lost], "crate: {falls}");
    }
}

/// "Into water" for a thrown walker, which is a body before it reaches the water.
#[test]
fn thrown_into_water() {
    let mut level = pool_level(16);
    level.walkers = vec![Vector::new(160.0, 350.0)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    act(&mut sim, learn(0));
    sim.throw(0, Vector::ZERO);
    let (mut opened, mut floated) = (false, false);
    for _ in 0..400 {
        run(&mut sim, 1);
        let walker = walker(&sim, 0);
        let afloat = matches!(walker.state, State::Body { afloat: true, .. });
        assert!(!(afloat && walker.aid_is_open()));
        opened |= walker.aid_is_open();
        floated |= afloat;
    }
    assert!(opened && floated);
}

/// The ground closes the aid of a walker that still slides.
#[test]
fn closes_while_it_slides() {
    let mut level = flat(512, 512, 64);
    level.walkers = vec![Vector::new(100.0, 300.0)];
    let mut sim = learned(&level);
    sim.throw(0, Vector::new(60.0, 0.0));
    let (mut opened, mut late) = (false, 0);
    for _ in 0..500 {
        run(&mut sim, 1);
        let walker = walker(&sim, 0);
        opened |= walker.aid_is_open();
        late += u32::from(walker.feet.y < 64.2 && walker.aid_is_open());
    }
    assert!(opened && late <= 1, "{late} ticks");
}
