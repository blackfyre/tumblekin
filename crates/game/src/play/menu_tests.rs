//! `game-menu` and `player-settings` in a running game. They use the packed library, so build it
//! first. `start::tests` has what concerns the start of the program and the settings file.

use super::tests::*;
use super::*;
use crate::menu::{Entry, Page};
use crate::shell::tests::Desk;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use sim::Level;

const PICTURE: [i32; 2] = [SIZE[0] as i32, SIZE[1] as i32];

fn sandbox() -> Game {
    game(Level::sandbox())
}

/// A replay of some ticks in which nothing is done.
fn empty_replay(ticks: u32) -> Recording {
    let mut recording = Recording::new(&Level::sandbox(), 0);
    (0..ticks).for_each(|_| recording.note(&[]));
    recording
}

fn menu(game: &Game) -> &Menu {
    game.menu.as_ref().expect("the menu is open")
}

fn wait(game: &mut Game, frames: u32, held: Held) {
    for _ in 0..frames {
        game.update(TICK, held);
    }
}

fn idle(game: &mut Game, seconds: f64) {
    wait(game, (seconds / TICK).round() as u32, Held::default());
}

// ── Opening and closing ─────────────────────────────────────────────────

/// "First start", "Escape at the start" and "Play".
#[test]
fn the_level_waits_for_play() {
    let mut game = sandbox();
    game.open_menu_at_start();
    let hash = game.sim.hash();
    idle(&mut game, 60.0);
    game.command(Command::Leave);
    assert_eq!(menu(&game).chosen(), Entry::Play);
    assert_eq!((game.sim.tick(), game.sim.hash()), (0, hash));
    game.command(Command::Use);
    assert!(!game.has_menu());
    run(&mut game, 60);
    assert_eq!(game.sim.tick(), 60);
}

/// "Tool in hand", and the whole order of Escape.
#[test]
fn escape_opens_the_menu_last() {
    let mut game = sandbox();
    let press = |game: &mut Game| {
        idle(game, 0.5);
        game.command(Command::Leave);
    };
    game.command(Command::Press(Button::Pour));
    game.playback = Some(empty_replay(1000));
    game.command(Command::Help);
    press(&mut game);
    assert!(!game.help && game.playback.is_some());
    press(&mut game);
    assert!(game.playback.is_none() && game.tool.is_some());
    press(&mut game);
    assert!(game.tool.is_none() && !game.has_menu());
    press(&mut game);
    assert_eq!(menu(&game).chosen(), Entry::Return);
    game.command(Command::Arrow([0, 1]));
    game.command(Command::Arrow([0, 1]));
    game.command(Command::Use);
    assert_eq!(menu(&game).page(), Page::Levels);
    press(&mut game);
    assert_eq!(menu(&game).page(), Page::First);
    press(&mut game);
    assert!(!game.has_menu());
}

/// "During a replay".
#[test]
fn a_replay_goes_on_after_the_menu() {
    let mut game = sandbox();
    game.playback = Some(empty_replay(1000));
    run(&mut game, 30);
    click_button(&mut game, Button::Menu);
    assert!(game.has_menu());
    idle(&mut game, 1.0);
    assert_eq!(game.sim.tick(), 30);
    click_entry(&mut game, Entry::Return);
    run(&mut game, 1);
    assert!(game.sim.tick() == 31 && game.playback.is_some());
}

/// "Fast presses".
#[test]
fn the_menu_opens_at_most_three_times_in_a_second() {
    let mut game = sandbox();
    let mut openings = 0;
    for _ in 0..20 {
        let before = game.has_menu();
        game.command(Command::Leave);
        openings += u32::from(!before && game.has_menu());
        wait(&mut game, 3, Held::default());
    }
    assert!((2..=3).contains(&openings), "{openings}");
}

// ── What stands still ───────────────────────────────────────────────────

