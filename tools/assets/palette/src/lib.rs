//! Colour cycling, evaluated from the original palette.
//!
//! The rule is adapted from `crates/scene-core/src/palette.rs` of the
//! palette-wallpapers project (MIT, Copyright (c) 2026 Blackfyre, commit
//! 66e3a7a). `THIRD-PARTY.md` holds the licence. Added here: ranges that a value
//! moves instead of time.
//!
//! At step `k`, entry `i` of a forward range shows the original colour that lies
//! `k` places before it, counted round the range. No earlier result is ever
//! rotated again, so long sessions cannot drift.

pub type Colour = [u8; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    Step,
    Smooth,
}

/// What moves a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clock {
    /// Display time. The simulation never reads it.
    Display,
    /// A value from 0 to 1 that the caller supplies. At 1 the range has moved by `steps`.
    Value { name: String, steps: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cycle {
    pub first: u8,
    pub last: u8,
    pub step_ms: u32,
    pub direction: Direction,
    pub interpolation: Interpolation,
    pub clock: Clock,
}

impl Cycle {
    pub fn len(&self) -> u32 {
        u32::from(self.last) + 1 - u32::from(self.first)
    }

    pub fn is_empty(&self) -> bool {
        self.last < self.first
    }

    /// The original entry that entry `i` shows after `k` steps. `i` lies in the range.
    pub fn source(&self, i: u8, k: u64) -> u8 {
        let n = self.len();
        // k mod n is below n, which is at most 256.
        let k = (k % u64::from(n)) as u32;
        let offset = u32::from(i - self.first);
        let moved = match self.direction {
            Direction::Forward => (offset + n - k) % n,
            Direction::Reverse => (offset + k) % n,
        };
        // moved is below n, so the sum is at most `last`.
        self.first + moved as u8
    }

    /// Whole steps and the fraction of the next one.
    fn phase(&self, time_ns: u64, value: impl Fn(&str) -> f32) -> (u64, f32) {
        match &self.clock {
            Clock::Display => {
                let step = u64::from(self.step_ms.max(1)) * 1_000_000;
                let rest = time_ns % step;
                (time_ns / step, (rest as f64 / step as f64) as f32)
            }
            Clock::Value { name, steps } => {
                let moved = value(name).clamp(0.0, 1.0) * f32::from(*steps);
                (moved.floor() as u64, moved.fract())
            }
        }
    }
}

/// The palette at `time_ns` on the cycle clock. `value` supplies the values that
/// move driven ranges. Entries outside every range keep their colour.
pub fn evaluate(
    original: &[Colour],
    cycles: &[Cycle],
    time_ns: u64,
    value: impl Fn(&str) -> f32,
) -> Vec<Colour> {
    let mut out = original.to_vec();
    for cycle in cycles {
        if cycle.first >= cycle.last || usize::from(cycle.last) >= original.len() {
            continue;
        }
        let (k, fraction) = cycle.phase(time_ns, &value);
        for i in cycle.first..=cycle.last {
            let from = original[usize::from(cycle.source(i, k))];
            out[usize::from(i)] = match cycle.interpolation {
                Interpolation::Step => from,
                Interpolation::Smooth => {
                    let to = original[usize::from(cycle.source(i, k + 1))];
                    [0, 1, 2].map(|c| {
                        let (a, b) = (to_linear(from[c]), to_linear(to[c]));
                        from_linear(a + (b - a) * fraction)
                    })
                }
            };
        }
    }
    out
}

/// sRGB code to linear light.
pub fn to_linear(code: u8) -> f32 {
    let v = f32::from(code) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

/// WCAG relative luminance.
pub fn luminance(c: Colour) -> f32 {
    0.2126 * to_linear(c[0]) + 0.7152 * to_linear(c[1]) + 0.0722 * to_linear(c[2])
}

/// WCAG contrast ratio.
pub fn contrast(a: Colour, b: Colour) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1_000_000;

    fn grey(n: u8) -> Vec<Colour> {
        (0..n).map(|v| [v * 20, v * 20, v * 20]).collect()
    }

    fn range(direction: Direction, interpolation: Interpolation, clock: Clock) -> Cycle {
        Cycle {
            first: 1,
            last: 8,
            step_ms: 250,
            direction,
            interpolation,
            clock,
        }
    }

    fn none(_: &str) -> f32 {
        0.0
    }

    #[test]
    fn forward_shows_the_colour_before() {
        let c = [range(
            Direction::Forward,
            Interpolation::Step,
            Clock::Display,
        )];
        let p = grey(10);
        let now = evaluate(&p, &c, 260 * MS, none);
        assert_eq!(now[2], p[1]);
        assert_eq!(now[1], p[8], "the first entry wraps to the last");
        assert_eq!((now[0], now[9]), (p[0], p[9]), "outside the range");
    }

    #[test]
    fn reverse_shows_the_colour_after() {
        let c = [range(
            Direction::Reverse,
            Interpolation::Step,
            Clock::Display,
        )];
        let p = grey(10);
        let now = evaluate(&p, &c, 250 * MS, none);
        assert_eq!((now[1], now[8]), (p[2], p[1]));
    }

    #[test]
    fn one_full_turn_restores_the_original() {
        let c = [range(
            Direction::Forward,
            Interpolation::Step,
            Clock::Display,
        )];
        let p = grey(10);
        assert_ne!(evaluate(&p, &c, 1_999 * MS, none), p);
        assert_eq!(evaluate(&p, &c, 2_000 * MS, none), p);
    }

    #[test]
    fn thirty_days_equal_the_same_time_without_whole_turns() {
        for interpolation in [Interpolation::Step, Interpolation::Smooth] {
            let c = [range(Direction::Forward, interpolation, Clock::Display)];
            let p = grey(10);
            let late = 30 * 24 * 3_600 * 1_000 * MS + 777 * MS;
            let turn = 2_000 * MS;
            assert_eq!(
                evaluate(&p, &c, late, none),
                evaluate(&p, &c, late % turn, none)
            );
        }
    }

    #[test]
    fn smooth_lies_between_two_colours() {
        let c = [range(
            Direction::Forward,
            Interpolation::Smooth,
            Clock::Display,
        )];
        let p = grey(10);
        let now = evaluate(&p, &c, 125 * MS, none);
        assert!(now[4][0] < p[4][0] && now[4][0] > p[3][0]);
    }

    #[test]
    fn a_driven_range_ignores_time() {
        let clock = Clock::Value {
            name: "tension".into(),
            steps: 4,
        };
        let c = [range(Direction::Forward, Interpolation::Step, clock)];
        let p = grey(10);
        let half = |_: &str| 0.5;
        assert_eq!(
            evaluate(&p, &c, 0, half),
            evaluate(&p, &c, 9_999 * MS, half)
        );
        assert_eq!(evaluate(&p, &c, 0, half)[3], p[1], "half of 4 steps is 2");
    }

    #[test]
    fn contrast_matches_wcag() {
        assert!((contrast([0; 3], [255; 3]) - 21.0).abs() < 0.01);
    }
}
