//! Starts the game.

use bevy::app::AppExit;
use game::library::Library;
use game::shell;
use game::sounds::Sounds;
use game::start::{self, Options, Places};
use std::process::{Command, ExitCode};

const USAGE: &str = "usage: game [--window] [--still] [--mute] [--level sandbox] [replay file]
  --window   start in a window instead of on the full screen
  --still    hold the moving colours still, as a system with reduced motion does
  --mute     start with the sound off
  --level    start this level at once, without the menu, as a replay file does";

fn main() -> ExitCode {
    let Some(options) = Options::parse(std::env::args_os().skip(1)) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let files = Library::folder()
        .and_then(|folder| Ok((Library::open(&folder, None)?, Sounds::open(&folder)?)));
    let (library, sounds) = match files {
        Ok(files) => files,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::FAILURE;
        }
    };
    let places = Places::find(cfg!(windows), |name| std::env::var_os(name));
    let game = start::game(library, &options, places, reduced_motion());
    let windowed = !game.settings().full_screen;
    match shell::app(game, sounds, windowed).run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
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
