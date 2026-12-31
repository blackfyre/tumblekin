//! `skill-supply`: what a level offers, and what uses it up. And `launch-mechanics`, "No shot left".

use super::*;
use crate::simulation::{CrateKind, Refusal};
use crate::supply::{Item, Offer, Supply};
use crate::{Skill, trial_swim};

fn assign(walker: u32, skill: Skill) -> Action {
    Action::Assign { walker, skill }
}

/// Walkers on flat ground, 20 cells apart, in a level that offers this and nothing else.
fn offering(numbers: &[(Item, u8)], walkers: usize) -> Level {
    let mut level = flat(256, 256, 64);
    level.walkers = (0..walkers)
        .map(|k| Vector::new(60.0 + 20.0 * k as f32, 64.0))
        .collect();
    level.supply = Supply::only(numbers);
    level
}

/// The reasons of a tick's refusals, with the place of each action.
fn refused(sim: &mut Simulation, actions: &[Action]) -> Vec<(usize, Refusal)> {
    step(sim, actions).refused
}

/// "Not offered", for each skill and tool.
#[test]
fn not_offered() {
    let mut level = offering(&[], 1);
    level.hatch = Some(Vector::new(30.0, 80.0));
    level.catapult = Some((200, 72));
    let mut sim = start(&level);
    let (x, y) = (128, 100);
    let kind = CrateKind::Light;
    let actions = [
        assign(0, Skill::Dig),
        assign(0, Skill::Bridge),
        assign(0, Skill::Block),
        assign(0, Skill::Swim),
        assign(0, Skill::SoftLanding),
        assign(0, Skill::Tunnel),
        Action::Spawn,
        Action::Crate { kind, x, y },
        Action::Pour { x, y },
        Action::Carve { x, y, radius: 4 },
        Action::Fire,
    ];
    let expected: Vec<_> = (0..11).map(|place| (place, Refusal::NotOffered)).collect();
    assert_eq!(refused(&mut sim, &actions), expected);
    // The bucket and Clear all need no supply.
    assert_eq!(refused(&mut sim, &[Action::Bucket, Action::Clear]), []);
}

/// Every action that uses something up, in the order of [`Item::ALL`], each with its own number.
#[test]
fn accepted_actions_use_one_up() {
    let numbers: Vec<(Item, u8)> = Item::ALL.into_iter().zip(11..).collect();
    let mut level = offering(&numbers, 4);
    level.walkers.push(Vector::new(20.0, 64.0));
    level.ground.push((36..40, 64..100, Earth));
    level.hatch = Some(Vector::new(30.0, 80.0));
    level.catapult = Some((200, 72));
    let mut sim = start(&level);
    let (x, y) = (160, 180);
    let [light, heavy] = [CrateKind::Light, CrateKind::Heavy];
    let actions = [
        assign(0, Skill::Dig),
        assign(1, Skill::Bridge),
        assign(2, Skill::Block),
        assign(3, Skill::Swim),
        assign(3, Skill::SoftLanding),
        assign(4, Skill::Tunnel),
        Action::Spawn,
        Action::Pour { x: 100, y },
        Action::Carve {
            x,
            y: 60,
            radius: 4,
        },
        Action::Fire,
        Action::Crate {
            kind: light,
            x: 40,
            y,
        },
    ];
    run(&mut sim, 1);
    let before = sim.supply().clone();
    assert_eq!(refused(&mut sim, &actions), []);
    for (item, number) in &numbers {
        assert_eq!(before.offer(*item), Offer::Left(*number));
        assert_eq!(
            sim.supply().offer(*item),
            Offer::Left(number - 1),
            "{item:?}"
        );
    }
    // Both kinds of crates come from one number.
    act(
        &mut sim,
        Action::Crate {
            kind: heavy,
            x: 60,
            y,
        },
    );
    assert_eq!(sim.supply().offer(Item::Crate), Offer::Left(16));
}

/// "Reset", in the simulation: using a level leaves its supply as it was. The game's own reset is
/// tested in `crates/game`.
#[test]
fn reset() {
    let level = trial_swim::level();
    let mut sim = Simulation::new(&level, 0, THREADS);
    act(&mut sim, Action::Spawn);
    run(&mut sim, 60);
    let skills = [Skill::Swim, Skill::Bridge, Skill::Block];
    for skill in skills {
        act(&mut sim, assign(0, skill));
    }
    assert_ne!(*sim.supply(), level.supply);
    let again = Simulation::new(&level, 0, THREADS);
    assert_eq!(*again.supply(), level.supply);
    for item in Item::ALL {
        let number = match item {
            Item::Skill(Skill::Swim) | Item::Spawn => Offer::Left(10),
            Item::Skill(Skill::Bridge) => Offer::Left(2),
            Item::Skill(Skill::Block) => Offer::Left(1),
            _ => Offer::Missing,
        };
        assert_eq!(again.supply().offer(item), number, "{item:?}");
    }
    let new = Simulation::new(&trial_swim::level(), 0, THREADS);
    assert_eq!(again.hash(), new.hash());
}

/// What is left is part of the state: two sessions that differ in nothing else have other hashes.
#[test]
fn state_hash_holds_what_is_left() {
    let hash = |number| start(&offering(&[(Item::Spawn, number)], 1)).hash();
    assert_ne!(hash(1), hash(2));
    let mut level = offering(&[], 1);
    let nothing = start(&level).hash();
    level.supply = Supply::unlimited();
    assert_ne!(start(&level).hash(), nothing);
}

