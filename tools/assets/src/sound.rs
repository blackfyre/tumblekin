//! Music and effects: the text files with their notes, the files that the game
//! plays, and the checks for form and clean sound.

use crate::{
    check::{self, Report},
    model::{Library, read_toml},
    synth::{Echo, Instrument, Mix, Note, RATE},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// Folder of the effects inside the shared assets and inside the output.
pub const FOLDER: &str = "sound";
/// Name of a theme's music, as source and in the output.
const MUSIC: &str = "music";
/// The list of the sounds in the output.
const LIST: &str = "shared/sounds.json";
/// Version of that list. The atlases have their own.
const VERSION: u32 = 1;

// Limits of the specification.
const MUSIC_SECONDS: [f64; 2] = [60.0, 90.0];
const EFFECT_SECONDS: f64 = 1.5;
const ALL_BYTES: usize = 20_000_000;
/// 1% of full scale.
const EFFECT_EDGE: i32 = 327;

// Limits of the design, for music.
const NOTES_AT_ONCE: usize = 9;
const INSTRUMENTS: usize = 6;

/// Nothing longer is computed, whatever a file says.
const LONGEST: f64 = 180.0;
/// Every record states this sentence.
const ORIGINAL: &str = "No melody was taken from another work";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Stereo, and repeats.
    Music,
    /// One channel, played once.
    Effect,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub method: String,
    #[serde(default)]
    pub licence: String,
    #[serde(default)]
    pub originality: String,
    #[serde(default)]
    pub originality_reviewed: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub instrument: String,
    /// See `tools/assets/README.md`.
    pub notes: String,
}

/// What a person writes.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Score {
    pub title: String,
    /// Music that may be shorter than the limit, because it is still a sketch.
    #[serde(default)]
    pub sketch: bool,
    /// Beats in a minute.
    pub tempo: f64,
    /// Beats in a bar. Without it the notes have no bar lines.
    pub bar: Option<u32>,
    /// Length of the whole sound.
    pub beats: f64,
    pub level: f64,
    pub echo: Option<Echo>,
    pub record: Record,
    #[serde(rename = "instrument")]
    pub instruments: Vec<Instrument>,
    #[serde(rename = "track")]
    pub tracks: Vec<Track>,
}

pub struct Sound {
    pub id: String,
    pub kind: Kind,
    pub path: PathBuf,
    /// Place in the output.
    pub file: PathBuf,
    pub score: Score,
}

/// Reads the music of each theme and the shared effects.
pub fn load(root: &Path, problems: &mut Vec<String>) -> Result<Vec<Sound>, String> {
    let list = |dir: PathBuf| -> Result<Vec<PathBuf>, String> {
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let fault = |e: std::io::Error| format!("{}: {e}", dir.display());
        let mut out = Vec::new();
        for entry in fs::read_dir(&dir).map_err(fault)? {
            out.push(entry.map_err(fault)?.path());
        }
        out.sort();
        Ok(out)
    };
    let name = |path: &Path| {
        let stem = path.file_stem().unwrap_or_default();
        stem.to_string_lossy().into_owned()
    };
    let mut out = Vec::new();
    for path in list(root.join("shared").join(FOLDER))? {
        let name = name(&path);
        if path.extension().is_none_or(|e| e != "toml") || !check::hyphenated(&name) {
            problems.push(format!("{}: is not a file of an effect", path.display()));
            continue;
        }
        out.push(Sound {
            id: format!("{FOLDER}.{name}"),
            kind: Kind::Effect,
            file: Path::new("shared").join(FOLDER).join(name + ".wav"),
            score: read_toml(&path)?,
            path,
        });
    }
    for dir in list(root.join("themes"))? {
        let path = dir.join(MUSIC).with_extension("toml");
        if path.exists() {
            let theme = name(&dir);
            out.push(Sound {
                id: format!("{MUSIC}.{theme}"),
                kind: Kind::Music,
                file: Path::new(&theme).join(MUSIC).with_extension("wav"),
                score: read_toml(&path)?,
                path,
            });
        }
    }
    Ok(out)
}

/// Periods in a second of a name such as `F#4`. `A4` has 440.
fn pitch(text: &str) -> Option<f64> {
    let mut letters = text.chars();
    let step = match letters.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = letters.as_str();
    let (shift, octave) = match rest.strip_prefix('#') {
        Some(octave) => (1, octave),
        None => match rest.strip_prefix('b') {
            Some(octave) => (-1, octave),
            None => (0, rest),
        },
    };
    let octave = match octave.as_bytes() {
        [n @ b'0'..=b'9'] => i32::from(n - b'0'),
        _ => return None,
    };
    let from_a4 = step + shift + 12 * (octave - 4) - 9;
    Some(440.0 * (f64::from(from_a4) / 12.0).exp2())
}

