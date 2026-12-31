//! `walker-skills`, "Tunnel" and "Where a passage goes".

use super::*;
use crate::simulation::{Clearing, CrateKind, Refusal};
use crate::terrain::Material;
use crate::walker::{Cause, Facing, Skill};

/// A rectangle of ground as a level states it.
type Fill = (std::ops::Range<usize>, std::ops::Range<usize>, Material);

const GROUND: usize = 64;
const TOP: f32 = GROUND as f32;

fn tunnel(walker: u32) -> Action {
    let skill = Skill::Tunnel;
    Action::Assign { walker, skill }
}

fn tunnels(walker: &Walker) -> bool {
    matches!(walker.state, State::Tunnel { .. })
}

/// Whether it removes ground already, and not only walks up to it.
fn removes(walker: &Walker) -> bool {
    matches!(walker.state, State::Tunnel { floor: Some(_), .. })
}

/// Rock 64 high, a wall of earth 40 thick and 60 high from column 200 on, and rock at both ends of
/// the level.
fn wall() -> Level {
    let mut level = Level::empty("wall", 512, 256);
    level.ground = vec![
        (0..512, 0..GROUND, Rock),
        (0..20, GROUND..200, Rock),
        (492..512, GROUND..200, Rock),
        (200..240, GROUND..124, Earth),
    ];
    level.walkers = vec![Vector::new(180.0, TOP)];
    level
}

/// Starts the level and gives the first walker Tunnel, facing this way.
fn tunnelling(level: &Level, facing: Facing) -> Simulation {
    let mut sim = start(level);
    run(&mut sim, 1);
    sim.walkers[0].facing = facing;
    act(&mut sim, tunnel(0));
    assert!(tunnels(walker(&sim, 0)), "{:?}", walker(&sim, 0));
    sim
}

/// Advances while the first walker has the skill. Returns the number of ticks.
fn finish(sim: &mut Simulation) -> u32 {
    for tick in 0..1200 {
        if !tunnels(walker(sim, 0)) {
            return tick;
        }
        run(sim, 1);
    }
    panic!("it never ends: {:?}", walker(sim, 0));
}

/// Gives a walker Tunnel. Returns why not, and checks that a refusal changes nothing.
fn refused(sim: &mut Simulation, id: u32) -> Option<Refusal> {
    let before = sim.hash();
    let reason = sim.assign(id, Skill::Tunnel).err();
    assert_eq!(sim.hash() == before, reason.is_some());
    reason
}

/// The empty cells in a box.
fn empty(sim: &Simulation, x: std::ops::Range<i32>, y: std::ops::Range<i32>) -> usize {
    let cells = y.flat_map(|y| x.clone().map(move |x| (x, y)));
    cells.filter(|(x, y)| !sim.terrain().solid(*x, *y)).count()
}

/// The passage itself: 12 high, level, 1 cell in 4 ticks, the same to both sides, and nothing else
/// is removed.
#[test]
fn level_passage() {
    for facing in [Facing::Right, Facing::Left] {
        let mut level = wall();
        if facing == Facing::Left {
            level.walkers = vec![Vector::new(260.0, TOP)];
        }
        let before = start(&level);
        let mut sim = tunnelling(&level, facing);
        let mut from = None;
        while tunnels(walker(&sim, 0)) {
            run(&mut sim, 1);
            let now = walker(&sim, 0);
            assert_eq!(now.feet.y, TOP);
            if removes(now) {
                let first = *from.get_or_insert((sim.tick(), now.feet.x));
                let way = (now.feet.x - first.1).abs();
                assert_eq!(way as u32, (sim.tick() - first.0) / 4);
            }
        }
        assert_eq!(empty(&sim, 200..240, 64..76), 40 * 12, "{facing:?}");
        let solid = |sim: &Simulation| empty(sim, 0..512, 0..256);
        assert_eq!(solid(&sim) - solid(&before), 40 * 12, "{facing:?}");
        run(&mut sim, 30);
        let now = walker(&sim, 0);
        assert_eq!((now.state, now.facing), (State::Walk, facing));
        assert!(now.feet.x > 240.0 || facing == Facing::Left && now.feet.x < 200.0);
    }
}