/// "Long stay" and "Paused before". The view does not scroll either.
#[test]
fn nothing_goes_on_under_the_menu() {
    let mut game = sandbox();
    run(&mut game, 20);
    let view = game.camera.at;
    game.command(Command::Leave);
    game.point(Some([PICTURE[0] - 1, PICTURE[1] / 2]));
    let hash = game.sim.hash();
    let held = Held {
        scroll: [1, 1],
        aim: [1, 1],
        fast: true,
        using: true,
        dragging: true,
    };
    wait(&mut game, 3600, held);
    assert_eq!((game.sim.tick(), game.sim.hash()), (20, hash));
    assert_eq!((game.camera.at, game.aim), (view, None));
    game.point(None);
    game.command(Command::Leave);
    idle(&mut game, 1.0);
    assert!((79..=81).contains(&game.sim.tick()), "{}", game.sim.tick());

    game.command(Command::Pause);
    game.command(Command::Leave);
    game.command(Command::Leave);
    assert!(!game.has_menu() && game.is_paused());
}

/// "Enter still held", and a mouse button that is still held.
#[test]
fn the_input_that_closes_the_menu_does_nothing_else() {
    let mut game = sandbox();
    let poured = |game: &Game| game.recording.play().flatten().count();
    let enter = Held {
        using: true,
        ..Held::default()
    };
    let mouse = Held {
        dragging: true,
        ..Held::default()
    };
    game.command(Command::Press(Button::Pour));
    game.point(Some([800, 100]));
    click_button(&mut game, Button::Menu);
    game.point(Some([800, 100]));
    assert_eq!(menu(&game).chosen(), Entry::Return);
    game.command(Command::Use);
    assert!(!game.has_menu());
    wait(&mut game, 120, enter);
    assert_eq!(poured(&game), 0);
    // After it was released, the key works again.
    wait(&mut game, 1, Held::default());
    wait(&mut game, 60, enter);
    assert!(poured(&game) > 5);

    wait(&mut game, 1, Held::default());
    let before = poured(&game);
    click_button(&mut game, Button::Menu);
    click_entry(&mut game, Entry::Return);
    game.point(Some([800, 100]));
    wait(&mut game, 120, mouse);
    assert_eq!(poured(&game), before);
}

/// "Key of a tool": every key that could act in the level does nothing.
#[test]
fn other_keys_do_nothing_in_the_menu() {
    let mut desk = Desk::new("menu-keys");
    desk.press(KeyCode::Escape);
    let hash = desk.game().sim.hash();
    for key in [
        KeyCode::Digit4,
        KeyCode::Space,
        KeyCode::Digit6,
        KeyCode::KeyR,
        KeyCode::KeyN,
        KeyCode::F5,
        KeyCode::F9,
        KeyCode::Tab,
        KeyCode::KeyW,
    ] {
        desk.press(key);
        assert!(desk.game().has_menu(), "{key:?}");
    }
    assert_eq!(desk.game().sim.hash(), hash);
    assert!(!desk.game().replays.exists());
    desk.press(KeyCode::Escape);
    desk.frames(30);
    let game = desk.game();
    assert!(!game.is_paused() && game.sim.walkers().is_empty());
    assert_eq!((game.tool, game.chosen, game.message()), (None, None, None));
    // Ctrl and Q quit here as well.
    desk.press(KeyCode::Escape);
    desk.hold(&[KeyCode::ControlLeft, KeyCode::KeyQ], 1);
    assert!(desk.0.should_exit().is_some());
}

/// "Same actions with and without the menu".
#[test]
fn the_menu_does_not_affect_the_simulation() {
    let mut games = [sandbox(), sandbox()];
    let mut openings = 0;
    for tick in 0..900 {
        for (i, game) in games.iter_mut().enumerate() {
            match tick {
                0 | 60 | 120 => game.command(Command::Press(Button::Spawn)),
                200 | 500 => game.command(Command::Press(Button::Fire)),
                300 => game.act(Action::Pour { x: 600, y: 240 }),
                _ => {}
            }
            if i == 1 && tick % 180 == 90 {
                openings += 1;
                game.command(Command::Leave);
                click_entry(game, Entry::Options);
                for setting in Setting::ALL {
                    game.change(setting, -1);
                }
                idle(game, 0.7);
                game.command(Command::Leave);
                game.command(Command::Leave);
                assert!(!game.has_menu());
            }
            run(game, 1);
        }
        assert_eq!(games[0].sim.hash(), games[1].sim.hash(), "tick {tick}");
    }
    assert_eq!(openings, 5);
    assert_ne!(games[0].settings, games[1].settings);
    let [a, b] = games.map(|game| game.recording.to_text().unwrap());
    assert!(a == b);
}

