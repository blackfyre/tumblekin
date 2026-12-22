//! Turns the length of displayed frames into a number of fixed ticks.

use crate::simulation::TICKS_PER_SECOND;

/// Most ticks that one displayed frame may run. Time beyond that is dropped, so the simulation
/// runs slower than real time. Ticks are never skipped and never change their length.
const MAX_TICKS: u32 = 3;

#[derive(Default)]
pub struct Pacer {
    /// Time that has passed but is not simulated yet, in ticks.
    owed: f64,
}

impl Pacer {
    /// The number of ticks to run for a frame that took this long. The caller measures the time.
    pub fn ticks(&mut self, frame_seconds: f64) -> u32 {
        self.owed += frame_seconds * f64::from(TICKS_PER_SECOND);
        let due = self.owed.floor();
        self.owed -= due;
        (due as u32).min(MAX_TICKS)
    }
}
