//! The player's settings, and the local file that keeps them.
//!
//! The file holds only what the player has changed. It can be damaged or come from another version,
//! so nothing in it is trusted, and nothing in it stops the start of the game.

use crate::replay_file::replace;
use serde::Serialize;
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// The loudest step of a volume, at which a sound is heard as its file states it.
pub const MAX_VOLUME: u8 = 10;

const VERSION: u64 = 1;
/// Longest file that is read, in bytes.
const MAX_BYTES: u64 = 4096;
/// The name that an unsuitable file gets before a new one takes its place.
const OLD: &str = "settings-old.json";

const DAMAGED: &str = "The settings could not be read. The defaults apply.";
const NEWER: &str = "The settings are from a newer version. The defaults apply.";

/// In the order of the options page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Sound,
    Music,
    Effects,
    Screen,
    Cycling,
    Colours,
}

impl Setting {
    pub const ALL: [Self; 6] = [
        Self::Sound,
        Self::Music,
        Self::Effects,
        Self::Screen,
        Self::Cycling,
        Self::Colours,
    ];
}

/// What applies in this session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub sound: bool,
    /// From 0 to [`MAX_VOLUME`].
    pub music: u8,
    pub effects: u8,
    pub full_screen: bool,
    /// Whether the colours move.
    pub cycling: bool,
    pub colourway: usize,
    /// Whether the system asks for reduced motion.
    pub less_motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            music: MAX_VOLUME,
            effects: MAX_VOLUME,
            full_screen: true,
            cycling: true,
            colourway: 0,
            less_motion: false,
        }
    }
}

impl Settings {
    /// The factor for the music, or `None` when none may be mixed.
    pub fn music_volume(&self) -> Option<f32> {
        (self.sound && self.music > 0).then(|| factor(self.music))
    }

    /// The factor for the effects, or `None` when none may be mixed.
    pub fn effects_volume(&self) -> Option<f32> {
        (self.sound && self.effects > 0).then(|| factor(self.effects))
    }
}

/// What a step of a volume multiplies the samples by.
fn factor(step: u8) -> f32 {
    (f32::from(step) / f32::from(MAX_VOLUME)).powi(2)
}

/// The settings that the player has changed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Saved {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub music: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effects: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_screen: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moving_colours: Option<bool>,
    /// The name of a colourway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colours: Option<String>,
}

#[derive(Serialize)]
struct Contents<'a> {
    version: u64,
    #[serde(flatten)]
    saved: &'a Saved,
}

/// Keeps the settings in their file.
pub struct Store {
    /// `None` when the system names no folder for settings.
    path: Option<PathBuf>,
    pub saved: Saved,
}

impl Store {
    /// Reads the file. An unsuitable one gives the defaults and a text for the player.
    pub fn open(path: Option<PathBuf>) -> (Self, Option<&'static str>) {
        let read = path.as_deref().map_or(Ok(Saved::default()), read);
        let (saved, problem) = match read {
            Ok(saved) => (saved, None),
            Err(problem) => (Saved::default(), Some(problem)),
        };
        (Self { path, saved }, problem)
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Writes the file. When this fails, an existing one is unchanged.
    pub fn write(&self) -> io::Result<()> {
        let unknown = || io::Error::other("no folder for settings is known.");
        let path = self.path.as_deref().ok_or_else(unknown)?;
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let contents = Contents {
            version: VERSION,
            saved: &self.saved,
        };
        let text = serde_json::to_string_pretty(&contents)?;
        let old = path.with_file_name(OLD);
        let mut set_aside = false;
        let written = replace(path, |mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
            // Another version of the game may still understand it.
            if read(path).is_err() {
                fs::rename(path, &old)?;
                set_aside = true;
            }
            Ok(())
        });
        if written.is_err() && set_aside {
            // The first error is the one to report.
            let _ = fs::rename(&old, path);
        }
        written
    }
}