impl Score {
    fn beat(&self) -> f64 {
        60.0 / self.tempo
    }

    pub fn seconds(&self) -> f64 {
        self.beats * self.beat()
    }

    /// The notes of a track, which follow one another, and the beat after the last.
    fn read(&self, track: &Track) -> Result<(Vec<Note>, f64), String> {
        let (mut at, mut bars) = (0.0, 0);
        let mut out = Vec::new();
        for word in track.notes.split_whitespace() {
            if word == "|" {
                let bar = f64::from(self.bar.ok_or("has a bar line, but no `bar` is given")?);
                bars += 1;
                if f64::abs(at - bar * f64::from(bars)) > 1e-6 {
                    return Err(format!(
                        "bar {bars} ends after {at} beats, not after {}",
                        bar * f64::from(bars)
                    ));
                }
                continue;
            }
            let bad = || format!("`{word}` is not a note such as `F#4:1.5`");
            let (names, length) = word.split_once(':').ok_or_else(bad)?;
            let (length, strength) = length.split_once('*').unwrap_or((length, "1"));
            let number = |text: &str| text.parse::<f64>().ok().filter(|n| *n > 0.0 && *n < 1e4);
            let length = number(length).ok_or_else(bad)?;
            let strength = number(strength).filter(|n| *n <= 1.0).ok_or_else(bad)?;
            if names != "-" {
                for name in names.split('+') {
                    out.push(Note {
                        start: at * self.beat(),
                        length: length * self.beat(),
                        pitch: pitch(name).ok_or_else(bad)?,
                        strength,
                    });
                }
            }
            at += length;
        }
        Ok((out, at))
    }

    /// Each note with its instrument.
    fn notes(&self) -> Result<Vec<(&Instrument, Note)>, String> {
        let mut out = Vec::new();
        for track in &self.tracks {
            let name = &track.instrument;
            let instrument = self
                .instruments
                .iter()
                .find(|i| i.name == *name)
                .ok_or_else(|| format!("instrument `{name}` is not defined"))?;
            let (notes, _) = self.read(track).map_err(|e| format!("{name}: {e}"))?;
            out.extend(notes.into_iter().map(|n| (instrument, n)));
        }
        Ok(out)
    }
}

/// Faults that make a sound impossible to build, and missing records.
pub fn sources(sounds: &[Sound]) -> Vec<String> {
    let mut problems = Vec::new();
    for sound in sounds {
        let path = sound.path.display();
        faults(sound, &mut |fault| {
            problems.push(format!("{path}: {}: {fault}", sound.id))
        });
    }
    problems
}

fn faults(sound: &Sound, tell: &mut dyn FnMut(String)) {
    let score = &sound.score;
    let r = &score.record;
    for (name, value) in [
        ("author", &r.author),
        ("method", &r.method),
        ("licence", &r.licence),
        ("originality", &r.originality),
        ("originality_reviewed", &r.originality_reviewed),
    ] {
        if value.trim().is_empty() {
            tell(format!("its record has no {name}"));
        }
    }
    if !r.originality.is_empty() && r.originality != ORIGINAL {
        tell(format!("originality must state `{ORIGINAL}`"));
    }
    if !r.originality_reviewed.is_empty() && !check::date(&r.originality_reviewed) {
        tell(format!(
            "originality_reviewed is `{}`, not a date such as 2026-12-23",
            r.originality_reviewed
        ));
    }

    let mut range = |name: &str, value: f64, low: f64, high: f64| {
        let fits = (low..=high).contains(&value);
        if !fits {
            tell(format!("{name} is {value}, not {low} to {high}"));
        }
        fits
    };
    let mut fits = range("tempo", score.tempo, 20.0, 400.0);
    fits &= fits && range("length in seconds", score.seconds(), 0.01, LONGEST);
    fits &= range("level", score.level, 0.0, 10.0);
    if let Some(echo) = score.echo {
        fits &= range("echo.beats", echo.beats, 0.01, 16.0);
        fits &= range("echo.again", echo.again, 0.0, 0.9);
    }
    for i in &score.instruments {
        for (name, value, low, high) in [
            ("level", i.level, 0.0, 1.0),
            ("pan", i.pan, -1.0, 1.0),
            ("attack", i.attack, 0.0, 10.0),
            ("decay", i.decay, 0.0, 10.0),
            ("sustain", i.sustain, 0.0, 1.0),
            ("release", i.release, 0.001, 10.0),
            ("gate", i.gate, 0.01, 1.0),
            ("ratio", i.ratio, 0.0, 20.0),
            ("index", i.index, 0.0, 20.0),
            ("index_decay", i.index_decay, 0.0, 10.0),
            ("width", i.width, 0.05, 0.95),
            ("slide", i.slide, -48.0, 48.0),
            ("vibrato", i.vibrato, 0.0, 2.0),
            ("echo", i.echo, 0.0, 1.0),
        ] {
            fits &= range(&format!("{}: {name}", i.name), value, low, high);
        }
    }
    for (n, i) in score.instruments.iter().enumerate() {
        if score.instruments[..n].iter().any(|j| j.name == i.name) {
            tell(format!("instrument `{}` is defined twice", i.name));
        }
    }
    if !fits {
        return;
    }
    let notes = match score.notes() {
        Ok(notes) => notes,
        Err(e) => return tell(e),
    };
    for track in &score.tracks {
        let end = score.read(track).map_or(0.0, |(_, end)| end);
        // Music must be written to its end, so that no forgotten bar stays silent.
        let wrong = match sound.kind {
            Kind::Music => (end - score.beats).abs() > 1e-6,
            Kind::Effect => end > score.beats + 1e-6,
        };
        if wrong {
            tell(format!(
                "{}: the notes take {end} beats, not {}",
                track.instrument, score.beats
            ));
        }
    }
    if sound.kind == Kind::Effect {
        for (i, note) in notes {
            let end = note.start + i.life(&note);
            if end > score.seconds() + 1e-6 {
                tell(format!(
                    "{}: a note rings until {end:.2} s, after the end at {:.2} s",
                    i.name,
                    score.seconds()
                ));
            }
        }
    }
}

