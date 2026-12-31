//! `launch-mechanics`: walkers stay in the bucket of the catapult until it throws them. And what
//! the player does meanwhile: see "Staying in the bucket" in the design of `rebuild-catapult`.

use super::*;
use crate::catapult::{ARM_LENGTH, RAISED};
use crate::occupancy::Cover;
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

// ── Opening the bucket ──────────────────────────────────────────────────

/// The level with this many walkers in the bucket, which has just been opened.
fn opened(count: usize) -> Simulation {
    let mut sim = loaded(&bank(), count);
    assert!(sim.walkers().iter().all(|w| sim.is_kept(w)));
    act(&mut sim, Action::Bucket);
    assert!(sim.catapult().unwrap().is_open());
    assert!(!sim.walkers().iter().any(|w| sim.is_kept(w)));
    sim
}

/// How many are on their feet on the bank before the arm.
fn on_the_bank(sim: &Simulation) -> usize {
    let there = |w: &&Walker| w.feet.x < END && w.feet.y == 74.0 && !is_body(w);
    sim.walkers().iter().filter(there).count()
}

/// "All walk out", with 1, 10 and 100 walkers.
#[test]
fn open_bucket_lets_all_walk_out() {
    for count in [1, 10, 100] {
        let mut sim = opened(count);
        for _ in 0..120 {
            run(&mut sim, 1);
            let inner = END + 21.0;
            // Level all the way: nobody climbs over a side that is folded.
            let fits = |w: &Walker| w.feet.x <= inner && w.feet.y == 74.0 && !is_body(w);
            assert!(sim.walkers().iter().all(fits));
        }
        assert_eq!((on_the_bank(&sim), sim.lost()), (count, 0));
    }
}

/// "Walking up to an open bucket".
#[test]
fn open_bucket_keeps_nobody_who_comes() {
    let mut level = bank();
    level.walkers = (0..10)
        .map(|k| Vector::new(END - 6.0 - 6.0 * k as f32, 74.0))
        .collect();
    let mut sim = start(&level);
    act(&mut sim, Action::Bucket);
    let mut came = [false; 10];
    for _ in 0..360 {
        run(&mut sim, 1);
        for walker in sim.walkers().iter().filter(|w| in_it(w)) {
            came[walker.id as usize] = true;
        }
        assert!(sim.walkers().iter().all(|w| !sim.is_kept(w) || in_it(w)));
        assert!(sim.walkers().iter().all(|w| w.feet.x <= END + 21.0));
    }
    assert_eq!((came, on_the_bank(&sim)), ([true; 10], 10));
}

/// "Closed again": at every moment of walking out, those who are still in it stay, and the shot
/// throws exactly them.
#[test]
fn closed_again_it_keeps_the_rest() {
    let mut parts = 0;
    for wait in (0..100).step_by(5) {
        let mut sim = opened(10);
        run(&mut sim, wait);
        act(&mut sim, Action::Bucket);
        run(&mut sim, 20); // one that was on its way out over the edge has left it
        let stay: Vec<u32> = sim
            .walkers()
            .iter()
            .filter(|w| in_it(w))
            .map(|w| w.id)
            .collect();
        parts += usize::from((1..10).contains(&stay.len()));
        run(&mut sim, 100);
        assert!(stay.iter().all(|id| in_it(walker(&sim, *id))), "{wait}");
        act(&mut sim, Action::Fire);
        run(&mut sim, 150);
        let far = |id: &u32| walker(&sim, *id).feet.x > HINGE.0 as f32 + 100.0;
        assert!(stay.iter().all(far), "{wait}: {:?}", sim.walkers());
        let thrown = sim.walkers().iter().filter(|w| far(&w.id)).count();
        assert_eq!(thrown, stay.len(), "{wait}: {:?}", sim.walkers());
    }
    assert!(parts >= 5, "{parts}");
}

