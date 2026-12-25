//! Reads the packed music and effects.
//!
//! As in [`crate::library`], nothing in the files is trusted. A sound has to have exactly the form
//! that the asset tool writes, so whoever plays it gets plain samples and has nothing to decode.

use crate::effects::Effect;
use crate::library::{BUILD_COMMAND, MAX_JSON, THEME, bytes, failed};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::path::Path;

/// Samples of each channel in a second.
pub const RATE: usize = 48_000;

/// The list of the sounds, with a version of its own.
const LIST: &str = "shared/sounds.json";
const VERSION: u32 = 1;
/// Bytes before the samples.
const HEADER: usize = 44;

/// What the files have to be. Together they cannot take more than 20 MB.
struct Form {
    kind: &'static str,
    channels: usize,
    /// For each channel.
    samples: RangeInclusive<usize>,
}

/// 60 to 90 s in stereo.
const MUSIC: Form = Form {
    kind: "music",
    channels: 2,
    samples: 60 * RATE..=90 * RATE,
};
/// At most 1.5 s in mono.
const EFFECT: Form = Form {
    kind: "effect",
    channels: 1,
    samples: 1..=RATE * 3 / 2,
};

#[derive(Deserialize)]
struct Head {
    version: u32,
}

#[derive(Deserialize)]
struct List {
    rate: usize,
    sounds: BTreeMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    kind: String,
    file: String,
    channels: usize,
    samples: usize,
}

pub struct Sound {
    pub channels: usize,
    /// Those of all channels in turn.
    pub samples: Vec<i16>,
}

impl Sound {
    pub fn seconds(&self) -> f64 {
        (self.samples.len() / self.channels) as f64 / RATE as f64
    }
}

pub struct Sounds {
    pub music: Sound,
    /// In the order of [`Effect::ALL`].
    pub(crate) effects: Vec<Sound>,
}

impl Sounds {
    /// Reads the packed files from the folder that holds the packed art.
    pub fn open(folder: &Path) -> Result<Self, String> {
        read(folder).map_err(|reason| unusable(&reason))
    }

    pub fn effect(&self, effect: Effect) -> &Sound {
        &self.effects[effect as usize]
    }
}

/// What the terminal says about packed sound that cannot be used.
pub(crate) fn unusable(reason: &str) -> String {
    format!(
        "The packed sound cannot be used: {reason}\n\
         Run this in the repository's main folder:\n{BUILD_COMMAND}"
    )
}

/// The error names the file and the reason.
pub(crate) fn read(folder: &Path) -> Result<Sounds, String> {
    let path = folder.join(LIST);
    let text = bytes(&path, MAX_JSON)?;
    let head: Head = serde_json::from_slice(&text).map_err(|e| failed(&path, e))?;
    if head.version != VERSION {
        let reason = format!("It has version {}, not {VERSION}.", head.version);
        return Err(failed(&path, reason));
    }
    let list: List = serde_json::from_slice(&text).map_err(|e| failed(&path, e))?;
    if list.rate != RATE {
        let reason = format!("It has {} samples in a second, not {RATE}.", list.rate);
        return Err(failed(&path, reason));
    }
    let sound = |id: String, file: String, form: &Form| {
        let entry = list.sounds.get(&id);
        let entry = entry.ok_or_else(|| failed(&path, format!("It has no `{id}`.")))?;
        // The game knows where each file is, so a path from the list is never opened.
        let fits = entry.kind == form.kind
            && entry.file == file
            && entry.channels == form.channels
            && form.samples.contains(&entry.samples);
        if !fits {
            let reason = format!("The form of `{id}` is outside the limits.");
            return Err(failed(&path, reason));
        }
        wav(&folder.join(file), entry.channels, entry.samples)
    };
    let effect = |effect: Effect| {
        let name = effect.name();
        let file = format!("shared/sound/{name}.wav");
        sound(format!("sound.{name}"), file, &EFFECT)
    };
    Ok(Sounds {
        music: sound(
            format!("music.{THEME}"),
            format!("{THEME}/music.wav"),
            &MUSIC,
        )?,
        effects: Effect::ALL
            .into_iter()
            .map(effect)
            .collect::<Result<_, _>>()?,
    })
}

/// Reads an uncompressed file with 16 bits for each sample, whose size is known.
fn wav(path: &Path, channels: usize, samples: usize) -> Result<Sound, String> {
    let data = samples * channels * 2;
    let bytes = bytes(path, (HEADER + data) as u64)?;
    if bytes.len() < HEADER + data {
        return Err(failed(path, "The file is too short."));
    }
    let (head, data) = bytes.split_at(HEADER);
    if head != header(channels, data.len()) {
        return Err(failed(path, "The sound has another form."));
    }
    let samples = data.as_chunks::<2>().0;
    Ok(Sound {
        channels,
        samples: samples.iter().map(|s| i16::from_le_bytes(*s)).collect(),
    })
}