/// "Through a wall" and "Close behind": whoever reaches the end of the passage turns round, comes
/// back from the end of the level, and nobody is thrown, stuck or lost.
#[test]
fn through_a_wall() {
    for gap in [4.0, 7.0, 15.0] {
        let mut level = wall();
        let feet = |i: u8| Vector::new(180.0 - gap * f32::from(i), TOP);
        level.walkers = (0..10).map(feet).collect();
        let mut sim = tunnelling(&level, Facing::Right);
        let mut out = [None; 10];
        let mut turned = 0;
        for _ in 0..1800 {
            run(&mut sim, 1);
            for walker in sim.walkers() {
                assert!(!is_body(walker), "{walker:?}");
                turned += u32::from(walker.facing == Facing::Left && out.contains(&None));
                let at = &mut out[walker.id as usize];
                if walker.feet.x > 245.0 && at.is_none() {
                    *at = Some(walker.facing);
                }
            }
        }
        assert_eq!(out, [Some(Facing::Right); 10], "{gap} apart");
        assert!(turned > 0, "nobody was close behind, {gap} apart");
    }
}

/// "Through a wall" without anybody close behind: they walk through without turning.
#[test]
fn followers_far_behind() {
    let mut level = wall();
    level.walkers = (0..10u8)
        .map(|i| {
            Vector::new(
                if i == 0 {
                    194.0
                } else {
                    105.0 - 8.0 * f32::from(i)
                },
                TOP,
            )
        })
        .collect();
    let mut sim = tunnelling(&level, Facing::Right);
    for _ in 0..500 {
        run(&mut sim, 1);
        assert!(sim.walkers().iter().all(|w| w.facing == Facing::Right));
    }
    assert!(sim.walkers().iter().all(|w| w.feet.x > 240.0));
}

/// "Rock inside", also where rock fills only a part of the height, and "Rock above".
#[test]
fn rock_inside() {
    for (rows, passes) in [
        (64..124, false),
        (64..65, false),
        (69..71, false),
        (73..74, false),
        (74..76, true),
        (76..124, true),
    ] {
        let mut level = wall();
        level.ground.push((220..225, rows.clone(), Rock));
        let mut sim = tunnelling(&level, Facing::Right);
        let rock = |sim: &Simulation| {
            let cells = sim.terrain().cells().iter();
            cells.filter(|c| **c == Rock).count()
        };
        let before = rock(&sim);
        finish(&mut sim);
        run(&mut sim, 20);
        assert_eq!(rock(&sim), before, "{rows:?}");
        let now = walker(&sim, 0);
        let facing = if passes { Facing::Right } else { Facing::Left };
        assert_eq!((now.state, now.facing), (State::Walk, facing), "{rows:?}");
        assert_eq!(now.feet.x > 240.0, passes, "{rows:?}");
        let reached = if passes { 240 } else { 220 };
        assert_eq!(
            empty(&sim, 200..reached, 64..74),
            (reached as usize - 200) * 10
        );
        if !passes {
            assert_eq!(empty(&sim, 225..240, 64..124), 0, "{rows:?}");
        }
    }
}

