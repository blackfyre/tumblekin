//! `launch-mechanics`: walkers stay in the bucket of the catapult until it throws them. And what
//! the player does meanwhile: see "Staying in the bucket" in the design of `rebuild-catapult`.

use super::*;
use crate::catapult::ARM_LENGTH;
use crate::simulation::Refusal;
use crate::{Cause, CrateKind, Facing, Skill};

const HINGE: (i32, i32) = (260, 72);
const END: f32 = HINGE.0 as f32 - ARM_LENGTH;
const FLOOR_OF_BUCKET: f32 = 74.0;

/// A bank that ends at the arm, a plain below the arm and behind it, and a wall that sends walkers
/// back to the arm.
fn bank() -> Level {
    let mut level = flat(1024, 512, 64);
    level.ground.push((0..END as usize, 64..74, Earth));
    level.ground.push((0..10, 74..120, Rock));
    level.ground.push((1014..1024, 64..120, Rock));
    level.catapult = Some(HINGE);
    level
}

fn in_it(walker: &Walker) -> bool {
    let x = walker.feet.x - END;
    (4.0..=21.0).contains(&x) && walker.feet.y == FLOOR_OF_BUCKET && !is_body(walker)
}

fn aboard(sim: &Simulation) -> usize {
    sim.walkers().iter().filter(|w| in_it(w)).count()
}

/// The level with walkers that have been in the bucket for some time, some facing back.
fn loaded(level: &Level, count: usize) -> Simulation {
    let mut level = level.clone();
    level.walkers = in_bucket(HINGE, count, 0.5);
    let mut sim = start(&level);
    run(&mut sim, 100);
    assert_eq!(aboard(&sim), count);
    sim
}

/// Fires, and checks that all of these are thrown and touch the ground behind the hinge.
fn throws_all(sim: &mut Simulation, count: usize) {
    act(sim, Action::Fire);
    let bodies = sim.walkers().iter().filter(|w| is_body(w)).count();
    assert_eq!(bodies, count);
    run(sim, 150);
    let far = |w: &&Walker| w.feet.x > HINGE.0 as f32 + 100.0;
    assert_eq!(sim.walkers().iter().filter(far).count(), count);
}

/// "Whole crowd aboard".
#[test]
fn crowd_comes_aboard_and_stays() {
    for gap in [6.0, 15.0] {
        let mut level = bank();
        level.walkers = (0..10)
            .map(|k| Vector::new(END - 10.0 - gap * k as f32, 74.0))
            .collect();
        let mut sim = start(&level);
        let mut most = 0;
        for _ in 0..1800 {
            run(&mut sim, 1);
            assert!(aboard(&sim) >= most, "somebody left the bucket");
            most = aboard(&sim);
        }
        assert_eq!(most, 10, "{gap} cells apart");
        throws_all(&mut sim, 10);
    }
}

/// It also keeps those who come while it is being wound.
#[test]
fn stays_while_it_is_wound() {
    let mut came = 0;
    for way in 20..110 {
        let mut level = bank();
        level.walkers = vec![Vector::new(END - way as f32, 74.0)];
        let mut sim = start(&level);
        act(&mut sim, Action::Fire);
        run(&mut sim, 1);
        while !sim.catapult().unwrap().is_ready() && aboard(&sim) == 0 {
            run(&mut sim, 1);
        }
        if sim.catapult().unwrap().is_ready() {
            continue; // it came too late for this test
        }
        came += 1;
        for _ in 0..300 {
            run(&mut sim, 1);
            assert_eq!(aboard(&sim), 1, "from {way} cells away");
        }
    }
    assert!(came >= 5, "{came}");
}