/// "Page at rest": 10 seconds with moving colours, a message and a pointer on the page.
#[test]
fn a_page_at_rest_does_not_change() {
    let mut game = sandbox();
    game.replays = folder("no-replays");
    game.command(Command::Leave);
    click_entry(&mut game, Entry::Newest);
    assert_eq!(game.message(), Some("There is no saved replay."));
    let page = |game: &mut Game| {
        let (picture, colours) = (picture(game), game.colours());
        let [x, y, w, h] = menu(game).page_area(PICTURE);
        let page = picture.crop(x, y, w as usize, h as usize).px;
        page.iter()
            .map(|n| colours[usize::from(*n)])
            .collect::<Vec<_>>()
    };
    let (first, colours) = (page(&mut game), game.colours());
    let mut moved = false;
    for _ in 0..600 {
        game.update(TICK, Held::default());
        moved |= game.colours() != colours;
        assert!(page(&mut game) == first);
    }
    assert!(moved, "the level's colours do move");
}

// ── Entries ─────────────────────────────────────────────────────────────

/// "Save fails" and "No replay". Saving and playing work from the menu too.
#[test]
fn replays_from_the_menu() {
    let mut game = sandbox();
    let replays = folder("menu-replays");
    game.replays.clone_from(&replays);
    game.command(Command::Press(Button::Spawn));
    run(&mut game, 30);
    game.command(Command::Leave);
    click_entry(&mut game, Entry::Newest);
    assert_eq!(game.message(), Some("There is no saved replay."));
    assert!(game.has_menu());

    fs::write(&replays, "a file in the folder's place").unwrap();
    click_entry(&mut game, Entry::Save);
    let message = game.message().unwrap();
    assert!(message.starts_with("Not saved: "), "{message}");
    assert!(game.has_menu());
    fs::remove_file(&replays).unwrap();

    click_entry(&mut game, Entry::Save);
    assert_eq!(game.message(), Some("Saved: session-0001.replay"));
    assert!(game.has_menu());
    click_entry(&mut game, Entry::Newest);
    assert!(!game.has_menu() && game.playback.is_some());
    assert_eq!(game.sim.tick(), 0);
    fs::remove_dir_all(replays).unwrap();
}

/// The help page shows where the files are, or that no folder is known. Then nothing is written.
#[test]
fn places_on_the_controls_page() {
    let mut game = sandbox();
    game.replays = "/home/player/replays".into();
    let settings = Some("/home/player/settings.json".into());
    game.keep_settings(Store::open(settings).0, false);
    let lines = game.help_lines();
    let known = [
        "Replays: /home/player/replays",
        "Settings: /home/player/settings.json",
    ];
    assert!(lines.ends_with(&known.map(String::from)));

    game.replays = PathBuf::new();
    game.keep_settings(Store::open(None).0, false);
    let lines = game.help_lines();
    let unknown = [
        "Replays: no folder is known",
        "Settings: no folder is known",
    ];
    assert!(lines.ends_with(&unknown.map(String::from)));
    game.command(Command::Save);
    let text = "Not saved: no folder for replays is known.";
    assert_eq!(game.message(), Some(text));
}

/// "Replay by key": the strip's message names the file.
#[test]
fn replay_by_key_during_play() {
    let mut desk = Desk::new("menu-f5");
    desk.press(KeyCode::F5);
    let game = desk.game();
    assert_eq!(game.message(), Some("Saved: session-0001.replay"));
    let picture = picture(game);
    let seen = crate::strip::tests::Seen(&picture, &game.library);
    assert_eq!(seen.message(), "Saved: session-0001.replay");
    fs::remove_dir_all(&game.replays).unwrap();
}