/// "Nothing to remove", and "Something in between": what stops the walker first decides.
#[test]
fn nothing_to_remove() {
    let refused_with = |change: &dyn Fn(&mut Level)| {
        let mut level = wall();
        change(&mut level);
        let mut sim = start(&level);
        run(&mut sim, 60);
        refused(&mut sim, 0)
    };
    // From here the wall begins about 20 cells ahead.
    let at = |x: f32| vec![Vector::new(x, TOP)];
    let possible = |x: f32| refused_with(&|level| level.walkers = at(x));
    assert_eq!(possible(150.0), None);
    assert_eq!(possible(40.0), Some(Refusal::NotPossible), "open ground");
    let cases: Vec<(&str, Fill)> = vec![
        ("a wall of rock", (200..240, 64..124, Rock)),
        ("rock before earth", (198..200, 64..124, Rock)),
        ("a low step", (200..240, 68..124, Material::Empty)),
        ("an edge", (190..196, 40..64, Material::Empty)),
        ("rock at the height of the body", (200..210, 70..72, Rock)),
    ];
    for (name, ground) in cases {
        let result = refused_with(&|level| {
            level.walkers = at(150.0);
            level.ground.push(ground.clone());
        });
        assert_eq!(result, Some(Refusal::NotPossible), "{name}");
    }
    // A crate and a blocking walker before the wall.
    let mut level = wall();
    level.walkers = vec![Vector::new(120.0, TOP), Vector::new(188.0, TOP)];
    let mut sim = start(&level);
    run(&mut sim, 1);
    act(
        &mut sim,
        Action::Assign {
            walker: 1,
            skill: Skill::Block,
        },
    );
    run(&mut sim, 110);
    assert_eq!(
        refused(&mut sim, 0),
        Some(Refusal::NotPossible),
        "a blocker"
    );
    act(&mut sim, Action::Release { walker: 1 });
    assert_eq!(refused(&mut sim, 0), None);
    let mut level = wall();
    level.walkers = at(150.0);
    let mut sim = start(&level);
    sim.add_crate(Vector::new(190.0, 70.0), 12.0, 3.0);
    run(&mut sim, 30);
    assert_eq!(refused(&mut sim, 0), Some(Refusal::NotPossible), "a crate");
}

/// "Nothing to remove" up to 30 cells ahead, whatever the walker's exact place.
#[test]
fn reach() {
    for shift in [0.0, 0.25, 0.5, 0.75] {
        for distance in 24..36 {
            let mut level = wall();
            level.walkers = vec![Vector::new(200.0 - distance as f32 + shift, TOP)];
            let mut sim = start(&level);
            run(&mut sim, 1);
            let away = 200.0 - walker(&sim, 0).feet.x;
            let result = refused(&mut sim, 0);
            // Cells are whole, so less than one makes no difference.
            assert!(result.is_some() || away < 31.0, "{away} cells");
            assert!(result.is_none() || away > 30.0, "{away} cells");
            if result.is_none() {
                run(&mut sim, 60);
                assert!(removes(walker(&sim, 0)), "{away} cells");
            }
        }
    }
}

/// "Nothing to remove" in the bucket, and twice to the same walker.
#[test]
fn refused_in_the_bucket_and_twice() {
    let mut level = Level::sandbox();
    let hinge = level.catapult.unwrap();
    level.walkers = in_bucket(hinge, 3, 0.5);
    let mut sim = Simulation::new(&level, 0, THREADS);
    run(&mut sim, 5);
    for id in 0..3 {
        assert!(sim.is_kept(walker(&sim, id)));
        assert_eq!(refused(&mut sim, id), Some(Refusal::NotPossible));
    }
    let mut sim = tunnelling(&wall(), Facing::Right);
    assert_eq!(refused(&mut sim, 0), Some(Refusal::NotPossible));
    run(&mut sim, 100);
    assert_eq!(refused(&mut sim, 0), Some(Refusal::NotPossible));
}

/// "Floor ends", by the player and by an old shaft in the way.
#[test]
fn floor_ends() {
    let mut level = wall();
    level.ground[0].2 = Earth;
    level.ground.push((0..512, 0..30, Rock));
    let mut sim = tunnelling(&level, Facing::Right);
    run(&mut sim, 60);
    let x = walker(&sim, 0).feet.x as i32;
    let (y, radius) = (60, 8);
    act(&mut sim, Action::Carve { x, y, radius });
    assert!(matches!(walker(&sim, 0).state, State::Fall { .. }));
    run(&mut sim, 60);
    let now = walker(&sim, 0).state;
    assert!(matches!(now, State::Walk | State::Stand), "{now:?}");

    // Somebody dug down through the wall before.
    level.ground.push((216..224, 30..124, Material::Empty));
    let mut sim = tunnelling(&level, Facing::Right);
    finish(&mut sim);
    run(&mut sim, 120);
    let now = walker(&sim, 0);
    assert!(!tunnels(now) && now.feet.y == 30.0, "{now:?}");
    assert_eq!(empty(&sim, 224..240, 64..124), 0);
}

