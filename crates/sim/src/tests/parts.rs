//! The parts of a tick, which measuring programs time.

use super::*;
use crate::reference;
use crate::simulation::Part;

/// Naming the parts changes nothing, and every tick has the same ones.
#[test]
fn parts_do_not_change_a_tick() {
    let mut plain = Simulation::new(&reference::level(), 0, THREADS);
    let mut watched = Simulation::new(&reference::level(), 0, THREADS);
    for tick in 0..60 {
        let actions = reference::actions(tick);
        let mut parts = vec![];
        let reports = (
            plain.step(&actions),
            watched.step_in_parts(&actions, |part| parts.push(part)),
        );
        assert_eq!(reports.0, reports.1);
        assert_eq!(plain.hash(), watched.hash(), "tick {tick}");
        let count = |part| parts.iter().filter(|p| **p == part).count();
        let counts = [Part::Liquid, Part::Bodies, Part::Walkers, Part::Rest].map(count);
        assert_eq!(counts, [9, 8, 1, 2]);
        assert_eq!(parts.last(), Some(&Part::Walkers));
    }
}