/// "Another level". It looks as it does after `--level`, with the hatch, the pool and the exit in
/// view.
#[test]
fn another_level() {
    let mut game = sandbox();
    game.command(Command::Press(Button::Spawn));
    run(&mut game, 30);
    game.camera.fit([1920, 1080]);
    game.camera.at = [900, 400];
    game.command(Command::Leave);
    game.menu.as_mut().unwrap().step(2, PICTURE);
    game.command(Command::Use);
    game.command(Command::Arrow([0, 1]));
    game.command(Command::Use);
    assert!(!game.has_menu());
    assert_eq!((game.sim.tick(), game.level.name), (0, "trial-swim"));
    assert!(game.sim.walkers().is_empty());
    let [hatch, exit] = [game.sim.hatch(), game.sim.exit()].map(Option::unwrap);
    for place in [hatch, exit, Vector::new(178.0, 308.0)] {
        let [x, y] = game.camera.pixel(place);
        let at = [x - game.camera.at[0], y - game.camera.at[1]];
        assert!(game.camera.level_pixel(at).is_some(), "{place}");
    }
    run(&mut game, 5);
    game.command(Command::Press(Button::Reset));
    assert_eq!((game.sim.tick(), game.level.name), (0, "trial-swim"));
}

/// The practice level comes first, and choosing the level that is open starts it again.
#[test]
fn levels_page() {
    let mut game = sandbox();
    game.command(Command::Press(Button::Spawn));
    run(&mut game, 30);
    game.command(Command::Leave);
    click_entry(&mut game, Entry::Levels);
    assert_eq!(menu(&game).chosen(), Entry::Level(0));
    game.command(Command::Arrow([0, 1]));
    assert_eq!(menu(&game).chosen(), Entry::Level(1));
    game.command(Command::Arrow([0, 1]));
    assert_eq!(menu(&game).chosen(), Entry::Level(2));
    game.command(Command::Arrow([0, 1]));
    assert_eq!(menu(&game).chosen(), Entry::Level(3));
    game.command(Command::Arrow([0, 1]));
    assert_eq!(menu(&game).chosen(), Entry::Back);
    click_entry(&mut game, Entry::Level(0));
    assert!(!game.has_menu());
    assert_eq!((game.sim.tick(), game.level.name), (0, "sandbox"));
    assert!(game.sim.walkers().is_empty());
    run(&mut game, 1);
}

/// "Back from the help", by key and by mouse.
#[test]
fn controls_lead_back_to_the_menu() {
    let mut game = sandbox();
    game.open_menu_at_start();
    for by_mouse in [false, true] {
        click_entry(&mut game, Entry::Controls);
        assert!(game.help);
        let page = picture(&mut game);
        // Keys of the menu and of the level do nothing behind the page.
        game.command(Command::Use);
        game.command(Command::Arrow([0, 1]));
        game.command(Command::Press(Button::Spawn));
        assert!(picture(&mut game) == page);
        if by_mouse {
            game.point(Some([2, 2]));
            click(&mut game);
        } else {
            game.command(Command::Leave);
        }
        assert!(!game.help);
        assert_eq!(menu(&game).chosen(), Entry::Controls);
        idle(&mut game, 1.0);
        assert_eq!(game.sim.tick(), 0);
    }
}

/// "Pointer at rest".
#[test]
fn the_pointer_chooses_only_when_it_moves() {
    let mut desk = Desk::new("menu-rest");
    desk.press(KeyCode::Escape);
    let place = |desk: &mut Desk, entry| menu(desk.game()).middle(entry, PICTURE);
    let at = place(&mut desk, Entry::Options);
    desk.game().point(Some(at));
    assert_eq!(menu(desk.game()).chosen(), Entry::Options);
    // Held for half a second, it is still one press.
    desk.hold(&[KeyCode::ArrowDown], 30);
    desk.frames(30);
    assert_eq!(menu(desk.game()).chosen(), Entry::Controls);
    desk.game().point(Some([at[0] + 1, at[1]]));
    assert_eq!(menu(desk.game()).chosen(), Entry::Options);
}