/// A bucket that was opened and closed again throws exactly as one that never was.
#[test]
fn opening_does_not_change_the_throw() {
    let mut plain = start(&bank());
    let mut used = start(&bank());
    for tick in 0..400 {
        let fire = [Action::Fire];
        let turn = [Action::Bucket];
        step(&mut plain, if tick == 60 { &fire } else { &[] });
        let actions: &[Action] = match tick {
            10 | 40 => &turn,
            60 => &fire,
            _ => &[],
        };
        assert_eq!(step(&mut used, actions).refused, vec![]);
        let open = (10..40).contains(&tick);
        assert_eq!(plain.hash() != used.hash(), open, "tick {tick}");
    }
}

/// "Fire while it is open": at every moment of walking out, one command closes it and throws. Who is
/// past the side flies, and whoever is not stays on its feet on the bank.
#[test]
fn fire_closes_the_bucket_and_throws() {
    let side = END + 1.0;
    let (mut thrown, mut left, mut astride) = (0, 0, 0);
    for count in [1, 10, 30] {
        for wait in 0..70 {
            let case = format!("{count} walkers, {wait} ticks");
            let mut sim = opened(count);
            run(&mut sim, wait);
            let before: Vec<(u32, f32)> = sim.walkers().iter().map(|w| (w.id, w.feet.x)).collect();
            act(&mut sim, Action::Fire);
            let catapult = sim.catapult().unwrap();
            assert!(!catapult.is_open() && catapult.is_away(), "{case}");
            let mut stood = true;
            for _ in 0..200 {
                let on_feet = |w: &Walker| !is_body(w) && w.feet.y == 74.0;
                let out = before.iter().filter(|(_, x)| *x <= side);
                stood &= out.clone().all(|(id, _)| on_feet(walker(&sim, *id)));
                run(&mut sim, 1);
            }
            assert!(stood, "{case}: one that had left was knocked over");
            for (id, x) in before {
                let now = walker(&sim, id);
                if x <= side {
                    assert!(now.feet.x < END, "{case}: {x} to {now:?}");
                    left += 1;
                    astride += usize::from(x > END - 1.0);
                } else {
                    let far = now.feet.x - HINGE.0 as f32;
                    assert!(far > 100.0, "{case}: {x} to {far}");
                    assert_eq!(now.facing, Facing::Right);
                    thrown += 1;
                }
            }
            assert_eq!(sim.lost(), 0, "{case}");
        }
    }
    assert!(thrown > 100 && left > 100 && astride > 10);
}

/// "Something on the bank": it turns those round who walk out, and with one foot on the bank they do
/// not step into the place of the arm that is away.
#[test]
fn nobody_steps_off_the_bank_after_the_shot() {
    let mut out = 0;
    for what in ["blocker", "crate", "wall"] {
        for wait in (0..60).step_by(2) {
            let mut level = bank();
            if what == "wall" {
                level.ground.push((184..196, 74..100, Rock));
            }
            level.walkers = in_bucket(HINGE, 10, 0.5);
            let mut sim = start(&level);
            run(&mut sim, 60);
            match what {
                "blocker" => {
                    sim.add_walker(Vector::new(194.0, 74.0));
                    sim.walkers.last_mut().unwrap().state = State::Block;
                }
                "crate" => act(
                    &mut sim,
                    Action::Crate {
                        kind: CrateKind::Heavy,
                        x: 190,
                        y: 80,
                    },
                ),
                _ => {}
            }
            run(&mut sim, 30);
            act(&mut sim, Action::Bucket);
            run(&mut sim, wait);
            let there = |w: &&Walker| w.feet.x <= END + 1.0 && !is_body(w);
            let ids: Vec<u32> = sim.walkers().iter().filter(there).map(|w| w.id).collect();
            act(&mut sim, Action::Fire);
            for _ in 0..120 {
                run(&mut sim, 1);
                for id in &ids {
                    let now = walker(&sim, *id);
                    let stands = !is_body(now) && now.feet.y == 74.0;
                    assert!(stands, "{what}, {wait} ticks: {now:?}");
                }
            }
            out += ids.len();
        }
    }
    assert!(out > 100, "{out}");
}