/// "Ground removed": the bank, the ground below the catapult, or both by digging.
#[test]
fn ground_below_can_go() {
    let mut sim = loaded(&bank(), 10);
    for x in (120..300).step_by(16) {
        for y in [40, 66] {
            let action = Action::Carve { x, y, radius: 32 };
            assert!(step(&mut sim, &[action]).refused.is_empty());
        }
    }
    for _ in 0..600 {
        run(&mut sim, 1);
        assert_eq!(aboard(&sim), 10);
    }
    throws_all(&mut sim, 10);
}

/// "Blocker in the bucket".
#[test]
fn blocker_in_the_bucket() {
    let mut sim = loaded(&bank(), 10);
    let block = |walker| Action::Assign {
        walker,
        skill: Skill::Block,
    };
    act(&mut sim, block(5));
    for _ in 0..600 {
        run(&mut sim, 1);
        assert_eq!(aboard(&sim), 10);
    }
    act(&mut sim, Action::Release { walker: 5 });
    run(&mut sim, 1);
    throws_all(&mut sim, 10);
    // One that still blocks is thrown as well.
    let mut sim = loaded(&bank(), 10);
    act(&mut sim, block(5));
    throws_all(&mut sim, 10);
}

/// The other skills find no ground in the bucket: nothing changes, and nobody leaves.
#[test]
fn no_ground_to_work_on() {
    let mut sim = loaded(&bank(), 3);
    let give = |walker, skill| Action::Assign { walker, skill };
    let refused = step(&mut sim, &[give(0, Skill::Dig)]).refused;
    assert_eq!(refused, vec![(0, Refusal::NotPossible)]);
    act(&mut sim, give(1, Skill::Bridge));
    let cells = sim.terrain().cells().to_vec();
    run(&mut sim, 300);
    assert_eq!((aboard(&sim), sim.terrain().cells() == cells), (3, true));
}

/// "Shot after a long wait".
#[test]
fn shot_after_a_long_wait() {
    let mut sim = loaded(&bank(), 10);
    run(&mut sim, 3600);
    throws_all(&mut sim, 10);
}

/// "Flooded": below 8 cells nobody leaves, from 8 cells the liquid carries them.
#[test]
fn liquid_carries_them_out() {
    let basin = |rows: usize| {
        let mut level = bank();
        level.ground = vec![
            (0..1024, 0..64, Rock),
            (180..200, 64..120, Rock),
            (270..290, 64..120, Rock),
        ];
        level.liquid = lattice(Vector::new(200.0, 64.0), 35, rows);
        level.liquid.retain(|p| (p.y - 72.0).abs() > 3.0);
        level
    };
    let mut wet = basin(7);
    wet.walkers = in_bucket(HINGE, 3, 0.5);
    let mut sim = start(&wet);
    run(&mut sim, 600);
    assert_eq!(aboard(&sim), 3, "{:?}", sim.walkers());

    let mut deep = basin(16);
    deep.walkers = in_bucket(HINGE, 3, 0.5);
    let mut sim = start(&deep);
    let mut out = [false; 3];
    for _ in 0..500 {
        run(&mut sim, 1);
        for walker in sim.walkers() {
            let x = walker.feet.x - END;
            out[walker.id as usize] |= is_body(walker) && !(0.0..=24.0).contains(&x);
        }
    }
    assert!(out.contains(&true), "the bucket holds them in deep water");
    let bodies = sim.walkers().iter().filter(|w| is_body(w)).count();
    assert_eq!(bodies, sim.walkers().len());
}

/// Drops a crate among 10 walkers in the bucket, at every place and from two heights.
fn drop_crates(mut check: impl FnMut(&str, &mut Simulation)) {
    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for x in (200..=224).step_by(4) {
            for height in [90, 200] {
                let mut sim = loaded(&bank(), 10);
                let y = height + 74;
                act(&mut sim, Action::Crate { kind, x, y });
                run(&mut sim, 600);
                check(&format!("{kind:?} at {x}, from {height}"), &mut sim);
            }
        }
    }
}