/// What the player does in the two tests below, with one device each.
trait Device {
    fn desk(&mut self) -> &mut Desk;
    fn open(&mut self);
    fn choose(&mut self, entry: Entry);
    /// Changes a setting once in each direction.
    fn both_ways(&mut self, setting: Setting);
}

struct Keys(Desk);
struct Mouse(Desk);

impl Device for Keys {
    fn desk(&mut self) -> &mut Desk {
        &mut self.0
    }

    fn open(&mut self) {
        self.0.press(KeyCode::Escape);
    }

    fn choose(&mut self, entry: Entry) {
        for _ in 0..20 {
            if menu(self.0.game()).chosen() == entry {
                return self.0.press(KeyCode::Enter);
            }
            self.0.press(KeyCode::ArrowDown);
        }
        panic!("{entry:?} cannot be reached");
    }

    fn both_ways(&mut self, setting: Setting) {
        while menu(self.0.game()).chosen() != Entry::Set(setting) {
            self.0.press(KeyCode::ArrowUp);
        }
        let first = self.0.game().settings.clone();
        self.0.press(KeyCode::ArrowLeft);
        assert_ne!(self.0.game().settings, first, "{setting:?}");
        self.0.press(KeyCode::ArrowRight);
        assert_eq!(self.0.game().settings, first, "{setting:?}");
    }
}

impl Mouse {
    /// The zoom of the desk's window is 2.
    fn click(&mut self, at: [i32; 2]) {
        self.0.click(2.0 * f64::from(at[0]), 2.0 * f64::from(at[1]));
    }
}

impl Device for Mouse {
    fn desk(&mut self) -> &mut Desk {
        &mut self.0
    }

    fn open(&mut self) {
        self.click(Button::Menu.place(PICTURE));
    }

    fn choose(&mut self, entry: Entry) {
        let at = menu(self.0.game()).middle(entry, PICTURE);
        self.click(at);
    }

    fn both_ways(&mut self, setting: Setting) {
        let first = self.0.game().settings.clone();
        let volume = [Setting::Music, Setting::Effects].contains(&setting);
        for louder in [false, true] {
            let menu = menu(self.0.game());
            let at = if volume {
                menu.volume(setting, louder, PICTURE)
            } else {
                menu.middle(Entry::Set(setting), PICTURE)
            };
            self.click(at);
            let changed = self.0.game().settings != first;
            assert_eq!(changed, !louder, "{setting:?}");
        }
    }
}

/// Everything that the menu offers, from the start of the game.
fn use_everything(device: &mut impl Device) {
    let desk = device.desk();
    desk.game().start(Level::sandbox());
    desk.game().open_menu_at_start();
    desk.frames(30);
    device.choose(Entry::Options);
    for setting in Setting::ALL {
        device.both_ways(setting);
    }
    device.choose(Entry::Back);
    device.choose(Entry::Controls);
    assert!(device.desk().game().help);
    device.desk().press(KeyCode::F1);
    device.choose(Entry::Levels);
    device.choose(Entry::Back);
    device.choose(Entry::Levels);
    assert_eq!(device.desk().game().sim.tick(), 0);
    device.choose(Entry::Level(0));
    device.desk().frames(30);
    assert!(device.desk().game().sim.tick() > 20);

    device.open();
    device.choose(Entry::Restart);
    let game = device.desk().game();
    assert!(!game.has_menu() && game.sim.tick() < 5);
    device.desk().frames(30);
    device.open();
    device.choose(Entry::Save);
    let message = device.desk().game().message().map(str::to_owned);
    assert_eq!(message.as_deref(), Some("Saved: session-0001.replay"));
    device.choose(Entry::Return);
    device.desk().frames(30);
    device.open();
    device.choose(Entry::Newest);
    assert!(device.desk().game().playback.is_some());
    device.desk().frames(10);
    device.desk().press(KeyCode::Escape); // stops the replay
    device.desk().frames(30);
    device.open();
    assert!(device.desk().0.should_exit().is_none());
    device.choose(Entry::Quit);
    assert!(device.desk().0.should_exit().is_some());
    let replays = device.desk().game().replays.clone();
    fs::remove_dir_all(replays).unwrap();
}