/// Whoever has left keeps its work and its direction, and nobody is moved into a crate.
#[test]
fn shot_leaves_those_at_the_side_alone() {
    let laying = State::Bridge {
        steps: 0,
        worked: 10,
        waited: 0,
    };
    for (x, state, crate_at) in [
        (END, laying, None),
        (END, State::Block, None),
        (END + 1.0, State::Block, Some(194)),
    ] {
        let mut sim = opened(0);
        sim.add_walker(Vector::new(x, 74.0));
        sim.walkers.last_mut().unwrap().state = state;
        if let Some(x) = crate_at {
            let kind = CrateKind::Heavy;
            act(&mut sim, Action::Crate { kind, x, y: 96 });
            run(&mut sim, 120);
        }
        act(&mut sim, Action::Fire);
        let now = &sim.walkers()[0];
        assert_eq!(now.facing, Facing::Right);
        if crate_at.is_some() {
            assert!(is_body(now), "moved into the crate: {now:?}");
        } else {
            let same = std::mem::discriminant(&now.state) == std::mem::discriminant(&state);
            assert!(same && now.feet.x <= x, "{now:?}");
        }
    }
}

/// One right at the side goes up a low step at the edge of the bank, as it would by walking.
#[test]
fn low_step_at_the_edge_keeps_it_on_the_bank() {
    for height in [1, 2, 4] {
        let mut level = bank();
        level.ground.push((194..200, 74..74 + height, Rock));
        let mut sim = start(&level);
        act(&mut sim, Action::Bucket);
        sim.add_walker(Vector::new(END + 1.0, 74.0));
        sim.walkers.last_mut().unwrap().state = State::Block;
        act(&mut sim, Action::Fire);
        for _ in 0..200 {
            let now = &sim.walkers()[0];
            let stands = !is_body(now) && now.feet.x < END + 1.0 && now.feet.y >= 74.0;
            assert!(stands, "{height} cells: {now:?}");
            run(&mut sim, 1);
        }
    }
}

/// A crate can be that step. One on it has left as well, so its bridge goes on to the left.
#[test]
fn shot_leaves_a_builder_on_a_crate_at_the_edge_alone() {
    let mut level = bank();
    level.ground = vec![(0..1024, 0..64, Earth), (0..184, 64..74, Earth)];
    let mut sim = start(&level);
    let kind = CrateKind::Heavy;
    act(
        &mut sim,
        Action::Crate {
            kind,
            x: 193,
            y: 80,
        },
    );
    run(&mut sim, 200);
    act(&mut sim, Action::Bucket);
    sim.add_walker(Vector::new(END - 0.5, 76.0));
    let builder = sim.walkers.last_mut().unwrap();
    builder.facing = Facing::Left;
    builder.state = State::Bridge {
        steps: 0,
        worked: 10,
        waited: 0,
    };
    act(&mut sim, Action::Fire);
    assert_eq!(sim.walkers()[0].facing, Facing::Left);
    run(&mut sim, 60);
    let now = &sim.walkers()[0];
    assert!(
        matches!(now.state, State::Bridge { steps: 1.., .. }),
        "{now:?}"
    );
}

/// With nobody at the side, the shot is the same as after a click and Fire, and in an empty bucket
/// the same as from one that never was open.
#[test]
fn fire_at_an_open_bucket_throws_the_same() {
    for count in [0, 10] {
        let mut runs = [
            vec![Action::Fire],
            vec![Action::Bucket, Action::Fire],
            vec![Action::Fire, Action::Bucket],
            vec![Action::Fire],
        ]
        .map(|actions| (loaded(&bank(), count), actions));
        for tick in 0..400 {
            for (k, (sim, actions)) in runs.iter_mut().enumerate() {
                let refused = match tick {
                    // The last one stays closed.
                    20 if k < 3 => step(sim, &[Action::Bucket]).refused,
                    24 => {
                        let refused = step(sim, actions).refused;
                        // "Click right after the shot".
                        let late = (k == 2).then_some((1, Refusal::NotReady));
                        assert_eq!(refused, Vec::from_iter(late));
                        vec![]
                    }
                    _ => step(sim, &[]).refused,
                };
                assert_eq!(refused, vec![]);
            }
            let hashes = runs.each_ref().map(|(sim, _)| sim.hash());
            assert!(hashes[..3].iter().all(|h| *h == hashes[0]), "tick {tick}");
            if count == 0 && tick >= 24 {
                assert_eq!(hashes[3], hashes[0], "tick {tick}");
            }
        }
    }
}

