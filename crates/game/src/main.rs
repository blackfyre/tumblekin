//! Starts the game.

use bevy::app::AppExit;
use game::library::Library;
use game::loading::Loading;
use game::shell;
use game::start::{self, Options, Places, Player};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let Some(options) = Options::parse(std::env::args_os().skip(1)) else {
        eprintln!("{}", start::usage());
        return ExitCode::from(2);
    };
    let places = Places::find(cfg!(windows), |name| std::env::var_os(name));
    let player = Player::new(options, places);
    let mut app = shell::app(player.wants_window());
    // Everything that can take long waits for the window, or goes on beside it.
    shell::load(app.world_mut(), || {
        Loading::start(Library::folder, reduced_motion, |library, less_motion| {
            start::game(library, player, less_motion)
        })
    });
    match app.run() {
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