/// Reads the file. A single value outside its limits counts as not there.
fn read(path: &Path) -> Result<Saved, &'static str> {
    match fs::metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Saved::default()),
        // Anything but a file, such as a pipe, could keep the game waiting.
        Ok(data) if data.is_file() => {}
        _ => return Err(DAMAGED),
    }
    let mut bytes = vec![];
    let file = File::open(path).map_err(|_| DAMAGED)?;
    let read = file.take(MAX_BYTES + 1).read_to_end(&mut bytes);
    if read.is_err() || bytes.len() as u64 > MAX_BYTES {
        return Err(DAMAGED);
    }
    let contents: Value = serde_json::from_slice(&bytes).map_err(|_| DAMAGED)?;
    match contents["version"].as_u64() {
        Some(VERSION) => {}
        Some(version) if version > VERSION => return Err(NEWER),
        _ => return Err(DAMAGED),
    }
    let switch = |name: &str| contents[name].as_bool();
    let volume = |name: &str| {
        let step = u8::try_from(contents[name].as_u64()?).ok()?;
        (step <= MAX_VOLUME).then_some(step)
    };
    Ok(Saved {
        sound: switch("sound"),
        music: volume("music"),
        effects: volume("effects"),
        full_screen: switch("full_screen"),
        moving_colours: switch("moving_colours"),
        colours: contents["colours"].as_str().map(str::to_owned),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new empty folder for one test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("tumblekin-settings-{name}-{}", std::process::id());
            let folder = std::env::temp_dir().join(name);
            fs::create_dir(&folder).unwrap();
            Self(folder)
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }

        fn names(&self) -> Vec<String> {
            let entries = fs::read_dir(&self.0).unwrap();
            let name = |entry: io::Result<fs::DirEntry>| entry.unwrap().file_name();
            let mut names: Vec<String> = entries
                .map(|entry| name(entry).into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn volumes() {
        let mut settings = Settings {
            music: 5,
            ..Settings::default()
        };
        assert_eq!(settings.music_volume(), Some(0.25));
        assert_eq!(settings.effects_volume(), Some(1.0));
        settings.music = 0;
        assert_eq!(settings.music_volume(), None);
        settings.sound = false;
        assert_eq!(settings.effects_volume(), None);
    }

    /// Only what has changed is in the file, and it comes back.
    #[test]
    fn what_is_written_can_be_read() {
        let folder = Folder::new("written");
        let path = folder.0.join("new/settings.json");
        let (mut store, problem) = Store::open(Some(path.clone()));
        assert_eq!((&store.saved, problem), (&Saved::default(), None));
        store.saved.music = Some(3);
        store.saved.colours = Some("moonlight".into());
        store.write().unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let expected = r#"{"version": 1, "music": 3, "colours": "moonlight"}"#;
        let [text, expected] = [&*text, expected].map(|t| t.parse::<Value>().unwrap());
        assert_eq!(text, expected);
        let (again, problem) = Store::open(Some(path));
        assert_eq!((again.saved, problem), (store.saved, None));
    }

    /// Every kind of unsuitable file: the defaults apply, the file stays, and it is set aside
    /// byte for byte before a new one is written.
    #[test]
    fn unsuitable_files() {
        let long = format!("{{\"version\": 1{}}}", " ".repeat(MAX_BYTES as usize));
        let deep = "[".repeat(4000);
        for (contents, text) in [
            (&b"\x00\xff\x9b random"[..], DAMAGED),
            (b"", DAMAGED),
            (b"[1, 2]", DAMAGED),
            (b"{\"music\": 3}", DAMAGED),
            (b"{\"version\": \"1\"}", DAMAGED),
            (long.as_bytes(), DAMAGED),
            (deep.as_bytes(), DAMAGED),
            (b"{\"version\": 2, \"music\": \"soft\"}", NEWER),
        ] {
            let folder = Folder::new("unsuitable");
            fs::write(folder.file(), contents).unwrap();
            let (mut store, problem) = Store::open(Some(folder.file()));
            assert_eq!((&store.saved, problem), (&Saved::default(), Some(text)));
            assert_eq!(fs::read(folder.file()).unwrap(), contents);
            store.saved.sound = Some(false);
            store.write().unwrap();
            assert_eq!(folder.names(), [OLD, "settings.json"]);
            assert_eq!(fs::read(folder.0.join(OLD)).unwrap(), contents);
            let again = Store::open(Some(folder.file()));
            assert_eq!((again.0.saved, again.1), (store.saved, None));
        }
    }

    /// "One bad value": the others stay.
    #[test]
    fn bad_values_count_as_not_there() {
        let folder = Folder::new("values");
        let text = r#"{"version": 1, "music": 11, "effects": -1, "sound": "yes",
            "full_screen": false, "moving_colours": null, "colours": "moonlight", "other": 1}"#;
        fs::write(folder.file(), text).unwrap();
        let expected = Saved {
            full_screen: Some(false),
            colours: Some("moonlight".into()),
            ..Saved::default()
        };
        let (store, problem) = Store::open(Some(folder.file()));
        assert_eq!((store.saved, problem), (expected, None));
    }

    /// Something that is not a file is never opened, because reading it could last forever.
    #[test]
    fn something_else_in_its_place() {
        let folder = Folder::new("place");
        fs::create_dir(folder.file()).unwrap();
        assert_eq!(Store::open(Some(folder.file())).1, Some(DAMAGED));
        #[cfg(unix)]
        {
            fs::remove_dir(folder.file()).unwrap();
            std::os::unix::fs::symlink("/dev/zero", folder.file()).unwrap();
            assert_eq!(Store::open(Some(folder.file())).1, Some(DAMAGED));
        }
    }

    /// "Saving may fail": the reason is told, and nothing changes.
    #[test]
    fn failed_writing_changes_nothing() {
        let (store, problem) = Store::open(None);
        assert_eq!(problem, None);
        let error = store.write().unwrap_err().to_string();
        assert_eq!(error, "no folder for settings is known.");

        // The old name is taken by a folder that is not empty, so nothing can be set aside.
        let folder = Folder::new("fail");
        fs::write(folder.file(), "damaged").unwrap();
        fs::create_dir_all(folder.0.join(OLD).join("full")).unwrap();
        let (store, _) = Store::open(Some(folder.file()));
        assert!(store.write().is_err());
        assert_eq!(fs::read(folder.file()).unwrap(), b"damaged");
        assert_eq!(folder.names(), [OLD, "settings.json"]);
    }
}