/// The crate kills nobody, and the next shot throws everybody who is still in the bucket.
#[test]
fn crate_in_the_bucket_shuts_nobody_in() {
    drop_crates(|case, sim| {
        assert_eq!(sim.lost(), 0, "{case}");
        // Others may walk in from the bank later, so it follows those who are there now.
        // One that the crate pushed out may walk on the ground below the arm.
        let inside = |w: &&Walker| {
            (END + 4.0..END + 21.0).contains(&w.feet.x) && w.feet.y >= FLOOR_OF_BUCKET - 1.0
        };
        let there: Vec<u32> = sim.walkers().iter().filter(inside).map(|w| w.id).collect();
        act(sim, Action::Fire);
        run(sim, 60);
        for walker in sim.walkers().iter().filter(|w| there.contains(&w.id)) {
            assert!(!inside(&walker), "{case}: {walker:?}");
        }
        run(sim, 540);
        assert!(sim.catapult().unwrap().is_ready(), "{case}");
    });
}

/// Drops a crate among 10 walkers that have been in the bucket for so many ticks. Returns after how
/// many further ticks all are on their feet for the rest of the time that is looked at.
fn all_up_after(moment: u32, kind: CrateKind, x: i32, y: i32, ticks: u32) -> u32 {
    let mut level = bank();
    level.walkers = in_bucket(HINGE, 10, 0.5);
    let mut sim = start(&level);
    run(&mut sim, moment);
    act(&mut sim, Action::Crate { kind, x, y });
    let mut last = 0;
    for tick in 1..=ticks {
        run(&mut sim, 1);
        if sim.walkers().iter().any(is_body) {
            last = tick;
        }
    }
    assert_eq!(sim.lost(), 0, "{kind:?} at {x}, {y} after {moment}");
    last
}

/// What "about 20 seconds" means here, in ticks. The longest of all drops so far took 20.6 s.
const RARELY: u32 = 22 * 60;

/// "Crate in the bucket": in at least 99% of the drops everybody is up within 10 seconds, and in
/// the others within about 20.
#[test]
fn crate_in_the_bucket_lets_everybody_get_up() {
    let mut drops = vec![];
    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for x in (196..=224).step_by(4) {
            for y in [114, 164, 274] {
                drops.extend([100, 113, 126, 139].map(|moment| (moment, kind, x, y)));
            }
        }
    }
    let late: Vec<String> = std::thread::scope(|scope| {
        let parts = drops.chunks(drops.len().div_ceil(THREADS));
        let work = parts.map(|part| {
            scope.spawn(move || {
                let late = part.iter().filter_map(|&(moment, kind, x, y)| {
                    // Somebody who is down at the end of the 10 seconds is late.
                    if all_up_after(moment, kind, x, y, 601) <= 600 {
                        return None;
                    }
                    let drop = format!("{kind:?} at {x}, {y} after {moment}");
                    let up = all_up_after(moment, kind, x, y, RARELY + 60);
                    assert!(up <= RARELY, "{drop}: {up} ticks");
                    Some(format!("{drop}: {up} ticks"))
                });
                late.collect::<Vec<_>>()
            })
        });
        let work: Vec<_> = work.collect();
        let done = work.into_iter().flat_map(|part| part.join().unwrap());
        done.collect()
    });
    println!("late: {} of {}: {late:?}", late.len(), drops.len());
    assert!(late.len() * 100 <= drops.len(), "{late:?}");
}

/// The rare case of "Crate in the bucket": the longest drop that is known.
#[test]
fn late_drop_in_the_bucket_ends() {
    let up = all_up_after(138, CrateKind::Heavy, 210, 120, RARELY + 600);
    println!("the longest known drop: {up} ticks");
    assert!(up <= RARELY, "{up} ticks");
}