/// "Fire while it is open and not ready": it stays open, and is wound at the same tick as ever.
#[test]
fn early_fire_leaves_the_bucket_open() {
    let mut sim = start(&bank());
    act(&mut sim, Action::Fire);
    while sim.catapult().unwrap().is_away() {
        run(&mut sim, 1);
    }
    act(&mut sim, Action::Bucket);
    while sim.catapult().unwrap().tension() < 1.0 {
        let refused = step(&mut sim, &[Action::Fire]).refused;
        let ready = sim.catapult().unwrap().tension() == 1.0;
        assert_eq!(refused, vec![(0, Refusal::NotReady)]);
        assert!(sim.catapult().unwrap().is_open());
        assert_eq!(sim.catapult().unwrap().is_ready(), ready);
    }
    act(&mut sim, Action::Fire);
    assert!(sim.catapult().unwrap().is_away());
}

/// "Fire with something in the way of the side": crates that still fall, lie or sleep there, and
/// walkers that lie there. The arm throws at once and gets up as fast as ever.
#[test]
fn nothing_in_the_way_stops_the_shot() {
    let shoot = |sim: &mut Simulation, case: &str| {
        act(sim, Action::Fire);
        let raised = (1..=35).any(|_| {
            run(sim, 1);
            sim.catapult_angle() > 0.98
        });
        assert!(raised, "{case}: the arm did not reach the crossbar");
        let ready = (0..600).any(|_| {
            run(sim, 1);
            sim.catapult().unwrap().is_ready()
        });
        assert!(ready, "{case}: never ready again");
        assert_eq!(sim.lost(), 0, "{case}");
    };
    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for x in (192..=210).step_by(2) {
            for wait in [10, 60, 200] {
                let mut sim = opened(10);
                act(&mut sim, Action::Crate { kind, x, y: 100 });
                run(&mut sim, wait);
                shoot(&mut sim, &format!("{kind:?} at {x} after {wait}"));
            }
        }
    }
    for x in 194..=206 {
        let mut level = bank();
        level.walkers = (0..5)
            .map(|k| Vector::new(x as f32 + 0.3 * k as f32, 74.0))
            .collect();
        let mut sim = start(&level);
        act(&mut sim, Action::Bucket);
        for i in 0..5 {
            if !is_body(&sim.walkers()[i]) {
                sim.throw(i, Vector::ZERO);
            }
        }
        run(&mut sim, 12);
        assert!(sim.walkers().iter().any(is_body));
        shoot(&mut sim, &format!("walkers lying at {x}"));
    }
}

/// "Arm away or being wound".
#[test]
fn bucket_opens_only_while_the_arm_lies_level() {
    let ready = |opens: bool| {
        let mut sim = start(&bank());
        act(&mut sim, Action::Fire);
        let mut opened = false;
        for tick in 1.. {
            let catapult = sim.catapult().unwrap();
            if catapult.is_away() {
                let refused = step(&mut sim, &[Action::Bucket]).refused;
                assert_eq!(refused, vec![(0, Refusal::NotReady)], "tick {tick}");
                assert!(!sim.catapult().unwrap().is_open());
            } else if opens && !opened {
                assert!(catapult.tension() < 0.1);
                act(&mut sim, Action::Bucket);
                opened = true;
            } else {
                run(&mut sim, 1);
            }
            if sim.catapult().unwrap().tension() == 1.0 {
                assert_eq!(sim.catapult().unwrap().is_open(), opens);
                return tick;
            }
        }
        unreachable!()
    };
    assert_eq!(ready(false), ready(true));
    // A level without a catapult has nothing to open.
    let mut sim = start(&flat(256, 256, 64));
    let refused = step(&mut sim, &[Action::Bucket]).refused;
    assert_eq!(refused, vec![(0, Refusal::NotReady)]);
}

