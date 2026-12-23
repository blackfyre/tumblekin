//! Turns notes into samples: frequency modulation with two oscillators, simple
//! waves and noise, as synthesisers and sound chips of the 1980s made them.

use serde::Deserialize;
use std::f64::consts::TAU;

/// Samples for each second.
pub const RATE: usize = 48_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Wave {
    /// One sine that bends the phase of another.
    Fm,
    Triangle,
    /// High for a `width` of each period and low for the rest.
    Pulse,
    /// Random steps. The pitch of the note says how many there are in a second.
    Noise,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    pub name: String,
    pub wave: Wave,
    pub level: f64,
    /// From -1, left, to 1, right. Effects have one channel and ignore it.
    #[serde(default)]
    pub pan: f64,
    /// Seconds to full strength.
    pub attack: f64,
    /// Seconds in which the way from full strength to `sustain` shrinks to 37%.
    pub decay: f64,
    /// Strength that a held note settles at.
    pub sustain: f64,
    /// Seconds from the end of the note to silence.
    pub release: f64,
    /// Share of its written length that a note is held.
    #[serde(default = "one")]
    pub gate: f64,
    /// `fm`: periods of the second oscillator in one of the first.
    #[serde(default = "one")]
    pub ratio: f64,
    /// `fm`: how far the second oscillator bends the first, in radians.
    #[serde(default)]
    pub index: f64,
    /// `fm`: seconds in which `index` shrinks to 37%. It stays when this is 0.
    #[serde(default)]
    pub index_decay: f64,
    /// `pulse`: share of a period that is high.
    #[serde(default = "half")]
    pub width: f64,
    /// Semitones that the pitch moves while the note is held.
    #[serde(default)]
    pub slide: f64,
    /// Semitones to each side of the pitch, five times a second.
    #[serde(default)]
    pub vibrato: f64,
    /// Share that goes into the echo.
    #[serde(default)]
    pub echo: f64,
}

fn one() -> f64 {
    1.0
}

fn half() -> f64 {
    0.5
}

/// Vibrato: periods in a second, and seconds until it has its full depth.
const VIBRATO_RATE: f64 = 5.0;
const VIBRATO_DELAY: f64 = 0.5;

/// One note, in seconds.
#[derive(Debug, Clone, Copy)]
pub struct Note {
    pub start: f64,
    pub length: f64,
    /// Periods in a second.
    pub pitch: f64,
    pub strength: f64,
}

impl Instrument {
    fn held(&self, note: &Note) -> f64 {
        note.length * self.gate
    }

    /// Seconds from the start of a note until it is silent.
    pub fn life(&self, note: &Note) -> f64 {
        self.held(note) + self.release
    }

    fn strength(&self, t: f64, held: f64) -> f64 {
        let at = |t: f64| {
            if t < self.attack {
                t / self.attack
            } else if self.decay > 0.0 {
                let left = (-(t - self.attack) / self.decay).exp();
                self.sustain + (1.0 - self.sustain) * left
            } else {
                self.sustain
            }
        };
        if t < held {
            at(t)
        } else if t < held + self.release {
            at(held) * (1.0 - (t - held) / self.release).powi(2)
        } else {
            0.0
        }
    }

    /// The samples of one note, before level and side.
    pub fn play(&self, note: &Note) -> Vec<f64> {
        let held = self.held(note);
        let count = (self.life(note) * RATE as f64).ceil() as usize;
        let mut phase = 0.0;
        let mut noise = Noise::new();
        (0..count)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                let bend = self.slide * (t / held).min(1.0)
                    + self.vibrato * (t / VIBRATO_DELAY).min(1.0) * (TAU * VIBRATO_RATE * t).sin();
                let step = note.pitch * (bend / 12.0).exp2() / RATE as f64;
                let value = self.wave(phase, step, t, &mut noise);
                phase += step;
                value * self.strength(t, held) * note.strength
            })
            .collect()
    }

    /// `phase` counts periods since the start, and `step` those of one sample.
    fn wave(&self, phase: f64, step: f64, t: f64, noise: &mut Noise) -> f64 {
        let part = phase.fract();
        match self.wave {
            Wave::Fm => {
                let index = if self.index_decay > 0.0 {
                    self.index * (-t / self.index_decay).exp()
                } else {
                    self.index
                };
                (TAU * phase + index * (TAU * self.ratio * phase).sin()).sin()
            }
            // Starts at 0 and rises.
            Wave::Triangle => 1.0 - 4.0 * ((phase + 0.25).fract() - 0.5).abs(),
            Wave::Pulse => {
                let high = if part < self.width { 1.0 } else { -1.0 };
                let fall = (phase + 1.0 - self.width).fract();
                // Without the share of the constant part, which nobody hears.
                high + corner(part, step) - corner(fall, step) - (2.0 * self.width - 1.0)
            }
            Wave::Noise => noise.at(phase),
        }
    }
}

