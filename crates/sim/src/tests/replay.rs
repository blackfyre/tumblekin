//! `input-replay`: what a file may hold. Saving is tested in `crates/game`, exact playback in
//! `tests/repeatability.rs`.

use super::*;
use crate::reference;
use crate::replay::{MAX_BYTES, Recording, Unsuitable};
use crate::simulation::CrateKind;
use crate::walker::Skill;

fn sample() -> Recording {
    let mut recording = Recording::new(&reference::level(), 7);
    recording.note(&[Action::Spawn, Action::Pour { x: -3, y: 9 }]);
    recording.note(&[]);
    recording.note(&[
        Action::Crate {
            kind: CrateKind::Heavy,
            x: 1,
            y: 2,
        },
        Action::Carve {
            x: 3,
            y: 4,
            radius: 5,
        },
        Action::Fire,
        Action::Assign {
            walker: 6,
            skill: Skill::Bridge,
        },
        Action::Assign {
            walker: 6,
            skill: Skill::Swim,
        },
        Action::Assign {
            walker: 6,
            skill: Skill::SoftLanding,
        },
        Action::Assign {
            walker: 6,
            skill: Skill::Tunnel,
        },
        Action::Release { walker: 7 },
        Action::Bucket,
        Action::Clear,
    ]);
    recording.note(&[]);
    recording
}

#[test]
fn text_and_back() {
    let recording = sample();
    let text = recording.to_text().unwrap();
    let read = Recording::parse(text.as_bytes()).unwrap();
    assert_eq!(read, recording);
    let lengths: Vec<usize> = read.play().map(|actions| actions.len()).collect();
    assert_eq!(lengths, [2, 0, 10, 0]);
    assert_eq!(read.suitable_level().unwrap().name, "reference");
}

/// "Damaged file": shortened and altered in every place.
#[test]
fn damaged_file() {
    let text = sample().to_text().unwrap().into_bytes();
    for length in 0..text.len() {
        assert!(
            Recording::parse(&text[..length]).is_err(),
            "cut at {length}"
        );
    }
    for place in 0..text.len() {
        for bit in 0..8 {
            let mut altered = text.clone();
            altered[place] ^= 1 << bit;
            assert!(Recording::parse(&altered).is_err(), "bit {bit} of {place}");
        }
    }
    let large = vec![b' '; MAX_BYTES + 1];
    assert_eq!(Recording::parse(&large), Err(Unsuitable::TooLarge));
    assert_eq!(Recording::parse(b""), Err(Unsuitable::UnknownFormat));
}

/// A file with a correct checksum can still hold nonsense.
#[test]
fn nonsense_with_a_correct_checksum() {
    let read = |body: &str| {
        let mut hasher = crate::hash::Hasher::new();
        hasher.bytes(body.as_bytes());
        Recording::parse(format!("{body}end {:016x}\n", hasher.finish()).as_bytes())
    };
    let head = "tumblekin-replay 1\nbuild b\nlevel l\nseed 0\n";
    assert!(read(&format!("{head}ticks 9\nactions 1\n3 spawn\n")).is_ok());
    for rest in [
        "ticks 9\nactions 2\n3 spawn\n", // the wrong number of actions
        "ticks 9\nactions 2\n3 spawn\n2 spawn\n", // not in order
        "ticks 3\nactions 1\n3 spawn\n", // after the end
        "ticks 4294967295\nactions 0\n", // longer than a day
        "ticks 9\nactions 99999999999999999999\n",
        "ticks 9\nactions 1\n3 jump\n",
        "ticks 9\nactions 1\n3 carve 1 2\n",
        "ticks 9\nactions 1\n3 carve 1 2 3 4\n",
        "ticks 9\nactions 1\n\n",
        "ticks 9\n",
    ] {
        let result = read(&format!("{head}{rest}"));
        assert_eq!(result, Err(Unsuitable::Damaged), "{rest}");
    }
}

/// "Replay of a trial level", and a name that no level has.
#[test]
fn levels_are_found_by_name() {
    for name in [
        "sandbox",
        "trial-swim",
        "trial-soft-landing",
        "trial-tunnel",
        "reference",
    ] {
        let mut recording = sample();
        recording.level = name.into();
        assert_eq!(recording.suitable_level().unwrap().name, name);
    }
    for name in ["", "swim", "Trial-Swim", "trial-swim "] {
        assert!(Level::find(name).is_none(), "{name:?}");
    }
}

#[test]
fn different_build_or_level() {
    let mut recording = sample();
    recording.level = "elsewhere".into();
    let error = recording.suitable_level().unwrap_err();
    assert_eq!(error, Unsuitable::UnknownLevel);
    recording.build = "another".into();
    let error = recording.suitable_level().unwrap_err();
    assert_eq!(error, Unsuitable::OtherBuild);
    assert!(error.to_string().contains("another build"));
}

/// Any action that a file can hold must be safe to play.
#[test]
fn extreme_actions_do_no_harm() {
    let mut level = flat(256, 256, 64);
    level.hatch = Some(Vector::new(60.0, 80.0));
    level.catapult = Some((200, 72));
    let mut sim = start(&level);
    let extremes = [i32::MIN, -1, 0, 1, 255, 256, i32::MAX];
    for x in extremes {
        for y in extremes {
            let kind = CrateKind::Light;
            let actions = extremes.map(|radius| Action::Carve { x, y, radius });
            sim.step(&actions);
            sim.step(&[Action::Crate { kind, x, y }, Action::Pour { x, y }]);
        }
    }
    let walker = u32::MAX;
    sim.step(&[Action::Release { walker }]);
    let positions = sim.liquid().positions();
    assert!(positions.iter().all(|p| p.is_finite()));
}
