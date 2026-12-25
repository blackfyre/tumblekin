//! Scenes of different load, and the numbers that describe a list of times.

use sim::{Action, Level, MAX_CRATES, MAX_PARTICLES, MAX_WALKERS, Simulation, reference};

/// How much the reference scene contains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Load {
    pub walkers: usize,
    pub particles: usize,
}

impl Load {
    pub const FULL: Self = Self::new(MAX_WALKERS, MAX_PARTICLES);

    pub const fn new(walkers: usize, particles: usize) -> Self {
        Self { walkers, particles }
    }

    /// In proportion to the walkers.
    pub fn crates(self) -> usize {
        (self.walkers * MAX_CRATES).div_ceil(MAX_WALKERS)
    }

    /// Whether the walker that has this number in the reference scene is in this load too. Those
    /// that are lie spread over all places where the scene has walkers.
    fn has(self, walker: usize) -> bool {
        let share = |i: usize| i * self.walkers / MAX_WALKERS;
        share(walker + 1) > share(walker)
    }

    /// The number here of a walker of the reference scene.
    fn number(self, walker: u32) -> Option<u32> {
        let walker = walker as usize;
        let before = (0..walker).filter(|i| self.has(*i)).count();
        self.has(walker).then_some(before as u32)
    }

    /// The reference scene with less in it. Full load is the scene itself.
    pub fn level(self) -> Level {
        let mut level = reference::level();
        let mut numbers = 0..;
        level
            .walkers
            .retain(|_| numbers.next().is_some_and(|i| self.has(i)));
        // Rows from the bottom of the pool, so a smaller load is a shallower pool.
        level.liquid.truncate(self.particles);
        level.crates.truncate(self.crates());
        level
    }

    /// The scene's actions. New walkers come only up to this load, and replace those that tire or
    /// are lost in another way. The scene gives skills to walkers of its start, by their numbers.
    pub fn actions(self, sim: &Simulation) -> Vec<Action> {
        let full = sim.walkers().len() >= self.walkers;
        let actions = reference::actions(sim.tick()).into_iter();
        let here = |action| match action {
            Action::Spawn if full => None,
            Action::Assign { walker, skill } => {
                let walker = self.number(walker)?;
                Some(Action::Assign { walker, skill })
            }
            other => Some(other),
        };
        actions.filter_map(here).collect()
    }
}

/// Times in milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Summary {
    pub median: f64,
    /// 99th percentile.
    pub high: f64,
    pub most: f64,
    /// The slowest three in a row, together.
    pub three: f64,
}

impl Summary {
    pub fn of(times: &[f64]) -> Self {
        let mut sorted = times.to_vec();
        sorted.sort_by(f64::total_cmp);
        let Some(last) = sorted.len().checked_sub(1) else {
            return Self::default();
        };
        let at = |share: f64| sorted[(last as f64 * share) as usize];
        let sums = times.windows(3).map(|three| three.iter().sum());
        Self {
            median: at(0.5),
            high: at(0.99),
            most: sorted[last],
            three: sums.fold(0.0, f64::max),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_have_the_stated_size() {
        for (walkers, crates) in [(100, 30), (50, 15), (25, 8), (10, 3)] {
            for particles in [5000, 2500, 1000, 0] {
                let load = Load::new(walkers, particles);
                let mut sim = Simulation::new(&load.level(), 0, 2);
                let size = |sim: &Simulation| {
                    let liquid = sim.liquid().positions().len();
                    (sim.walkers().len(), liquid, sim.crates().len())
                };
                assert_eq!(size(&sim), (walkers, particles, crates));
                for _ in 0..10 {
                    let actions = load.actions(&sim);
                    sim.step(&actions);
                    // The same share of them swims as in the scene.
                    let swimmers = sim.walkers().iter().filter(|w| w.can_swim());
                    assert_eq!(swimmers.count(), walkers * 40 / 100);
                }
            }
        }
    }

    /// Full load is the reference scene, tick by tick.
    #[test]
    fn full_load_is_the_reference_scene() {
        let mut scene = Simulation::new(&reference::level(), 0, 2);
        let mut full = Simulation::new(&Load::FULL.level(), 0, 2);
        for tick in 0..60 {
            scene.step(&reference::actions(tick));
            let actions = Load::FULL.actions(&full);
            full.step(&actions);
            assert_eq!(scene.hash(), full.hash(), "tick {tick}");
        }
    }

    /// Walkers tire and are lost, but the load stays up to the last tick that is measured, and
    /// longer than a walker can float.
    #[test]
    fn load_stays() {
        for load in [Load::FULL, Load::new(50, 2500), Load::new(25, 1000)] {
            let mut sim = Simulation::new(&load.level(), 0, 4);
            for tick in 0..900 {
                let actions = load.actions(&sim);
                sim.step(&actions);
                let walkers = sim.walkers().len();
                assert!(walkers <= load.walkers);
                assert!(
                    walkers * 100 >= load.walkers * 95,
                    "{load:?}: {walkers} in tick {tick}"
                );
                assert_eq!(sim.liquid().positions().len(), load.particles);
                assert_eq!(sim.crates().len(), load.crates());
            }
        }
    }

    #[test]
    fn summary() {
        assert_eq!(Summary::of(&[]), Summary::default());
        let times = [1.0, 9.0, 2.0, 3.0, 8.0, 7.0, 1.0];
        let summary = Summary::of(&times);
        assert_eq!((summary.median, summary.most), (3.0, 9.0));
        assert_eq!((summary.high, summary.three), (8.0, 18.0));
    }
}