/// Rounds a jump at the start of a period, so that a pulse has no false tones.
fn corner(part: f64, step: f64) -> f64 {
    if part < step {
        let t = part / step;
        2.0 * t - t * t - 1.0
    } else if part > 1.0 - step {
        let t = (part - 1.0) / step;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

/// The same random steps for every note.
struct Noise {
    state: u32,
    period: f64,
    value: f64,
}

impl Noise {
    fn new() -> Noise {
        let mut noise = Noise {
            state: 0x2545_f491,
            period: 0.0,
            value: 0.0,
        };
        noise.next();
        noise
    }

    fn next(&mut self) {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        self.value = f64::from(self.state) / f64::from(u32::MAX) * 2.0 - 1.0;
    }

    fn at(&mut self, phase: f64) -> f64 {
        while self.period < phase.floor() {
            self.period += 1.0;
            self.next();
        }
        self.value
    }
}

/// Repeats that come from the other side each time and get weaker.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Echo {
    pub beats: f64,
    /// Strength of each repeat against the one before.
    pub again: f64,
}

/// Left and right, or one channel.
pub struct Mix {
    channels: Vec<Vec<f64>>,
    /// What goes into the echo.
    sent: Vec<Vec<f64>>,
    /// The end runs on into the beginning.
    repeats: bool,
}

impl Mix {
    pub fn new(channels: usize, samples: usize, repeats: bool) -> Mix {
        Mix {
            channels: vec![vec![0.0; samples]; channels],
            sent: vec![vec![0.0; samples]; channels],
            repeats,
        }
    }

    pub fn add(&mut self, instrument: &Instrument, note: &Note) {
        let sides = if self.channels.len() == 2 {
            let angle = (instrument.pan + 1.0) * TAU / 8.0;
            vec![angle.cos(), angle.sin()]
        } else {
            vec![1.0]
        };
        let samples = instrument.play(note);
        let first = (note.start * RATE as f64).round() as usize;
        for (c, side) in sides.iter().enumerate() {
            let len = self.channels[c].len();
            for (i, value) in samples.iter().enumerate() {
                let at = first + i;
                if at >= len && !self.repeats {
                    break;
                }
                let value = value * side * instrument.level;
                self.channels[c][at % len] += value;
                self.sent[c][at % len] += value * instrument.echo;
            }
        }
    }

    /// The finished channels. `delay` is in samples.
    pub fn finish(mut self, echo: Option<(usize, f64)>, level: f64) -> Vec<Vec<f64>> {
        if let Some((delay, again)) = echo {
            let count = self.channels.len();
            let (mut strength, mut repeat) = (1.0, 1);
            while strength > 0.001 {
                for (c, channel) in self.channels.iter_mut().enumerate() {
                    let from = &self.sent[(c + repeat) % count];
                    let len = from.len();
                    for (i, value) in from.iter().enumerate() {
                        let at = i + repeat * delay;
                        if at < len || self.repeats {
                            channel[at % len] += value * strength;
                        }
                    }
                }
                strength *= again;
                repeat += 1;
            }
        }
        for value in self.channels.iter_mut().flatten() {
            *value *= level;
        }
        self.channels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instrument(wave: Wave) -> Instrument {
        Instrument {
            name: "test".into(),
            wave,
            level: 1.0,
            pan: 0.0,
            attack: 0.0,
            decay: 0.0,
            sustain: 1.0,
            release: 0.01,
            gate: 1.0,
            ratio: 1.0,
            index: 0.0,
            index_decay: 0.0,
            width: 0.25,
            slide: 0.0,
            vibrato: 0.0,
            echo: 1.0,
        }
    }

    const NOTE: Note = Note {
        start: 0.0,
        length: 1.0,
        pitch: 440.0,
        strength: 1.0,
    };

    #[test]
    fn waves_have_the_pitch_of_the_note() {
        for wave in [Wave::Fm, Wave::Triangle, Wave::Pulse] {
            let samples = instrument(wave).play(&NOTE);
            let rises = samples[..RATE]
                .windows(2)
                .filter(|w| w[0] <= 0.0 && w[1] > 0.0);
            let rises = rises.count();
            assert!((439..=441).contains(&rises), "{wave:?}: {rises}");
            assert!(samples.iter().all(|s| s.abs() < 1.6), "{wave:?}");
        }
    }

    #[test]
    fn a_slide_ends_at_its_pitch() {
        let mut i = instrument(Wave::Fm);
        i.slide = -12.0;
        let samples = i.play(&NOTE);
        // The last twentieth of a second is close to one octave below.
        let end = &samples[RATE - RATE / 20..RATE];
        let rises = end.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0);
        assert!((10..=12).contains(&rises.count()));
    }

    #[test]
    fn a_note_rises_settles_and_ends_in_silence() {
        let mut i = instrument(Wave::Fm);
        (i.attack, i.decay, i.sustain, i.release) = (0.1, 0.05, 0.5, 0.2);
        assert_eq!(i.strength(0.0, 1.0), 0.0);
        assert!((i.strength(0.1, 1.0) - 1.0).abs() < 1e-9);
        assert!((i.strength(0.99, 1.0) - 0.5).abs() < 1e-3);
        assert!((i.strength(1.1, 1.0) - 0.125).abs() < 1e-3);
        assert_eq!(i.strength(1.2, 1.0), 0.0);
        assert_eq!(i.life(&NOTE), 1.2);
    }

    #[test]
    fn an_echo_changes_sides_and_runs_over_the_end() {
        let mut mix = Mix::new(2, 100, true);
        mix.sent[0][60] = 1.0;
        let out = mix.finish(Some((30, 0.5)), 1.0);
        assert_eq!((out[1][90], out[0][90]), (1.0, 0.0));
        assert_eq!((out[0][20], out[1][20]), (0.5, 0.0));
        let mut mix = Mix::new(1, 100, false);
        mix.sent[0][60] = 1.0;
        let out = mix.finish(Some((30, 0.5)), 1.0);
        assert_eq!((out[0][90], out[0][20]), (1.0, 0.0));
    }
}
