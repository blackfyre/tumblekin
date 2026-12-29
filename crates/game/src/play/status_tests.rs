//! "Slow play is shown", "Slow play stays discreet" and the words of "Missing sound is said".

use super::tests::{SIZE, TICK, folder, game, picture, run};
use super::*;
use crate::menu::Entry;
use crate::strip::SLOW;
use crate::strip::tests::{Seen, fits};

fn play(game: &mut Game, seconds: f64, picture: f64) {
    for _ in 0..(seconds / picture).round() as u32 {
        game.update(picture, Held::default());
    }
}

/// "Too slow", "Full speed at a low picture rate" and "One hitch".
#[test]
fn a_slow_computer_is_named() {
    let mut game = game(Level::sandbox());
    play(&mut game, 10.0, 0.038);
    assert!(!game.pace.is_slow());
    play(&mut game, 10.0, TICK);
    game.update(5.0, Held::default());
    play(&mut game, 5.0, 0.017);
    assert!(!game.pace.is_slow());
    game.update(5.0, Held::default());
    play(&mut game, 0.5, 0.017);
    assert!(!game.pace.is_slow());

    play(&mut game, 1.0, 0.1);
    play(&mut game, 3.0, 0.1);
    assert!(game.pace.is_slow());
    // The words stay for two good seconds, and go with the third.
    play(&mut game, 1.9, TICK);
    assert!(game.pace.is_slow());
    play(&mut game, 2.0, TICK);
    assert!(!game.pace.is_slow());

    // A level that starts takes them away.
    play(&mut game, 4.0, 0.1);
    assert!(game.pace.is_slow());
    game.command(Command::Press(Button::Reset));
    assert!(!game.pace.is_slow());
}

/// "At the limit", and the edges of both numbers.
#[test]
fn the_words_do_not_come_and_go() {
    let after = |ticks: &[u32]| {
        let mut pace = Pace::default();
        ticks
            .iter()
            .map(|ticks| {
                pace.count(1.0, *ticks);
                pace.is_slow()
            })
            .collect::<Vec<_>>()
    };
    let turns: Vec<u32> = (0..20).map(|i| if i % 2 == 0 { 53 } else { 58 }).collect();
    assert!(!after(&turns).contains(&true));
    assert_eq!(
        after(&[53, 53, 57, 57, 57]),
        [false, true, true, true, false]
    );
    assert_eq!(after(&[54, 54, 54]), [false; 3]);
    // Between the numbers, what is shown stays.
    assert!(after(&[0, 0, 56, 56, 56, 56])[5]);
    assert!(after(&[0, 0, 57, 57, 56, 57, 57])[6]);
}

/// Time in a pause, in the menu and in the help does not count.
#[test]
fn only_running_play_counts() {
    let mut game = game(Level::sandbox());
    for command in [Command::Pause, Command::Help, Command::Leave] {
        game.command(command);
        play(&mut game, 10.0, 0.5);
        assert!(!game.pace.is_slow(), "{command:?}");
        game.command(command);
        play(&mut game, 0.5, TICK);
        assert!(!game.pace.is_slow(), "{command:?}");
    }
    play(&mut game, 4.0, 0.1);
    assert!(game.pace.is_slow());
    game.command(Command::Pause);
    play(&mut game, 10.0, TICK);
    assert!(game.pace.is_slow(), "a pause says nothing about the speed");
}

/// "Beside a long message": both are complete at both sizes, in both colourways, and nothing else
/// has changed.
#[test]
fn the_words_have_a_place_of_their_own() {
    let longest = "Too many commands wait already. Too many commands wait already.";
    assert!(fits(longest));
    for window in [
        [1280, 400],
        [1280, 720],
        [1920, 1080],
        [2560, 1440],
        [3440, 1440],
    ] {
        let mut game = game(Level::sandbox());
        let (size, _) = game.camera.fit(window);
        game.refuse(longest, None);
        let paint = |game: &mut Game| {
            let mut to = Image::new(size[0], size[1]);
            game.paint(&mut to);
            to
        };
        let without = paint(&mut game);
        for _ in 0..2 {
            game.pace.count(1.0, 0);
        }
        let with = paint(&mut game);
        let seen = Seen(&with, &game.library);
        assert_eq!(seen.message(), longest, "{window:?}");
        assert_eq!(seen.sign(), Sign::Refused);
        assert_eq!(seen.slow(), SLOW, "{window:?}");
        assert_eq!(Seen(&without, &game.library).slow(), "");
        // All that differs is their slip: letters and a frame in ink, and paper.
        let changed = with.px.iter().zip(&without.px).enumerate();
        let changed: Vec<_> = changed.filter(|(_, (a, b))| a != b).collect();
        let right = |i: usize| i % size[0] > size[0] / 2;
        assert!(changed.len() > 1000 && changed.iter().all(|(i, _)| right(*i)));
        let mut colours_used: Vec<u8> = changed.iter().map(|(_, (a, _))| **a).collect();
        colours_used.sort_unstable();
        colours_used.dedup();
        let [strip::DARK, paper] = colours_used[..] else {
            panic!("{colours_used:?}");
        };
        for colourway in 0..game.library.colourways() {
            let colours = game.library.colours(colourway, 0, 0.0);
            let light = |n: u8| palette::luminance(colours[usize::from(n)]) + 0.05;
            assert!(light(paper) / light(strip::DARK) >= 4.5, "{colourway}");
        }
    }
}