/// Samples of each channel.
#[derive(Debug, Clone, PartialEq)]
pub struct Samples {
    pub channels: Vec<Vec<i16>>,
}

impl Sound {
    fn samples(&self) -> usize {
        (self.score.seconds() * RATE as f64).round() as usize
    }

    pub fn render(&self) -> Result<Samples, String> {
        let repeats = self.kind == Kind::Music;
        let mut mix = Mix::new(if repeats { 2 } else { 1 }, self.samples(), repeats);
        let notes = self.score.notes();
        for (instrument, note) in notes.map_err(|e| format!("{}: {e}", self.path.display()))? {
            mix.add(instrument, &note);
        }
        let echo = self.score.echo.map(|e| {
            let delay = e.beats * self.score.beat() * RATE as f64;
            (delay.round() as usize, e.again)
        });
        // A value that is too large stays at the limit, where the check finds it.
        let whole = |v: &f64| (v * 32768.0).round().clamp(-32768.0, 32767.0) as i16;
        let mixed = mix.finish(echo, self.score.level);
        Ok(Samples {
            channels: mixed
                .iter()
                .map(|c| c.iter().map(whole).collect())
                .collect(),
        })
    }

    /// The largest number of notes that sound at the same time.
    fn notes_at_once(&self) -> usize {
        let whole = self.samples();
        let mut changes = Vec::new();
        for (i, note) in self.score.notes().unwrap_or_default() {
            let at = |t: f64| (t * RATE as f64).round() as usize;
            let (start, end) = (at(note.start), at(note.start + i.life(&note)));
            changes.extend([(start, 1), (end, -1)]);
            if end > whole {
                // The rest is heard at the beginning.
                changes.extend([(0, 1), (end - whole, -1)]);
            }
        }
        changes.sort_unstable();
        let (mut now, mut most) = (0_i32, 0);
        for (_, change) in changes {
            now += change;
            most = most.max(now);
        }
        most.unsigned_abs() as usize
    }
}

