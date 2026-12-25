//! `game-menu` and `player-settings`, as far as they concern a start of the program. The tests use
//! the packed library, so build it first.

use super::*;
use crate::play::tests::{folder, library};
use crate::play::{Command, Held};
use crate::settings::Settings;
use crate::strip::Button;
use std::fs;

/// The files of a player, in a folder of its own for each test.
struct Player(PathBuf);

impl Player {
    fn new(name: &str) -> Self {
        let folder = folder(&format!("start-{name}"));
        fs::create_dir(&folder).unwrap();
        Self(folder)
    }

    fn settings(&self) -> PathBuf {
        self.0.join("config/tumblekin/settings.json")
    }

    /// Writes a settings file as it could be on the disk.
    fn write(&self, text: &str) {
        fs::create_dir_all(self.settings().parent().unwrap()).unwrap();
        fs::write(self.settings(), text).unwrap();
    }

    fn start_with(&self, args: &[&str], less_motion: bool) -> Game {
        let options = Options::parse(args.iter().map(OsString::from)).expect("known options");
        let places = Places {
            replays: Some(self.0.join("replays")),
            settings: Some(self.settings()),
        };
        let player = super::Player::new(options, places);
        let mut game = game(library(None), player, less_motion);
        assert!(game.loading().is_none());
        game.camera.fit([1920, 1080]);
        game
    }

