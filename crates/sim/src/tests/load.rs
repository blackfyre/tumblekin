//! The reference scene has to load the simulation up to its end, or its limits prove nothing.

use crate::{Simulation, State, reference};

/// Bodies, and those of them afloat, in an average tick of the last 900. That is what the scene
/// had before walkers tired.
const BODIES: f32 = 33.4;
const AFLOAT: f32 = 14.3;

#[test]
fn reference_scene_is_loaded_to_the_end() {
    let mut sim = Simulation::new(&reference::level(), 0, 4);
    let last = reference::TICKS - 900;
    let (mut bodies, mut afloat) = (0, 0);
    for tick in 0..reference::TICKS {
        sim.step(&reference::actions(tick));
        if tick < last {
            continue;
        }
        for walker in sim.walkers() {
            if let State::Body { afloat: floats, .. } = walker.state {
                bodies += 1;
                afloat += u32::from(floats);
            }
        }
        // Only some ticks have fewer: a lost walker is replaced at the next free hatch.
        assert!(sim.walkers().len() >= 95, "tick {tick}");
    }
    let [bodies, afloat] = [bodies, afloat].map(|sum| sum as f32 / 900.0);
    assert!(bodies >= BODIES, "{bodies} bodies");
    assert!(afloat >= AFLOAT, "{afloat} afloat");
    assert_eq!(sim.liquid().positions().len(), 5000);
    assert_eq!(sim.crates().len(), 30);
}