/// "Blocker in the open bucket".
#[test]
fn blocker_in_the_open_bucket() {
    let mut sim = loaded(&bank(), 10);
    act(
        &mut sim,
        Action::Assign {
            walker: 5,
            skill: Skill::Block,
        },
    );
    run(&mut sim, 60);
    let at = walker(&sim, 5).feet.x;
    let behind = |sim: &Simulation| sim.walkers().iter().filter(|w| w.feet.x > at).count();
    let held = behind(&sim);
    assert!(held > 0);
    act(&mut sim, Action::Bucket);
    run(&mut sim, 300);
    assert_eq!((behind(&sim), on_the_bank(&sim)), (held, 9 - held));
    act(&mut sim, Action::Release { walker: 5 });
    run(&mut sim, 60);
    assert_eq!(aboard(&sim), 0);
}

/// "Crate in the way of the side": light and heavy, at every place across it, with walkers in the
/// bucket and beside the crate.
#[test]
fn side_closes_against_a_crate() {
    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for x in 192..=210 {
            let case = format!("{kind:?} at {x}");
            let mut sim = opened(10);
            run(&mut sim, 60);
            act(&mut sim, Action::Crate { kind, x, y: 100 });
            run(&mut sim, 60);
            act(&mut sim, Action::Bucket);
            let mut fastest = 0f32;
            for _ in 0..240 {
                run(&mut sim, 1);
                let body = &sim.world.bodies[sim.crates[0].body];
                fastest = fastest.max(body.linvel().length());
            }
            assert_eq!(sim.lost(), 0, "{case}");
            assert!(fastest < 100.0, "{case}: flung at {fastest}");
            act(&mut sim, Action::Fire);
            run(&mut sim, 600);
            assert!(sim.catapult().unwrap().is_ready(), "{case}");
        }
    }
}

/// A crate that sleeps across the folded side is pushed away as well: nothing else would wake it.
#[test]
fn side_pushes_a_resting_crate_away() {
    // The side covers the columns 200 to 202, up to row 82.
    let in_the_side = |sim: &Simulation| {
        let middle = crate_middle(sim, 0);
        middle.y < 81.0 && middle.x - 6.0 < END + 1.5 && middle.x + 6.0 > END + 0.5
    };
    let mut slept = 0;
    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for x in 196..=206 {
            let mut sim = opened(5);
            run(&mut sim, 200);
            act(&mut sim, Action::Crate { kind, x, y: 96 });
            run(&mut sim, 200);
            let body = sim.crates[0].body;
            slept += usize::from(in_the_side(&sim) && sim.world.bodies[body].is_sleeping());
            act(&mut sim, Action::Bucket);
            run(&mut sim, 300);
            assert!(!in_the_side(&sim), "{kind:?} at {x}");
        }
    }
    assert!(slept >= 10, "{slept}");
}

/// A crate that has come to rest on top of the side falls when the side goes. One in an open bucket
/// does not keep those below it from getting up.
#[test]
fn crate_at_the_open_side() {
    let mut sim = start(&bank());
    let kind = CrateKind::Heavy;
    act(
        &mut sim,
        Action::Crate {
            kind,
            x: 201,
            y: 94,
        },
    );
    run(&mut sim, 600);
    let body = sim.crates[0].body;
    assert!(sim.world.bodies[body].is_sleeping());
    assert!(
        crate_middle(&sim, 0).y > 87.0,
        "it does not lie on the side"
    );
    act(&mut sim, Action::Bucket);
    run(&mut sim, 120);
    assert!(crate_middle(&sim, 0).y < 81.0);

    for kind in [CrateKind::Light, CrateKind::Heavy] {
        for x in (200..=224).step_by(4) {
            let mut sim = opened(10);
            act(&mut sim, Action::Crate { kind, x, y: 120 });
            run(&mut sim, 1320);
            let down = sim.walkers().iter().filter(|w| is_body(w)).count();
            assert_eq!((down, sim.lost()), (0, 0), "{kind:?} at {x}");
        }
    }
}