    fn start(&self, args: &[&str]) -> Game {
        self.start_with(args, false)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn second(game: &mut Game) {
    for _ in 0..60 {
        game.update(1.0 / 60.0, Held::default());
    }
}

// ── The menu at the start ───────────────────────────────────────────────

/// Each name that the game offers opens the level of that name, also from a recording.
#[test]
fn offers_have_the_names_of_their_levels() {
    for offer in &LEVELS {
        assert_eq!((offer.level)().name, offer.name);
        let found = sim::Level::find(offer.name).expect("a level that recordings can name");
        assert_eq!(found.name, offer.name);
    }
}

/// "Known name".
#[test]
fn trial_level_by_name() {
    let player = Player::new("trial");
    let mut game = player.start(&["--level", "trial-swim"]);
    assert!(!game.has_menu());
    second(&mut game);
    assert_eq!(game.level.name, "trial-swim");
    assert!(game.sim().tick() > 50);
    game.command(Command::Press(Button::Reset));
    assert_eq!((game.level.name, game.sim().tick()), ("trial-swim", 0));
}

/// "Replay of a trial level": opened in the practice level, and at the start.
#[test]
fn replay_of_a_trial_level() {
    let player = Player::new("trial-replay");
    let mut game = player.start(&["--level", "trial-swim"]);
    game.command(Command::Press(Button::Spawn));
    second(&mut game);
    game.command(Command::Save);
    let path = player.0.join("replays/session-0001.replay");

    let mut practice = player.start(&["--level", "sandbox"]);
    practice.command(Command::Open);
    let named = player.start(&[path.to_str().unwrap()]);
    for mut game in [practice, named] {
        assert_eq!((game.level.name, game.sim().tick()), ("trial-swim", 0));
        second(&mut game);
        assert_eq!(game.sim().walkers().len(), 1);
    }
}

#[test]
fn options() {
    let parse = |args: &[&str]| Options::parse(args.iter().map(OsString::from));
    assert_eq!(parse(&[]), Some(Options::default()));
    let all = parse(&[
        "--window", "--still", "--mute", "--level", "sandbox", "a.replay",
    ]);
    let expected = Options {
        windowed: true,
        still: true,
        mute: true,
        level: Some(0),
        replay: Some("a.replay".into()),
    };
    assert_eq!(all, Some(expected));
    let trial = parse(&["--level", "trial-swim"]).expect("a known level");
    assert_eq!(trial.level, Some(1));
    for wrong in [&["--level"][..], &["--level", "meadow"], &["--other"]] {
        assert_eq!(parse(wrong), None);
    }
}

/// "First start", "Level named" and "Setting only".
#[test]
fn only_a_level_or_a_replay_goes_past_the_menu() {
    let player = Player::new("past");
    for (args, waits) in [
        (&[][..], true),
        (&["--window", "--still", "--mute"], true),
        (&["--level", "sandbox"], false),
    ] {
        let mut game = player.start(args);
        assert_eq!(game.has_menu(), waits, "{args:?}");
        assert_eq!(game.settings().full_screen, !args.contains(&"--window"));
        assert_eq!(game.message(), None);
        second(&mut game);
        assert_eq!(game.sim().tick() == 0, waits, "{args:?}");
    }
}

/// "Damaged replay", and one that can be played.
#[test]
fn a_replay_at_the_start() {
    let player = Player::new("replay");
    let mut game = player.start(&["--level", "sandbox"]);
    second(&mut game);
    game.command(Command::Save);
    let path = player.0.join("replays/session-0001.replay");
    let name = path.to_str().unwrap().to_owned();
    let mut game = player.start(&[&name]);
    assert!(!game.has_menu());
    second(&mut game);
    assert!(game.sim().tick() > 50);

    fs::write(&path, "damaged").unwrap();
    for args in [&[&*name][..], &["--level", "sandbox", &*name]] {
        let mut game = player.start(args);
        assert!(game.has_menu());
        let reason = game.message().expect("a reason").to_owned();
        assert!(reason.contains("replay"), "{reason}");
        // It waits for the player, however long that takes.
        for _ in 0..10 {
            second(&mut game);
        }
        assert_eq!(game.message(), Some(&*reason));
        assert_eq!(game.sim().tick(), 0);
    }
}

// ── Settings ────────────────────────────────────────────────────────────

/// "Defaults" and "Nothing changed".
#[test]
fn defaults_write_nothing() {
    let player = Player::new("defaults");
    let mut game = player.start(&[]);
    assert_eq!(game.settings(), &Settings::default());
    game.command(Command::Use);
    second(&mut game);
    drop(game);
    assert!(!player.settings().exists());
}

/// "Next start". A change is in the file at once.
#[test]
fn settings_come_back() {
    let player = Player::new("back");
    let mut game = player.start(&[]);
    game.command(Command::Colourway);
    // To the options, and there to the music.
    for command in [
        Command::Arrow([0, 1]),
        Command::Arrow([0, 1]),
        Command::Use,
        Command::Arrow([0, 1]),
    ] {
        game.command(command);
    }
    for _ in 0..7 {
        game.command(Command::Arrow([-1, 0]));
    }
    let expected = Settings {
        music: 3,
        colourway: 1,
        ..Settings::default()
    };
    assert_eq!(game.settings(), &expected);
    let text = fs::read_to_string(player.settings()).unwrap();
    let lines = text.lines().count();
    assert_eq!(lines, 5, "only the version and what has changed: {text}");
    assert_eq!(player.start(&[]).settings(), &expected);
}

/// "Saved as on" and "Request withdrawn".
#[test]
fn the_system_wins_at_the_start() {
    let player = Player::new("motion");
    player.write(r#"{"version": 1, "moving_colours": true}"#);
    let mut game = player.start_with(&[], true);
    assert!(!game.settings().cycling && game.settings().less_motion);
    let colours = game.colours();
    second(&mut game);
    assert!(game.colours() == colours);
    // The player can switch them on for the session.
    game.command(Command::Cycling);
    second(&mut game);
    assert!(game.colours() != colours);
    assert!(!player.start_with(&[], true).settings().cycling);

    let player = Player::new("withdrawn");
    player.start_with(&[], true);
    assert!(!player.settings().exists());
    assert!(player.start(&[]).settings().cycling);
}

/// "Muted once", and the same for the other two options.
#[test]
fn start_options_win_for_one_session() {
    let player = Player::new("options");
    player.write(r#"{"version": 1, "sound": true}"#);
    let mut game = player.start(&["--mute", "--window", "--still"]);
    let now = game.settings();
    assert!(!now.sound && !now.full_screen && !now.cycling);
    game.command(Command::Music);
    assert_eq!(game.settings().effects_volume(), None);
    let next = player.start(&[]);
    let expected = Settings {
        music: 0,
        ..Settings::default()
    };
    assert_eq!(next.settings(), &expected);

    // What the player changes in such a session is kept.
    let mut game = player.start(&["--window"]);
    game.command(Command::Screen);
    assert!(game.settings().full_screen);
    game.command(Command::Screen);
    assert!(!player.start(&[]).settings().full_screen);
}

/// "Damaged file", "Newer file" and "One bad value". No file stops the start.
#[test]
fn unsuitable_settings() {
    let player = Player::new("damaged");
    player.write("\u{1}\u{2} random");
    let game = player.start(&[]);
    assert_eq!(game.settings(), &Settings::default());
    let text = "The settings could not be read. The defaults apply.";
    assert_eq!(game.message(), Some(text));
    let kept = fs::read_to_string(player.settings()).unwrap();
    assert_eq!(kept, "\u{1}\u{2} random");
    // Past the menu, the strip says it.
    let game = player.start(&["--level", "sandbox"]);
    assert_eq!(game.message(), Some(text));

    let newer = r#"{"version": 2, "music": {"title": 3}}"#;
    player.write(newer);
    let mut game = player.start(&[]);
    assert!(game.message().unwrap().contains("newer version"));
    game.command(Command::Colourway);
    let old = player.settings().with_file_name("settings-old.json");
    assert_eq!(fs::read_to_string(old).unwrap(), newer);
    assert_eq!(player.start(&[]).settings().colourway, 1);

    player.write(r#"{"version": 1, "music": 11, "colours": "moonlight"}"#);
    let game = player.start(&[]);
    let expected = Settings {
        colourway: 1,
        ..Settings::default()
    };
    assert_eq!((game.settings(), game.message()), (&expected, None));
    player.write(r#"{"version": 1, "colours": "noon"}"#);
    assert_eq!(player.start(&[]).settings(), &Settings::default());
}

/// "Folder is read-only": here the folder's place is taken by a file.
#[test]
fn settings_that_cannot_be_saved() {
    let player = Player::new("read-only");
    let mut game = player.start(&["--level", "sandbox"]);
    let blocked = player.0.join("config");
    fs::write(&blocked, "kept").unwrap();
    game.command(Command::Screen);
    assert!(!game.settings().full_screen);
    let message = game.message().expect("a message").to_owned();
    assert!(message.starts_with("Setting not saved: "), "{message}");
    // A key that has a message of its own says both.
    game.command(Command::Sound);
    let message = game.message().expect("a message").to_owned();
    assert!(
        message.starts_with("Sound: off. Setting not saved: "),
        "{message}"
    );
    assert!(crate::strip::tests::fits(&message));
    second(&mut game);
    assert!(game.sim().tick() > 50);
    assert_eq!(fs::read_to_string(blocked).unwrap(), "kept");
}

/// The folders that each system names. A relative one is not used.
#[test]
fn places_of_the_files() {
    let find = |windows, variables: &[(&str, &str)]| {
        Places::find(windows, |name| {
            let found = variables.iter().find(|(n, _)| *n == name);
            found.map(|(_, value)| value.into())
        })
    };
    let home = ("HOME", "/home/player");
    let usual = find(false, &[home, ("XDG_CONFIG_HOME", "relative")]);
    let expected = "/home/player/.config/tumblekin/settings.json";
    assert_eq!(usual.settings, Some(expected.into()));
    let expected = "/home/player/.local/share/tumblekin/replays";
    assert_eq!(usual.replays, Some(expected.into()));
    let own = find(false, &[home, ("XDG_CONFIG_HOME", "/own")]);
    assert_eq!(own.settings, Some("/own/tumblekin/settings.json".into()));
    // An absolute path of this system stands for the one of Windows.
    let windows = find(true, &[home, ("LOCALAPPDATA", "/local")]);
    assert_eq!(
        windows.settings,
        Some("/local/tumblekin/settings.json".into())
    );
    let unknown = find(false, &[]);
    assert_eq!((unknown.replays, unknown.settings), (None, None));
}
