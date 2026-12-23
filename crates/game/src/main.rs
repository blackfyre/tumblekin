//! Starts the game.

use bevy::app::AppExit;
use game::library::Library;
use game::play::Game;
use game::shell;
use sim::Level;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const USAGE: &str = "usage: game [--window] [--still] [replay file]
  --window   start in a window instead of on the full screen
  --still    hold the moving colours still, as a system with reduced motion does";

fn main() -> ExitCode {
    let (mut windowed, mut still, mut replay) = (false, false, None);
    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            Some("--window") => windowed = true,
            Some("--still") => still = true,
            Some(other) if other.starts_with('-') => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            _ => replay = Some(PathBuf::from(arg)),
        }
    }
    let library = match Library::find() {
        Ok(library) => library,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::FAILURE;
        }
    };
    let mut game = Game::new(library, Level::sandbox(), replays());
    game.set_cycling(!still && !reduced_motion());
    if let Some(path) = replay {
        game.open(&path);
    }
    match shell::app(game, windowed).run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// The folder for recordings, in the place that the desktop names for a program's data.
fn replays() -> PathBuf {
    let absolute = |name: &str| {
        let path = PathBuf::from(std::env::var_os(name)?);
        path.is_absolute().then_some(path)
    };
    let data = if cfg!(windows) {
        absolute("LOCALAPPDATA")
    } else {
        absolute("XDG_DATA_HOME").or_else(|| Some(absolute("HOME")?.join(".local/share")))
    };
    data.unwrap_or_default().join("tumblekin/replays")
}

/// Whether the desktop asks for reduced motion. Desktops that do not know the setting do not.
fn reduced_motion() -> bool {
    let asked = Command::new("busctl")
        .args(["--user", "--timeout=1", "call"])
        .args([
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
        ])
        .args(["org.freedesktop.portal.Settings", "ReadOne", "ss"])
        .args(["org.freedesktop.appearance", "reduced-motion"])
        .output();
    // The answer of a desktop that asks for it is `v u 1`.
    asked.is_ok_and(|o| o.status.success() && o.stdout.trim_ascii().ends_with(b"u 1"))
}