/// "Old hole": a hollow that ends within reach does not end the skill, a longer one does.
#[test]
fn old_holes() {
    for (length, goes_on) in [(3, true), (8, false)] {
        let mut level = wall();
        level
            .ground
            .push((215..215 + length, 64..90, Material::Empty));
        let mut sim = tunnelling(&level, Facing::Right);
        finish(&mut sim);
        run(&mut sim, 60);
        let through = empty(&sim, 200..240, 64..76) == 40 * 12;
        assert_eq!(through, goes_on, "{length} long");
        let facing = if goes_on { Facing::Right } else { Facing::Left };
        assert_eq!(walker(&sim, 0).facing, facing, "{length} long");
    }
}

/// "Low step behind the wall": a bridge or a gentle slope that others can climb stays.
#[test]
fn leaves_low_steps_alone() {
    for gap in 0..10 {
        let mut level = wall();
        for step in 0..10 {
            let x = 240 + gap + 4 * step;
            let y = GROUND + 2 * step;
            level.ground.push((x..x + 6, y..y + 2, Material::Bridge));
        }
        let bridge = |sim: &Simulation| {
            let cells = sim.terrain().cells().iter();
            cells.filter(|c| **c == Material::Bridge).count()
        };
        let before = bridge(&start(&level));
        let mut sim = tunnelling(&level, Facing::Right);
        finish(&mut sim);
        assert_eq!(bridge(&sim), before, "{gap} cells behind the wall");
        let highest = (0..200).map(|_| {
            run(&mut sim, 1);
            walker(&sim, 0).feet.y
        });
        assert_eq!(highest.fold(0.0, f32::max), TOP + 20.0, "{gap}");
    }
}

/// A bridge from behind is ground that is too high to climb, so the passage goes through it.
#[test]
fn through_a_bridge() {
    let mut level = wall();
    level.ground.truncate(3);
    for step in 0..12 {
        let (x, y) = (260 - 4 * step, GROUND + 2 * step);
        level.ground.push((x..x + 6, y..y + 2, Material::Bridge));
    }
    level.walkers = vec![Vector::new(225.0, TOP)];
    let mut sim = tunnelling(&level, Facing::Right);
    finish(&mut sim);
    run(&mut sim, 120);
    let now = walker(&sim, 0);
    assert_eq!((now.facing, now.feet.y), (Facing::Right, TOP));
    assert!(now.feet.x > 266.0, "{now:?}");
}

/// "Into a pool".
#[test]
fn into_a_pool() {
    let mut level = wall();
    // The pool is 60 deep and stands behind 20 cells of the wall.
    level.ground.push((220..440, GROUND..124, Material::Empty));
    level.ground.push((440..450, GROUND..140, Rock));
    level.liquid = lattice(Vector::new(220.0, TOP), 110, 25);
    level.walkers = vec![Vector::new(180.0, TOP), Vector::new(150.0, TOP)];
    let mut sim = Simulation::new(&level, 0, THREADS);
    run(&mut sim, 1);
    act(&mut sim, tunnel(0));
    let mut carried = false;
    for _ in 0..400 {
        run(&mut sim, 1);
        let now = walker(&sim, 0);
        carried |= matches!(now.state, State::Body { afloat: true, .. });
        assert!(!carried || !tunnels(now), "{now:?}");
    }
    assert!(carried, "{:?}", walker(&sim, 0));
    let out = sim.liquid().positions().iter().filter(|p| p.x < 200.0);
    assert!(out.count() > 300);
    assert_eq!(sim.liquid().positions().len(), 110 * 25);
}

