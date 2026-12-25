//! How the game starts: its options, the places of its files, and whether the menu comes first.

use crate::library::Library;
use crate::menu::LEVELS;
use crate::play::Game;
use crate::settings::{Settings, Store};
use std::ffi::OsString;
use std::path::PathBuf;

/// What stands behind the program's name.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub windowed: bool,
    pub still: bool,
    pub mute: bool,
    /// A number in [`LEVELS`].
    pub level: Option<usize>,
    pub replay: Option<PathBuf>,
}

/// What to say when an option or a level is not known.
pub fn usage() -> String {
    let names = LEVELS.map(|offer| offer.name).join(", ");
    format!(
        "usage: game [--window] [--still] [--mute] [--level name] [replay file]
  --window   start in a window instead of on the full screen
  --still    hold the moving colours still, as a system with reduced motion does
  --mute     start with the sound off
  --level    start this level at once, without the menu, as a replay file does
             names: {names}"
    )
}

impl Options {
    /// `None` when something is not known.
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Option<Self> {
        let mut options = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--window") => options.windowed = true,
                Some("--still") => options.still = true,
                Some("--mute") => options.mute = true,
                Some("--level") => {
                    let name = args.next()?;
                    let level = LEVELS.iter().position(|offer| name == offer.name)?;
                    options.level = Some(level);
                }
                Some(other) if other.starts_with('-') => return None,
                _ => options.replay = Some(PathBuf::from(arg)),
            }
        }
        Some(options)
    }
}

/// Where the player's files are.
pub struct Places {
    /// The folder for recordings, unless the system names no folder for it.
    pub replays: Option<PathBuf>,
    /// The file for the settings, unless the system names no folder for it.
    pub settings: Option<PathBuf>,
}

impl Places {
    /// The places that the desktop names, from the variables of the system.
    pub fn find(windows: bool, variable: impl Fn(&str) -> Option<OsString>) -> Self {
        let absolute = |name: &str| {
            let path = PathBuf::from(variable(name)?);
            path.is_absolute().then_some(path)
        };
        let folder = |own: &str, usual: &str| {
            if windows {
                absolute("LOCALAPPDATA")
            } else {
                absolute(own).or_else(|| Some(absolute("HOME")?.join(usual)))
            }
        };
        let replays = folder("XDG_DATA_HOME", ".local/share");
        let settings = folder("XDG_CONFIG_HOME", ".config");
        Self {
            replays: replays.map(|folder| folder.join("tumblekin/replays")),
            settings: settings.map(|folder| folder.join("tumblekin/settings.json")),
        }
    }
}

/// What is known before the window opens.
pub struct Player {
    options: Options,
    replays: PathBuf,
    store: Store,
    /// What the player has to know about the settings.
    problem: Option<&'static str>,
}

impl Player {
    /// Reads the settings.
    pub fn new(options: Options, places: Places) -> Self {
        let (store, problem) = Store::open(places.settings);
        Self {
            options,
            replays: places.replays.unwrap_or_default(),
            store,
            problem,
        }
    }

    /// Whether the game starts in a window instead of on the full screen.
    pub fn wants_window(&self) -> bool {
        let full = self.store.saved.full_screen;
        self.options.windowed || !full.unwrap_or(Settings::default().full_screen)
    }
}

/// Prepares the game. `less_motion` states whether the system asks for reduced motion.
pub fn game(library: Library, player: Player, less_motion: bool) -> Game {
    let Player {
        options,
        replays,
        store,
        problem,
    } = player;
    let level = &LEVELS[options.level.unwrap_or(0)];
    let mut game = Game::new(library, (level.level)(), replays);
    game.keep_settings(store, less_motion);
    // The options win over what was saved, for this session.
    if options.windowed {
        game.set_full_screen(false);
    }
    if options.still {
        game.set_cycling(false);
    }
    if options.mute {
        game.mute();
    }
    // A replay closes the menu when it opens. Otherwise the menu shows why it did not.
    if options.level.is_none() || options.replay.is_some() {
        game.open_menu_at_start();
    }
    if let Some(path) = &options.replay {
        game.open_and_wait(path);
    }
    if let Some(problem) = problem {
        game.add_message(problem);
    }
    game
}

#[cfg(test)]
mod tests;