/// "Turned round in the bucket".
#[test]
fn thrown_walkers_walk_on() {
    let mut sim = loaded(&bank(), 10);
    let back = |sim: &Simulation| {
        let facing = sim.walkers().iter().map(|w| w.facing);
        facing.filter(|f| *f == Facing::Left).count()
    };
    while !(4..=6).contains(&back(&sim)) {
        run(&mut sim, 1);
    }
    act(&mut sim, Action::Fire);
    let mut from = [None; 10];
    for _ in 0..400 {
        run(&mut sim, 1);
        for walker in sim.walkers().iter().filter(|w| !is_body(w)) {
            let start = *from[walker.id as usize].get_or_insert(walker.feet.x);
            assert!(walker.feet.x >= start, "{walker:?} walks back");
        }
    }
    assert!(from.iter().all(Option::is_some));
    assert_eq!(back(&sim), 0);
}

/// One that lies in the bucket when it fires is thrown too, and walks on.
#[test]
fn lying_walker_is_turned_and_thrown() {
    let mut sim = loaded(&bank(), 1);
    sim.walkers[0].facing = Facing::Left;
    sim.throw(0, Vector::ZERO);
    run(&mut sim, 5);
    assert!(is_body(walker(&sim, 0)));
    act(&mut sim, Action::Fire);
    run(&mut sim, 600);
    let walker = walker(&sim, 0);
    assert_eq!((walker.facing, is_body(walker)), (Facing::Right, false));
    assert!(walker.feet.x > HINGE.0 as f32 + 100.0);
}

/// Fire turns only those who are thrown, not a builder on its own bridge just below the arm.
#[test]
fn builder_below_the_arm_is_not_turned() {
    let mut level = bank();
    level.walkers = vec![Vector::new(236.0, 64.0)];
    let mut sim = start(&level);
    run(&mut sim, 2);
    sim.walkers[0].facing = Facing::Left;
    let bridge = Action::Assign {
        walker: 0,
        skill: Skill::Bridge,
    };
    act(&mut sim, bridge);
    for _ in 0..700 {
        if walker(&sim, 0).feet.y == 70.0 {
            break;
        }
        run(&mut sim, 1);
    }
    let before = walker(&sim, 0);
    assert_eq!((before.feet.y, before.facing), (70.0, Facing::Left));
    act(&mut sim, Action::Fire);
    let after = walker(&sim, 0);
    assert_eq!((after.facing, is_body(after)), (Facing::Left, false));
}

/// A walker below the arm, or on it behind the bucket, walks on as it always did.
#[test]
fn only_the_bucket_keeps() {
    let mut level = bank();
    level
        .ground
        .push((0..END as usize, 64..74, crate::Material::Empty));
    level.walkers = vec![Vector::new(212.0, 64.0), Vector::new(228.0, 74.0)];
    let mut sim = start(&level);
    run(&mut sim, 300);
    for id in 0..2 {
        assert!(walker(&sim, id).feet.x > HINGE.0 as f32, "{id}");
    }
}

/// "Narrow landing": 64 shots of 10 that walked in, each at another moment.
#[test]
fn walked_in_loads_land_close_together() {
    let mut landed = vec![];
    for shot in 0..64 {
        let mut level = bank();
        level.walkers = (0..10)
            .map(|k| Vector::new(END - 6.0 - 6.0 * k as f32, 74.0))
            .collect();
        let mut sim = start(&level);
        while aboard(&sim) < 10 {
            run(&mut sim, 1);
        }
        run(&mut sim, 7 * shot);
        act(&mut sim, Action::Fire);
        let mut first = [None; 10];
        for _ in 0..240 {
            run(&mut sim, 1);
            for walker in sim.walkers() {
                if walker.feet.y < 64.5 {
                    let way = walker.feet.x - HINGE.0 as f32;
                    first[walker.id as usize].get_or_insert(way);
                }
            }
        }
        assert_eq!(sim.lost(), 0, "shot {shot}");
        landed.extend(first.map(|way| way.expect("everybody comes down")));
    }
    landed.sort_by(f32::total_cmp);
    let [low, middle, high] = [64, 320, 576].map(|i| landed[i]);
    println!(
        "landing: {:.0} | {low:.0} {middle:.0} {high:.0} | {:.0}",
        landed[0], landed[639]
    );
    assert!(high - low <= 45.0, "{low} to {high}");
    assert!(landed[0] >= 120.0 && landed[639] <= 215.0);
}