/// "Crate above", light and heavy, and "Crate in the way": it turns round at one in the passage.
#[test]
fn crates() {
    for density in [0.3, 3.0] {
        let mut level = wall();
        // The passage takes away all that is left of the wall.
        level.ground.push((200..240, 76..124, Material::Empty));
        level.walkers = vec![Vector::new(150.0, TOP)];
        let mut sim = start(&level);
        sim.add_crate(Vector::new(226.0, 82.0), 12.0, density);
        run(&mut sim, 60);
        assert!((crate_middle(&sim, 0).y - 82.0).abs() < 0.5);
        act(&mut sim, tunnel(0));
        let mut lost = 0;
        for _ in 0..600 {
            lost += step(&mut sim, &[]).lost.len();
        }
        assert!(crate_middle(&sim, 0).y < 72.0, "it falls into the passage");
        assert_eq!(lost, 0);
        assert!(!tunnels(walker(&sim, 0)));
    }
    let mut level = wall();
    level.ground.push((212..240, 64..100, Material::Empty));
    let mut sim = start(&level);
    sim.add_crate(Vector::new(219.0, 70.0), 12.0, 3.0);
    run(&mut sim, 1);
    act(&mut sim, tunnel(0));
    finish(&mut sim);
    run(&mut sim, 10);
    let now = walker(&sim, 0);
    assert_eq!((now.state, now.facing), (State::Walk, Facing::Left));
}

/// It turns round at a blocking walker, on its way to the ground and in the passage.
#[test]
fn turns_at_a_blocking_walker() {
    for (ticks, begun) in [(5, false), (60, true)] {
        let mut level = wall();
        level.walkers.push(Vector::new(150.0, TOP));
        let mut sim = tunnelling(&level, Facing::Right);
        run(&mut sim, ticks);
        assert_eq!(removes(walker(&sim, 0)), begun);
        sim.walkers[1].feet = walker(&sim, 0).feet + Vector::new(3.0, 0.0);
        let skill = Skill::Block;
        act(&mut sim, Action::Assign { walker: 1, skill });
        run(&mut sim, 5);
        let now = walker(&sim, 0);
        assert_eq!((now.state, now.facing), (State::Walk, Facing::Left));
    }
}

/// Two passages from both sides become one, also when one of them lies a step higher. When they are
/// further apart, nobody is stuck.
#[test]
fn from_both_sides() {
    for higher in [0, 3, 8] {
        let mut level = wall();
        level.ground.push((240..492, GROUND..GROUND + higher, Rock));
        let other = Vector::new(262.0, (GROUND + higher) as f32);
        level.walkers = vec![Vector::new(178.0, TOP), other];
        let mut sim = start(&level);
        run(&mut sim, 1);
        sim.walkers[1].facing = Facing::Left;
        assert_eq!(step(&mut sim, &[tunnel(0), tunnel(1)]).refused, vec![]);
        for _ in 0..400 {
            run(&mut sim, 1);
            assert!(!sim.walkers().iter().any(is_body), "{higher} higher");
        }
        assert!(!sim.walkers().iter().any(tunnels), "{higher} higher");
        if higher < 8 {
            assert!(walker(&sim, 0).feet.x > 240.0, "{higher} higher");
            assert!(walker(&sim, 1).feet.x < 200.0, "{higher} higher");
        }
    }
}

/// The passage lies at the height of the ground before the wall, not where the skill was given.
#[test]
fn up_and_down_to_the_wall() {
    for rises in [true, false] {
        let mut level = wall();
        for step in 0..4 {
            let height = if rises { step } else { 3 - step } * 3;
            let from = 180 + 5 * step;
            level
                .ground
                .push((from..from + 5, GROUND..GROUND + height, Rock));
        }
        let floor = if rises {
            level.ground.push((195..512, GROUND..GROUND + 9, Rock));
            level.ground.push((200..240, GROUND + 9..124, Earth));
            level.ground.push((492..512, GROUND..200, Rock));
            GROUND + 9
        } else {
            level.ground.push((20..180, GROUND..GROUND + 9, Rock));
            GROUND
        };
        level.walkers = vec![Vector::new(
            174.0,
            (GROUND + if rises { 0 } else { 9 }) as f32,
        )];
        let mut sim = tunnelling(&level, Facing::Right);
        finish(&mut sim);
        let floor = floor as i32;
        assert_eq!(empty(&sim, 200..240, floor..floor + 12), 40 * 12);
        assert_eq!(empty(&sim, 200..240, floor + 12..124), 0);
        run(&mut sim, 30);
        assert!(walker(&sim, 0).feet.x > 245.0);
    }
}