/// "Water in the open bucket".
#[test]
fn water_in_the_open_bucket() {
    let basin = |rows: usize| {
        let mut level = bank();
        level.ground = vec![
            (0..1024, 0..64, Rock),
            (100..200, 64..74, Rock),
            (90..100, 64..120, Rock),
            (270..290, 64..120, Rock),
        ];
        level.liquid = lattice(Vector::new(100.0, 64.0), 85, rows);
        level.liquid.retain(|p| {
            let ground = p.x < 201.0 && p.y < 75.0;
            !ground && ((p.y - 72.0).abs() > 3.0 || p.x < 199.0)
        });
        level.walkers = in_bucket(HINGE, 3, 0.5);
        let mut sim = start(&level);
        act(&mut sim, Action::Bucket);
        sim
    };
    let mut wet = basin(7);
    run(&mut wet, 180);
    assert_eq!(on_the_bank(&wet), 3, "{:?}", wet.walkers());
    let mut deep = basin(18);
    let mut carried = 0;
    for _ in 0..300 {
        run(&mut deep, 1);
        carried = carried.max(deep.walkers().iter().filter(|w| is_body(w)).count());
    }
    assert_eq!(carried, 3);
}

/// A walker that falls there finds nothing to stand on while the side is folded.
#[test]
fn folded_side_carries_nobody() {
    let mut sim = start(&bank());
    let covered = |sim: &Simulation| sim.occupancy.at(END as i32 + 1, 80) == Cover::Arm;
    run(&mut sim, 1);
    assert!(covered(&sim));
    act(&mut sim, Action::Bucket);
    assert!(!covered(&sim));
    act(&mut sim, Action::Bucket);
    assert!(covered(&sim));
}

/// Nothing is built or placed where the side was, so that it can close again.
#[test]
fn place_of_the_side_stays_free() {
    let mut sim = start(&bank());
    act(&mut sim, Action::Bucket);
    let place = Action::Crate {
        kind: CrateKind::Light,
        x: END as i32 + 1,
        y: 80,
    };
    let refused = step(&mut sim, &[place]).refused;
    assert_eq!(refused, vec![(0, Refusal::NotFree)]);
}

/// Where the player can click: the bucket with those in it, wherever the arm is, and the folded
/// side while it lies there.
#[test]
fn bucket_is_found_by_the_aim() {
    let mut sim = start(&bank());
    let at = |x: f32, y: f32| Vector::new(END + x, y);
    let inside = [at(1.0, 80.0), at(12.0, 73.0), at(23.0, 83.0)];
    let outside = [
        at(-1.0, 75.0),
        at(26.0, 75.0),
        at(12.0, 86.0),
        at(12.0, 68.0),
    ];
    assert!(inside.iter().all(|p| sim.is_on_bucket(*p)));
    assert!(!outside.iter().any(|p| sim.is_on_bucket(*p)));
    act(&mut sim, Action::Bucket);
    assert!(sim.is_on_bucket(outside[0]) && !sim.is_on_bucket(at(-9.0, 75.0)));
    act(&mut sim, Action::Bucket);
    act(&mut sim, Action::Fire);
    run(&mut sim, 40);
    assert!(!inside.iter().any(|p| sim.is_on_bucket(*p)));
    let turn = Vector::new(-RAISED.cos(), RAISED.sin());
    let hinge = Vector::new(HINGE.0 as f32, HINGE.1 as f32);
    assert!(sim.is_on_bucket(hinge + turn * 48.0));
}