/// `sandbox-level`, "A shot over the pool": 64 shots of this many that walked in. Returns how many
/// stand behind the pool after 210 ticks, and how many were lost.
fn over_the_pool(count: usize, gap: f32) -> (usize, u32) {
    let (mut over, mut lost) = (0, 0);
    let mut causes = vec![];
    for shot in 0..64 {
        let mut level = Level::sandbox();
        level.walkers = (0..count)
            .map(|k| Vector::new(440.0 - gap * k as f32, 220.0))
            .collect();
        let mut sim = start(&level);
        let on_floor = |w: &&Walker| {
            let x = w.feet.x - 458.0;
            (4.0..=21.0).contains(&x) && w.feet.y == 212.0
        };
        let mut ticks = 0;
        while sim.walkers().iter().filter(on_floor).count() < count {
            run(&mut sim, 1);
            ticks += 1;
            assert!(ticks < 3000, "not everybody comes aboard");
        }
        run(&mut sim, 7 * shot);
        act(&mut sim, Action::Fire);
        let losses = run(&mut sim, 210).into_iter().flat_map(|r| r.lost);
        causes.extend(losses.map(|loss| (shot, loss.cause)));
        over += sim.walkers().iter().filter(|w| w.feet.x > 640.0).count();
        lost += sim.lost();
    }
    println!("{count} that walked in: {over} over the pool, {lost} lost: {causes:?}");
    assert!(causes.iter().all(|(_, cause)| *cause == Cause::Impact));
    (over, lost)
}

/// "Ten that walked in".
#[test]
fn ten_that_walked_in_cross_the_pool() {
    let (over, lost) = over_the_pool(10, 6.0);
    assert!(over >= 628 && lost <= 6, "{over} over, {lost} lost");
}

/// "Full level".
#[test]
fn full_level_crosses_the_pool() {
    let (over, lost) = over_the_pool(100, 3.0);
    assert!(over >= 6080 && lost <= 64, "{over} over, {lost} lost");
}

/// The scene for tick cost and repeatability has walkers that stay before each shot.
#[test]
fn reference_scene_has_walkers_that_stay() {
    let mut sim = start(&crate::reference::level());
    let mut stay = vec![];
    for tick in 0..1981 {
        let actions = crate::reference::actions(tick);
        if actions.contains(&Action::Fire) {
            let hinge = sim.catapult().unwrap().pivot();
            let inside = |w: &&Walker| {
                let x = w.feet.x - hinge.x + ARM_LENGTH;
                (4.0..=21.0).contains(&x) && w.feet.y == hinge.y + 2.0 && !is_body(w)
            };
            stay.push(sim.walkers().iter().filter(inside).count());
        }
        step(&mut sim, &actions);
    }
    println!("in the bucket at each shot: {stay:?}");
    assert!(
        stay.iter().filter(|count| **count >= 1).count() >= 2,
        "{stay:?}"
    );
}

/// The end of the arm meets the bank, in the practice level and in the reference scene.
#[test]
fn arm_meets_the_bank() {
    for level in [Level::sandbox(), crate::reference::level()] {
        let sim = start(&level);
        let hinge = sim.catapult().unwrap().pivot();
        let end = (hinge.x - ARM_LENGTH) as i32;
        let floor = hinge.y as i32 + 2;
        let ground = |x: i32, y: i32| sim.terrain().solid(x, y);
        assert!(
            ground(end - 1, floor - 1) && !ground(end - 1, floor),
            "{}",
            level.name
        );
        assert!(
            (end..hinge.x as i32).all(|x| !ground(x, floor - 4)),
            "{}",
            level.name
        );
    }
}