/// "Slope before the wall" for the walker's exact place and a narrow last step: only the wall loses
/// ground.
#[test]
fn steps_before_the_wall_stay() {
    for rises in [true, false] {
        for tread in 1..=6 {
            for height in 1..=4 {
                for part in 0..8 {
                    let mut level = wall();
                    let edge = 200 - tread;
                    let (from, to) = if rises { (edge, 240) } else { (20, edge) };
                    level
                        .ground
                        .push((from..to, GROUND..GROUND + height, Earth));
                    let feet = if rises { GROUND } else { GROUND + height };
                    let x = 180.0 + part as f32 / 8.0;
                    level.walkers = vec![Vector::new(x, feet as f32)];
                    let before = empty(&start(&level), 0..200, 0..256);
                    let mut sim = tunnelling(&level, Facing::Right);
                    finish(&mut sim);
                    let case = format!("rises {rises}, tread {tread}, height {height}, at {x}");
                    assert_eq!(empty(&sim, 0..200, 0..256), before, "{case}");
                    run(&mut sim, 30);
                    assert!(walker(&sim, 0).feet.x > 240.0, "{case}");
                }
            }
        }
    }
}

/// "Low step below a low roof": it leaves no room for a walker, so it goes with the ground, and
/// stays when there is room.
#[test]
fn low_steps_below_a_roof() {
    for (roof, stays) in [(76, false), (77, false), (78, true)] {
        let mut level = wall();
        level.ground.push((240..300, roof..124, Earth));
        for step in 0..3 {
            let (x, y) = (240 + 4 * step, GROUND + 2 * step);
            level.ground.push((x..x + 6, y..y + 2, Material::Bridge));
        }
        let bridge = |sim: &Simulation| {
            let cells = sim.terrain().cells().iter();
            cells.filter(|c| **c == Material::Bridge).count()
        };
        let before = bridge(&start(&level));
        let mut sim = tunnelling(&level, Facing::Right);
        finish(&mut sim);
        run(&mut sim, 200);
        assert_eq!(bridge(&sim), if stays { before } else { 0 }, "{roof}");
        let now = walker(&sim, 0);
        assert!(stays || now.feet.x > 300.0, "{roof}: {now:?}");
    }
}

/// "Low rock step": it climbs up to 2 cells of rock in a hole and goes on. On 3 it has no room.
#[test]
fn low_rock_step_in_a_hole() {
    for (height, passes) in [(1, true), (2, true), (3, false), (4, false)] {
        let mut level = wall();
        let top = GROUND + height;
        level.ground.push((215..218, top..90, Material::Empty));
        level.ground.push((215..260, GROUND..top, Rock));
        let mut sim = tunnelling(&level, Facing::Right);
        finish(&mut sim);
        run(&mut sim, 60);
        let now = walker(&sim, 0);
        assert_eq!(now.facing == Facing::Right, passes, "{height}: {now:?}");
        assert_eq!(now.feet.x > 240.0, passes, "{height}: {now:?}");
    }
}

/// "Low rock step" with room above it: the walker turns round at 3 and 4 cells. The skill does not
/// lead it onto the step, where the roof of its passage and the rest of the wall would shut it in.
#[test]
fn turns_round_at_a_high_rock_step() {
    for height in [3, 4] {
        for (length, from, width) in [(4, 2, 2), (4, 2, 45), (3, 1, 2), (5, 2, 3), (5, 3, 2)] {
            let mut level = wall();
            let step = 215 + from;
            level
                .ground
                .push((215..215 + length, GROUND..90, Material::Empty));
            level
                .ground
                .push((step..step + width, GROUND..GROUND + height, Rock));
            level.walkers = vec![Vector::new(190.0, TOP)];
            let mut sim = tunnelling(&level, Facing::Right);
            finish(&mut sim);
            // Walking turns it round when the skill ends before the step.
            run(&mut sim, 60);
            let case = format!("{height} high, hole {length}, step {width} from {from}");
            let now = walker(&sim, 0);
            assert_eq!(
                (now.state, now.facing),
                (State::Walk, Facing::Left),
                "{case}"
            );
            assert!(now.feet.x < 200.0, "{case}: {now:?}");
        }
    }
}