/// The only header that the asset tool writes for this form.
fn header(channels: usize, data: usize) -> Vec<u8> {
    let word = |value: usize| (value as u32).to_le_bytes();
    let half = |value: usize| (value as u16).to_le_bytes();
    let mut out = Vec::with_capacity(HEADER);
    out.extend(b"RIFF");
    out.extend(word(HEADER - 8 + data));
    out.extend(b"WAVEfmt ");
    out.extend(word(16));
    out.extend(half(1)); // not compressed
    out.extend(half(channels));
    out.extend(word(RATE));
    out.extend(word(RATE * channels * 2));
    out.extend(half(channels * 2));
    out.extend(half(16));
    out.extend(b"data");
    out.extend(word(data));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::path::PathBuf;

    const SKILL: &str = "shared/sound/skill.wav";

    fn packed() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/build")
    }

    /// A copy of the packed sounds, in which a test replaces single files.
    struct Copy(PathBuf);

    impl Copy {
        fn new(name: &str) -> Self {
            let name = format!("tumblekin-sounds-{name}-{}", std::process::id());
            let copy = Self(std::env::temp_dir().join(name));
            let files = Effect::ALL.map(|e| format!("shared/sound/{}.wav", e.name()));
            let others = [LIST.to_string(), format!("{THEME}/music.wav")];
            for file in files.into_iter().chain(others) {
                let to = copy.0.join(&file);
                fs::create_dir_all(to.parent().unwrap()).unwrap();
                fs::copy(packed().join(&file), to)
                    .unwrap_or_else(|e| panic!("{file}: {e}. Build it first: {BUILD_COMMAND}"));
            }
            copy
        }

        /// The message about an unusable file, which names the file and the build command.
        fn refused(&self, file: &str, reason: &str) {
            let error = Sounds::open(&self.0).err().expect("it is refused");
            let path = self.0.join(file).display().to_string();
            for part in [path.as_str(), reason, BUILD_COMMAND] {
                assert!(error.contains(part), "no `{part}` in: {error}");
            }
        }
    }

    impl Drop for Copy {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn packed_sounds_can_be_used() {
        let sounds = Sounds::open(&packed()).unwrap_or_else(|e| panic!("{e}"));
        assert!((60.0..=90.0).contains(&sounds.music.seconds()));
        for effect in Effect::ALL {
            let sound = sounds.effect(effect);
            assert!(sound.seconds() > 0.0 && sound.seconds() <= 1.5);
            assert!(sound.samples.iter().any(|s| *s != 0), "{effect:?}");
            let file = packed().join(format!("shared/sound/{}.wav", effect.name()));
            let last = sound.samples.last().unwrap().to_le_bytes();
            assert!(fs::read(file).unwrap().ends_with(&last), "{effect:?}");
        }
    }

    /// "Damaged file", a missing one and an oversized one.
    #[test]
    fn unusable_files_are_refused() {
        let copy = Copy::new("files");
        assert!(Sounds::open(&copy.0).is_ok());
        for file in [SKILL, "lantern-falls/music.wav"] {
            let path = copy.0.join(file);
            let whole = fs::read(&path).unwrap();
            for length in [0, HEADER - 1, HEADER, whole.len() - 1] {
                fs::write(&path, &whole[..length]).unwrap();
                copy.refused(file, "The file is too short.");
            }
            // Every part of the header matters.
            for i in 0..HEADER {
                let mut bytes = whole.clone();
                bytes[i] ^= 1;
                fs::write(&path, bytes).unwrap();
                copy.refused(file, "The sound has another form.");
            }
            fs::write(&path, [&whole[..], &[0]].concat()).unwrap();
            copy.refused(file, "The file is too large.");
            // Larger than any limit, and without space on the disk.
            File::create(&path).unwrap().set_len(1 << 40).unwrap();
            copy.refused(file, "The file is too large.");
            fs::remove_file(&path).unwrap();
            copy.refused(file, "");
            fs::write(&path, whole).unwrap();
        }
        assert!(Sounds::open(&copy.0).is_ok());
    }

    #[test]
    fn unusable_lists_are_refused() {
        let copy = Copy::new("lists");
        let path = copy.0.join(LIST);
        let whole: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for (place, value, reason) in [
            ("/version", 2.into(), "It has version 2, not 1."),
            ("/rate", 44_100.into(), "44100 samples in a second"),
            ("/sounds/sound.skill/kind", "music".into(), "`sound.skill`"),
            ("/sounds/sound.skill/channels", 2.into(), "`sound.skill`"),
            ("/sounds/sound.skill/samples", 0.into(), "`sound.skill`"),
            (
                "/sounds/sound.skill/samples",
                72_001.into(),
                "`sound.skill`",
            ),
            (
                "/sounds/sound.skill/file",
                "../../secret.wav".into(),
                "`sound.skill`",
            ),
            (
                "/sounds/music.lantern-falls/samples",
                (60 * RATE - 1).into(),
                "`music.lantern-falls`",
            ),
            (
                "/sounds/music.lantern-falls/samples",
                u64::MAX.into(),
                "`music.lantern-falls`",
            ),
            ("/sounds", serde_json::json!({}), "It has no `music."),
        ] {
            let mut list = whole.clone();
            *list.pointer_mut(place).unwrap() = value;
            fs::write(&path, list.to_string()).unwrap();
            copy.refused(LIST, reason);
        }
        fs::write(&path, "{").unwrap();
        copy.refused(LIST, "");
        File::create(&path).unwrap().set_len(1 << 40).unwrap();
        copy.refused(LIST, "The file is too large.");
        fs::remove_file(&path).unwrap();
        copy.refused(LIST, "");
    }
}
