//! Whether play keeps up with the clock.
//!
//! The pacer drops the time that a slow computer cannot simulate, so a level runs slower there.
//! The numbers are those of "Slow play is shown" in the specification `game-status`.

/// Fewer ticks than this in a second of play are too few. Full speed is 60.
const SLOW: f64 = 54.0;
/// Seconds in a row with too few ticks before the player is told.
const SLOW_SECONDS: u32 = 2;
/// At least this many ticks in a second of play are enough.
const FINE: f64 = 57.0;
/// Seconds in a row with enough ticks before the words go.
const FINE_SECONDS: u32 = 3;
/// The most that a single picture counts, in seconds.
const LONGEST: f64 = 1.0;

#[derive(Default)]
pub(super) struct Pace {
    /// The second of play that is being counted.
    seconds: f64,
    ticks: u32,
    slow: u32,
    fine: u32,
    shown: bool,
}

impl Pace {
    /// A picture of running play lasted this long, and this many ticks were simulated for it.
    pub fn count(&mut self, seconds: f64, ticks: u32) {
        self.seconds += seconds.min(LONGEST);
        self.ticks += ticks;
        // Pictures do not end with a second, so the speed over a little more than one counts. The
        // small part keeps 60 pictures of 1/60 s together.
        if self.seconds + 1e-6 < 1.0 {
            return;
        }
        let speed = f64::from(self.ticks) / self.seconds;
        (self.seconds, self.ticks) = (0.0, 0);
        self.slow = if speed < SLOW { self.slow + 1 } else { 0 };
        self.fine = if speed >= FINE { self.fine + 1 } else { 0 };
        if self.slow >= SLOW_SECONDS {
            self.shown = true;
        } else if self.fine >= FINE_SECONDS {
            self.shown = false;
        }
    }

    /// Whether the strip says that play runs slow.
    pub fn is_slow(&self) -> bool {
        self.shown
    }
}
