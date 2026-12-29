//! The quickest check that the trial still works. The measurements are in `README.md`.

use sim::save::File;
use sim::{Action, Level, Simulation, Skill};

/// A digging walker, falling ones and moving water, with an action that waits.
#[test]
fn a_saved_game_goes_on_exactly() {
    let actions = |tick: u32| match tick {
        115 => vec![Action::Assign {
            walker: 0,
            skill: Skill::Dig,
        }],
        _ if tick.is_multiple_of(30) => vec![Action::Spawn],
        _ => vec![],
    };
    let mut sim = Simulation::new(&Level::sandbox(), 0, 4);
    (0..150).for_each(|tick| drop(sim.step(&actions(tick))));
    let waiting = actions(150);
    let file = File::save(&sim, "sandbox", String::new(), &waiting).unwrap();
    let bytes = file.to_bytes();

    let (mut loaded, first) = File::parse(&bytes).unwrap().load(1).unwrap();
    assert_eq!(first, waiting);
    for tick in 150..300 {
        sim.step(&actions(tick));
        loaded.step(&actions(tick));
        assert_eq!(sim.hash(), loaded.hash(), "tick {tick}");
    }
    assert!(File::parse(&bytes[..bytes.len() / 2]).is_err());
}