/// "Something in between" behind a last step: whoever gets Tunnel removes ground, and otherwise it
/// is refused and not used up.
#[test]
fn blocker_close_behind_a_step() {
    let mut outcomes = [0, 0];
    for rise in [0, 2, 4] {
        for thick in 1..=3 {
            for gap in 0..=4 {
                let mut level = wall();
                let floor = GROUND + rise;
                level.ground.pop();
                level.ground.push((199..300, GROUND..floor, Rock));
                level.ground.push((200..200 + thick, floor..124, Earth));
                let behind = (201 + thick + gap) as f32;
                level.walkers.push(Vector::new(behind, floor as f32));
                let mut sim = start(&level);
                run(&mut sim, 1);
                let skill = Skill::Block;
                act(&mut sim, Action::Assign { walker: 1, skill });
                let accepted = refused(&mut sim, 0).is_none();
                outcomes[usize::from(accepted)] += 1;
                if accepted {
                    let before = empty(&sim, 0..512, 0..256);
                    finish(&mut sim);
                    let case = format!("rise {rise}, thick {thick}, gap {gap}");
                    assert!(empty(&sim, 0..512, 0..256) > before, "{case}");
                }
            }
        }
    }
    assert!(outcomes.iter().all(|n| *n > 0), "{outcomes:?}");
}

/// Another skill replaces it, and it replaces another one. What is learnt stays.
#[test]
fn with_other_skills() {
    let mut level = wall();
    level.ground[0].2 = Earth;
    let mut sim = tunnelling(&level, Facing::Right);
    let give = |skill| Action::Assign { walker: 0, skill };
    run(&mut sim, 60);
    let learn = [give(Skill::Swim), give(Skill::SoftLanding)];
    assert_eq!(step(&mut sim, &learn).refused, vec![]);
    assert!(removes(walker(&sim, 0)), "it goes on");
    act(&mut sim, give(Skill::Block));
    let front = empty(&sim, 200..240, 64..76);
    run(&mut sim, 30);
    assert_eq!(empty(&sim, 200..240, 64..76), front);
    act(&mut sim, tunnel(0));
    finish(&mut sim);
    let now = walker(&sim, 0);
    assert!(now.can_swim() && now.can_land_softly() && now.feet.x > 230.0);

    // One that can land softly falls out of a passage high above the ground.
    let mut level = wall();
    level.ground = vec![
        (0..512, 0..20, Rock),
        (100..200, 20..220, Rock),
        (180..200, 220..240, Earth),
    ];
    level.walkers = vec![Vector::new(165.0, 220.0)];
    let mut sim = tunnelling(&level, Facing::Right);
    act(&mut sim, give(Skill::SoftLanding));
    finish(&mut sim);
    run(&mut sim, 300);
    assert_eq!((walker(&sim, 0).feet.y, sim.lost()), (20.0, 0));

    // One that can swim swims when water ends the skill.
    let mut level = wall();
    level.ground.push((220..440, GROUND..124, Material::Empty));
    level.ground.push((440..450, GROUND..140, Rock));
    level.liquid = lattice(Vector::new(220.0, TOP), 110, 25);
    let mut sim = Simulation::new(&level, 0, THREADS);
    run(&mut sim, 1);
    assert_eq!(
        step(&mut sim, &[tunnel(0), give(Skill::Swim)]).refused,
        vec![]
    );
    let mut swam = false;
    for _ in 0..500 {
        run(&mut sim, 1);
        swam |= walker(&sim, 0).swims();
    }
    assert!(swam);
}

/// Clear all ends a walker that tunnels or walks up to the ground, and removes no ground after it.
#[test]
fn clear_all_while_it_tunnels() {
    for before in [0, 60] {
        let mut sim = tunnelling(&wall(), Facing::Right);
        run(&mut sim, before);
        act(&mut sim, Action::Clear);
        // So late that it still has the skill.
        sim.clearing = Some(Clearing::Countdown(5));
        run(&mut sim, 4);
        assert!(tunnels(walker(&sim, 0)));
        let ground = sim.terrain().cells().to_vec();
        let report = &run(&mut sim, 1)[0];
        assert_eq!(report.lost.len(), 1);
        assert_eq!(report.lost[0].cause, Cause::Cleared { afloat: false });
        run(&mut sim, 60);
        let left = sim.terrain().cells();
        let changed = ground.iter().zip(left).filter(|(a, b)| a != b).count();
        assert!(
            changed <= 12,
            "{changed} cells: at most the column of that tick"
        );
        assert_eq!(sim.clearing(), None);
    }
}