/// "Keyboard only".
#[test]
fn everything_by_keyboard_alone() {
    let mut keys = Keys(Desk::new("menu-keyboard"));
    use_everything(&mut keys);
    let world = keys.0.0.world_mut();
    let mouse = world.resource::<ButtonInput<bevy::input::mouse::MouseButton>>();
    assert_eq!(mouse.get_pressed().count(), 0);
}

/// "Mouse only". The help closes with a click beside it: see `controls_lead_back_to_the_menu`.
#[test]
fn everything_by_mouse_alone() {
    use_everything(&mut Mouse(Desk::new("menu-mouse")));
}

// ── Settings ────────────────────────────────────────────────────────────

/// "Changed by key": a key in play and one on the page are the same as the page itself.
#[test]
fn keys_and_page_change_the_same() {
    let mut desk = Desk::new("menu-same");
    desk.press(KeyCode::KeyM);
    desk.press(KeyCode::KeyC);
    let changed = desk.game().settings.clone();
    assert!(!changed.cycling && changed.colourway == 1);
    desk.press(KeyCode::Escape);
    click_entry(desk.game(), Entry::Options);
    for key in [KeyCode::KeyV, KeyCode::F11] {
        desk.press(key);
    }
    let now = desk.game().settings.clone();
    assert!(!now.sound && now.full_screen != changed.full_screen);
    assert_eq!(desk.game().message(), None, "the page shows the values");
    for setting in [
        Setting::Sound,
        Setting::Screen,
        Setting::Cycling,
        Setting::Colours,
    ] {
        click_entry(desk.game(), Entry::Set(setting));
    }
    let first = Settings {
        full_screen: changed.full_screen,
        ..Settings::default()
    };
    assert_eq!(desk.game().settings, first);
}

/// "Music back by key", also after a session that began without music.
#[test]
fn the_key_for_music_brings_it_back() {
    let mut game = sandbox();
    for _ in 0..6 {
        game.change(Setting::Music, -1);
    }
    for (volume, message) in [(0, "Music: off."), (4, "Music: 4.")] {
        game.command(Command::Music);
        assert_eq!(game.settings.music, volume);
        assert_eq!(game.message(), Some(message));
    }
    let (mut store, _) = Store::open(None);
    store.saved.music = Some(0);
    let mut game = sandbox();
    game.keep_settings(store, false);
    game.command(Command::Music);
    assert_eq!(game.settings.music, MAX_VOLUME);
}

/// The new volume of the effects is heard once, and nothing at an end of the scale. "Sound is
/// off" is decided by the volume: see `settings::tests::volumes` and `audio`.
#[test]
fn a_new_volume_of_the_effects_is_heard() {
    let mut game = sandbox();
    game.command(Command::Leave);
    click_entry(&mut game, Entry::Options);
    game.take_effects();
    let volume = |game: &mut Game, setting, louder| {
        let at = menu(game).volume(setting, louder, PICTURE);
        game.point(Some(at));
        click(game);
        game.take_effects()
    };
    assert_eq!(volume(&mut game, Setting::Effects, true), []);
    assert_eq!(volume(&mut game, Setting::Effects, false), [Effect::Skill]);
    assert_eq!(game.settings.effects, 9);
    assert_eq!(volume(&mut game, Setting::Music, false), []);
    game.command(Command::Sound);
    volume(&mut game, Setting::Effects, false);
    assert_eq!(game.settings.effects, 8);
    assert_eq!(game.settings.effects_volume(), None);
}