/// "Refused".
#[test]
fn refused_action_uses_nothing_up() {
    let mut sim = start(&offering(&[(Item::Skill(Skill::Swim), 3)], 1));
    act(&mut sim, assign(0, Skill::Swim));
    let left = |sim: &Simulation| sim.supply().offer(Item::Skill(Skill::Swim));
    assert_eq!(left(&sim), Offer::Left(2));
    let again = refused(&mut sim, &[assign(0, Skill::Swim), assign(9, Skill::Swim)]);
    let reasons = [(0, Refusal::NotPossible), (1, Refusal::NoSuchWalker)];
    assert_eq!(again, reasons);
    assert_eq!(left(&sim), Offer::Left(2));
}

/// "Two orders for the last one": both arrive in one tick, as after a pause.
#[test]
fn two_orders_for_the_last_one() {
    let mut sim = start(&offering(&[(Item::Skill(Skill::Block), 1)], 2));
    run(&mut sim, 1);
    let orders = [assign(1, Skill::Block), assign(0, Skill::Block)];
    assert_eq!(refused(&mut sim, &orders), [(1, Refusal::UsedUp)]);
    assert_eq!(walker(&sim, 1).state, State::Block);
    assert_eq!(walker(&sim, 0).state, State::Walk);
    let left = sim.supply().offer(Item::Skill(Skill::Block));
    assert_eq!(left, Offer::Left(0));
}

/// "End a block at 0". It is not returned either.
#[test]
fn end_a_block_at_zero() {
    let mut sim = start(&offering(&[(Item::Skill(Skill::Block), 1)], 1));
    run(&mut sim, 1);
    act(&mut sim, assign(0, Skill::Block));
    act(&mut sim, Action::Release { walker: 0 });
    assert_eq!(walker(&sim, 0).state, State::Walk);
    let left = sim.supply().offer(Item::Skill(Skill::Block));
    assert_eq!(left, Offer::Left(0));
    let again = refused(&mut sim, &[assign(0, Skill::Block)]);
    assert_eq!(again, [(0, Refusal::UsedUp)]);
}

/// "Supply of a level": a number, no limit and nothing at all, side by side.
#[test]
fn limits_of_each_kind_in_one_level() {
    let mut level = offering(&[(Item::Skill(Skill::Swim), 1)], 1);
    level.supply = level.supply.and_unlimited(&[Item::Pour]);
    let mut sim = start(&level);
    let (x, y) = (128, 180);
    act(&mut sim, assign(0, Skill::Swim));
    act(&mut sim, Action::Pour { x, y });
    let offers = [Item::Skill(Skill::Swim), Item::Pour, Item::Fire].map(|i| sim.supply().offer(i));
    assert_eq!(offers, [Offer::Left(0), Offer::Unlimited, Offer::Missing]);
}

#[test]
#[should_panic(expected = "1 to 99")]
fn number_above_the_highest() {
    Supply::only(&[(Item::Spawn, 100)]);
}

#[test]
#[should_panic(expected = "1 to 99")]
fn number_zero() {
    Supply::only(&[(Item::Spawn, 0)]);
}

/// "No shot left" of `launch-mechanics`: before the one shot walkers stay, after it nobody does.
#[test]
fn no_shot_left() {
    let hinge = (260, 72);
    let end = hinge.0 as f32 - crate::catapult::ARM_LENGTH;
    let on_arm = |sim: &Simulation| {
        let mut feet = sim.walkers().iter().map(|w| w.feet);
        feet.any(|feet| feet.x > end && feet.x < hinge.0 as f32 && feet.y > 70.0)
    };
    let mut level = flat(1024, 512, 64);
    level.ground.push((0..end as usize, 64..74, Earth));
    level.ground.push((0..10, 74..120, Rock));
    level.ground.push((1014..1024, 64..120, Rock));
    level.catapult = Some(hinge);
    level.hatch = Some(Vector::new(120.0, 80.0));
    level.supply = Supply::only(&[(Item::Fire, 1), (Item::Spawn, 7)]);
    let mut sim = start(&level);
    for _ in 0..2 {
        act(&mut sim, Action::Spawn);
        run(&mut sim, 20);
    }
    run(&mut sim, 900);
    let feet = sim.walkers()[0].feet;
    assert!(on_arm(&sim), "nobody stays before the shot: {feet}");
    assert!(sim.is_kept(&sim.walkers()[0]));
    act(&mut sim, Action::Fire);
    // The others arrive when the arm is wound again.
    run(&mut sim, 600);
    let mut seen = [false; 7];
    for _ in 0..5 {
        act(&mut sim, Action::Spawn);
        run(&mut sim, 20);
    }
    let mut last = 0;
    for tick in 0..1500 {
        run(&mut sim, 1);
        for walker in sim.walkers().iter().filter(|w| w.id >= 2) {
            let feet = walker.feet;
            let inside = feet.x > end + 4.0 && feet.x < end + 21.0 && feet.y == 74.0;
            if inside {
                seen[walker.id as usize] = true;
                last = tick;
                assert!(!sim.is_kept(walker));
            }
        }
    }
    assert_eq!(seen[2..], [true; 5], "not all came onto the arm");
    assert!(last < 900, "somebody is still there after {last} ticks");
    assert!(!on_arm(&sim), "somebody stands on the arm");
    let refused = refused(&mut sim, &[Action::Fire]);
    assert_eq!(refused, [(0, Refusal::UsedUp)]);
}