/// "Past the exit".
#[test]
fn past_the_exit() {
    let mut level = wall();
    level.exit = Some(Vector::new(215.0, TOP));
    let mut sim = tunnelling(&level, Facing::Right);
    finish(&mut sim);
    assert_eq!((sim.rescued(), walker(&sim, 0).facing), (0, Facing::Right));
    // Behind the wall it walks.
    level.exit = Some(Vector::new(250.0, TOP));
    let mut sim = tunnelling(&level, Facing::Right);
    run(&mut sim, 300);
    assert_eq!(sim.rescued(), 1);
}

/// Beside the catapult: the passage comes out before the arm, behind the hinge and below the raised
/// arm, with a shot at 30 moments and one more after the passage is finished. The arm never stops
/// the passage nor hits the walker in it, and nobody is stuck in the skill, in the ground or at the
/// arm.
#[test]
fn beside_the_moving_arm() {
    const HINGE: (i32, i32) = (260, 72);
    let end = HINGE.0 as f32 - crate::catapult::ARM_LENGTH;
    // Where the wall stands, on which height, and from where the walker goes through it.
    let cases = [
        (160..200, 74, 150.0, Facing::Right),
        (275..310, 64, 320.0, Facing::Left),
        (215..240, 64, 206.0, Facing::Right),
    ];
    for (columns, floor, x, facing) in cases {
        let below = floor == 64 && columns.start < 260;
        for shot in (0..240).step_by(8) {
            let mut level = flat(1024, 512, 64);
            level.ground.push((0..end as usize, 64..74, Earth));
            level.ground.push((0..10, 74..120, Rock));
            level.ground.push((1014..1024, 64..120, Rock));
            let roof = if below { 70 } else { 110 };
            level.ground.push((columns.clone(), floor..roof, Earth));
            level.catapult = Some(HINGE);
            level.walkers = vec![Vector::new(x, floor as f32)];
            let mut sim = start(&level);
            run(&mut sim, 1);
            sim.walkers[0].facing = facing;
            assert_eq!(refused(&mut sim, 0), None, "{columns:?}");
            for tick in 0..900 {
                let fires = tick == shot || tick == shot + 330;
                let before = tunnels(walker(&sim, 0));
                step(&mut sim, if fires { &[Action::Fire] } else { &[] });
                let Some(now) = sim.walkers().first() else {
                    break;
                };
                let case = format!("{columns:?}, shot {shot}, tick {tick}: {now:?}");
                assert!(!before || !is_body(now), "{case}");
                assert!(is_body(now) || sim.fits(now.feet), "{case}");
                assert!(tick < 300 || !tunnels(now), "{case}");
            }
            let through = empty(
                &sim,
                columns.start as i32..columns.end as i32,
                floor as i32..floor as i32 + 12,
            );
            assert_eq!(through, columns.len() * 12, "{columns:?}, {shot}");
            assert!(
                sim.catapult().is_some_and(|c| c.is_ready()),
                "{columns:?}, {shot}"
            );
        }
    }
}

/// It uses one up, and another tool that the level does not offer stays refused.
#[test]
fn uses_one_up() {
    let mut level = wall();
    level.supply = crate::Supply::only(&[(crate::Item::Skill(Skill::Tunnel), 1)]);
    level.walkers.push(Vector::new(170.0, TOP));
    let mut sim = start(&level);
    run(&mut sim, 1);
    let both = step(&mut sim, &[tunnel(0), tunnel(1)]);
    assert_eq!(both.refused, vec![(1, Refusal::UsedUp)]);
    let kind = CrateKind::Light;
    let none = step(
        &mut sim,
        &[Action::Crate {
            kind,
            x: 100,
            y: 100,
        }],
    );
    assert_eq!(none.refused, vec![(0, Refusal::NotOffered)]);
}