impl Samples {
    pub fn len(&self) -> usize {
        self.channels.first().map_or(0, Vec::len)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// An uncompressed WAV file with 16 bits for each sample.
    pub fn wav(&self) -> Vec<u8> {
        let channels = self.channels.len() as u32;
        let (rate, data) = (RATE as u32, self.len() as u32 * channels * 2);
        let mut out = Vec::with_capacity(44 + data as usize);
        out.extend(b"RIFF");
        out.extend((36 + data).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16_u32.to_le_bytes());
        out.extend(1_u16.to_le_bytes());
        out.extend((channels as u16).to_le_bytes());
        out.extend(rate.to_le_bytes());
        out.extend((rate * channels * 2).to_le_bytes());
        out.extend((channels as u16 * 2).to_le_bytes());
        out.extend(16_u16.to_le_bytes());
        out.extend(b"data");
        out.extend(data.to_le_bytes());
        for i in 0..self.len() {
            for channel in &self.channels {
                out.extend(channel[i].to_le_bytes());
            }
        }
        out
    }
}

/// Whether the finished sounds keep the limits of the specification.
pub fn check(lib: &Library) -> Report {
    let mut report = Report::default();
    let mut bytes = 0;
    for sound in &lib.sounds {
        match sound.render() {
            Ok(samples) => {
                bytes += samples.wav().len();
                let found = limits(sound, &samples);
                let found = found.iter().map(|p| format!("{}: {p}", sound.id));
                report.problems.extend(found);
                report.notes.push(format!(
                    "{}: {:.2} s, loudest sample {:.1} dB below full scale, at most {} notes at once{}",
                    sound.id,
                    samples.len() as f64 / RATE as f64,
                    -20.0 * (f64::from(peak(&samples)) / 32768.0).log10(),
                    sound.notes_at_once(),
                    if sound.score.sketch { ", a sketch" } else { "" },
                ));
            }
            Err(e) => report.problems.push(e),
        }
    }
    if bytes > ALL_BYTES {
        report.problems.push(format!(
            "all sounds take {:.1} MB together, and {} MB are allowed",
            bytes as f64 / 1e6,
            ALL_BYTES / 1_000_000
        ));
    }
    report
}

fn peak(samples: &Samples) -> i32 {
    let all = samples.channels.iter().flatten();
    all.map(|s| i32::from(*s).abs()).max().unwrap_or(0)
}

/// Compares one finished sound with the limits.
pub fn limits(sound: &Sound, samples: &Samples) -> Vec<String> {
    let mut problems = Vec::new();
    let seconds = samples.len() as f64 / RATE as f64;
    let [least, most] = MUSIC_SECONDS;
    match sound.kind {
        Kind::Effect if seconds > EFFECT_SECONDS => problems.push(format!(
            "lasts {seconds:.2} s, and an effect lasts at most {EFFECT_SECONDS} s"
        )),
        Kind::Music if seconds > most || (seconds < least && !sound.score.sketch) => problems.push(
            format!("lasts {seconds:.2} s, and music lasts {least} to {most} s"),
        ),
        _ => {}
    }
    if sound.kind == Kind::Music {
        let (notes, instruments) = (sound.notes_at_once(), sound.score.instruments.len());
        if notes > NOTES_AT_ONCE {
            problems.push(format!(
                "{notes} notes sound at once, and {NOTES_AT_ONCE} are allowed"
            ));
        }
        if instruments > INSTRUMENTS {
            problems.push(format!(
                "has {instruments} instruments, and {INSTRUMENTS} are allowed"
            ));
        }
    }
    if peak(samples) == 0 {
        problems.push("is silent throughout".into());
    }
    let full = |s: &i16| [i16::MIN, i16::MAX].contains(s);
    let first = samples
        .channels
        .iter()
        .filter_map(|c| c.iter().position(full));
    if let Some(at) = first.min() {
        problems.push(format!(
            "is too loud: a sample reaches the limit of the format at {:.3} s",
            at as f64 / RATE as f64
        ));
    }
    let step = |a: i16, b: i16| (i32::from(a) - i32::from(b)).abs();
    for channel in &samples.channels {
        let (Some(&start), Some(&end)) = (channel.first(), channel.last()) else {
            continue;
        };
        match sound.kind {
            Kind::Effect => {
                for (name, value) in [("begins", start), ("ends", end)] {
                    if i32::from(value).abs() > EFFECT_EDGE {
                        problems.push(format!(
                            "{name} with a sample of {:.1}% of full scale, and 1% is allowed",
                            f64::from(value).abs() / 327.68
                        ));
                    }
                }
            }
            Kind::Music => {
                let largest = channel.windows(2).map(|w| step(w[0], w[1])).max();
                let largest = largest.unwrap_or(0);
                if step(end, start) > largest {
                    problems.push(format!(
                        "clicks where it repeats: a step of {}, and the largest elsewhere is {largest}",
                        step(end, start)
                    ));
                }
            }
        }
    }
    problems
}

/// What the game must know about a sound file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub kind: Kind,
    /// Relative to the output.
    pub file: String,
    pub channels: usize,
    /// For each channel.
    pub samples: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct List {
    pub version: u32,
    pub rate: usize,
    pub sounds: BTreeMap<String, Entry>,
}

/// Writes every sound file and their list.
pub fn pack(sounds: &[Sound], dir: &Path) -> Result<(), String> {
    let mut list = List {
        version: VERSION,
        rate: RATE,
        sounds: BTreeMap::new(),
    };
    for sound in sounds {
        let samples = sound.render()?;
        let path = dir.join(&sound.file);
        let io = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(io)?;
        }
        fs::write(&path, samples.wav()).map_err(io)?;
        let parts = sound.file.iter().map(|p| p.to_string_lossy());
        list.sounds.insert(
            sound.id.clone(),
            Entry {
                kind: sound.kind,
                file: parts.collect::<Vec<_>>().join("/"),
                channels: samples.channels.len(),
                samples: samples.len(),
            },
        );
    }
    crate::pack::json(&dir.join(LIST), &list)
}