/// "Same result": the hashes and the recording do not know how long a picture took.
#[test]
fn slow_play_has_the_same_result() {
    let session = |seconds: f64| {
        let mut game = game(Level::sandbox());
        let mut hashes = vec![];
        let mut shown = false;
        while game.sim.tick() < 600 {
            // Every action waits for a tick that both sessions begin a picture with.
            if game.sim.tick().is_multiple_of(90) {
                game.act(Action::Spawn);
            }
            game.update(seconds, Held::default());
            shown |= game.pace.is_slow();
            if game.sim.tick().is_multiple_of(3) {
                hashes.push(game.sim.hash());
            }
        }
        (hashes, game.recording.to_text().unwrap(), shown)
    };
    let full = session(TICK);
    let slow = session(0.1);
    assert!(!full.2 && slow.2);
    assert!(full.0 == slow.0 && full.1 == slow.1);
}

/// The controls page explains the words.
#[test]
fn the_controls_page_explains_the_words() {
    let mut game = game(Level::sandbox());
    game.command(Command::Help);
    let lines = game.help_lines().join(" ");
    let text = "Running slow: this computer cannot keep up, so time in the level passes more \
                slowly. The result stays the same.";
    assert!(lines.contains(text), "{lines}");
    for window in [[1280, 400], [1920, 1080], [3440, 1440]] {
        let (size, _) = game.camera.fit(window);
        let page = game.help_page(size.map(|v| v as i32));
        assert!(page.is_inside(size.map(|v| v as i32)), "{window:?}");
    }
}

// ── No sound device ─────────────────────────────────────────────────────

/// The message waits for another one, and comes once.
#[test]
fn a_missing_device_waits_for_another_message() {
    let mut game = game(Level::sandbox());
    game.say(Sign::None, "First.");
    game.no_sound_device();
    play(&mut game, 4.5, TICK);
    assert_eq!(game.message(), Some("First."));
    play(&mut game, 1.0, TICK);
    assert_eq!(game.message(), Some(NO_DEVICE));
    assert!(fits(NO_DEVICE));
    // It stops nothing.
    let tick = game.sim.tick();
    run(&mut game, 10);
    assert_eq!(game.sim.tick(), tick + 10);
    play(&mut game, 6.0, TICK);
    game.no_sound_device();
    game.command(Command::Press(Button::Reset));
    play(&mut game, 6.0, TICK);
    assert_eq!(game.message(), None);
}

/// "Options" and "Device is there": the words stand beside the sound, and every setting changes
/// and is saved.
#[test]
fn the_options_name_a_missing_device() {
    let place = folder("no-device-settings");
    let mut game = game(Level::sandbox());
    let (store, _) = Store::open(Some(place.join("settings.json")));
    game.keep_settings(store, false);
    game.open_menu_at_start();
    let read = |game: &mut Game| {
        let picture = picture(game);
        let menu = game.menu.as_ref().unwrap();
        let size = SIZE.map(|v| v as i32);
        let [x, y] = menu.middle(Entry::Set(Setting::Sound), size);
        // `middle` is 61 pixels from the border of the page, and the values stand at 140.
        Seen(&picture, &game.library).line("hud.typeface", [x + 79, y - 5], 26)
    };
    for _ in 0..2 {
        game.command(Command::Arrow([0, 1]));
    }
    game.command(Command::Use);
    assert_eq!(read(&mut game), "On");
    game.no_sound_device();
    game.update(TICK, Held::default());
    assert_eq!(read(&mut game), "On   No sound device found");
    for setting in Setting::ALL {
        let before = game.settings().clone();
        game.change(setting, -1);
        assert_ne!(game.settings(), &before, "{setting:?}");
    }
    assert_eq!(read(&mut game), "Off  No sound device found");
    let saved = fs::read_to_string(place.join("settings.json")).unwrap();
    for name in [
        "sound",
        "music",
        "effects",
        "full_screen",
        "moving_colours",
        "colours",
    ] {
        assert!(saved.contains(&format!("\"{name}\"")), "{name}: {saved}");
    }
    fs::remove_dir_all(place).unwrap();
}
