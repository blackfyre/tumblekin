//! `game-status`: the pages through the systems of the window, with real threads and time.

use super::tests::{Desk, packed, sounds};
use super::*;
use crate::loading::tests::Copy;
use crate::menu::Entry;
use crate::play::PATIENCE;
use crate::play::tests::folder;
use crate::settings::Settings;
use crate::start::{self, Options, Places, Player};
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(10);

fn player(args: &[&str]) -> Player {
    let options = Options::parse(args.iter().map(Into::into)).expect("known options");
    let places = Places {
        replays: Some(folder("no-replays")),
        settings: None,
    };
    Player::new(options, places)
}

impl Desk {
    /// A window that loads the game from this folder.
    fn loading(
        folder: impl FnOnce() -> Result<PathBuf, String> + Send + Sync + 'static,
        less_motion: impl FnOnce() -> bool + Send + Sync + 'static,
        args: &[&str],
    ) -> Self {
        let mut desk = Self::empty();
        desk.0.init_asset::<Track>();
        let player = player(args);
        load(desk.0.world_mut(), move || {
            Loading::start(folder, less_motion, move |library, less_motion| {
                let mut game = start::game(library, player, less_motion);
                game.set_full_screen(false);
                game
            })
        });
        desk
    }

    /// A window whose files come when the sender says so.
    fn held(args: &[&str]) -> (Self, Sender<()>) {
        Self::held_asking(|| false, args)
    }

    /// The same, with a question about reduced motion.
    fn held_asking(
        less_motion: impl FnOnce() -> bool + Send + Sync + 'static,
        args: &[&str],
    ) -> (Self, Sender<()>) {
        let (go, wait) = channel();
        let wait = std::sync::Mutex::new(wait);
        let folder = move || {
            let _ = wait.lock().unwrap().recv();
            Ok(packed())
        };
        let mut desk = Self::loading(folder, less_motion, args);
        desk.frames(3);
        (desk, go)
    }

    fn plays(&self) -> bool {
        self.0.world().contains_resource::<Playing>()
    }

    fn problem(&self) -> Option<String> {
        match self.0.world().get_resource::<Waiting>() {
            Some(Waiting::Problem(detail)) => Some(detail.clone()),
            _ => None,
        }
    }

    fn step(&self) -> Option<Step> {
        match self.0.world().get_resource::<Waiting>() {
            Some(Waiting::Loading(loading)) => Some(loading.step()),
            _ => None,
        }
    }

    fn picture(&self) -> draw::Image {
        self.0.world().resource::<Frame>().picture.clone()
    }

    fn until(&mut self, what: &str, done: impl Fn(&mut Self) -> bool) {
        let since = Instant::now();
        while !done(self) {
            assert!(since.elapsed() < Duration::from_secs(60), "{what}");
            self.frames(1);
            thread::sleep(FRAME);
        }
    }

    /// The middle of the entry of a page, in screen pixels.
    fn quit_entry(&self, page: Page) -> [f64; 2] {
        let frame = self.0.world().resource::<Frame>();
        let size = [frame.picture.w as i32, frame.picture.h as i32];
        let mut all = (0..size[1]).flat_map(|y| (0..size[0]).map(move |x| [x, y]));
        let first = all.find(|at| page.is_quit(*at, size)).expect("an entry");
        first.map(|v| f64::from(v + 5) * f64::from(frame.zoom))
    }

    fn close(&mut self) {
        let world = self.0.world_mut();
        let window = world.query_filtered::<Entity, With<Window>>().single(world);
        world.despawn(window.unwrap());
        self.frames(1);
    }
}

fn shows(desk: &Desk, page: Page) -> bool {
    let shown = desk.picture();
    let mut own = draw::Image::new(shown.w, shown.h);
    let place = None;
    page.draw(&mut own, place);
    own == shown
}

/// The seconds that the loading page shows. The clock goes on between the drawing and this look, so
/// they can be any count from `least` to `most`, and nothing else.
fn count(desk: &Desk, step: Step, least: Duration, most: Duration) -> u64 {
    (least.as_secs()..=most.as_secs())
        .find(|seconds| {
            let seconds = *seconds;
            shows(desk, Page::Loading { step, seconds })
        })
        .unwrap_or_else(|| panic!("no page for {least:?} to {most:?}"))
}

// ── At the start ────────────────────────────────────────────────────────

/// "Slow disk", "Count goes on" and "Reduced motion": one sound file is held up until the
/// page shows 5 seconds.
#[test]
fn a_slow_file_shows_the_page_and_the_count_goes_on() {
    let copy = Copy::new("slow");
    let go = copy.hold("shared/sound/skill.wav");
    let from = copy.packed();
    let mut desk = Desk::loading(move || Ok(from), || true, &[]);
    // Loading begins with the first frame, between these two times.
    let earliest = Instant::now();
    desk.frames(1);
    let latest = Instant::now();
    loop {
        let least = latest.elapsed();
        assert!(least < Duration::from_secs(60), "the file is reached");
        desk.frames(1);
        let step = desk.step().expect("it loads");
        let seconds = count(&desk, step, least, earliest.elapsed());
        if step == Step::Sound && seconds >= 5 {
            break;
        }
        thread::sleep(FRAME);
    }
    thread::spawn(go);
    desk.until("the menu", Desk::plays_now);
    desk.frames(1);
    assert!(desk.game().has_menu());
    assert!(!desk.game().settings().cycling, "the answer has arrived");
}

impl Desk {
    fn plays_now(&mut self) -> bool {
        self.plays()
    }
}

/// "Slow desktop": the question about reduced motion never gets an answer.
#[test]
fn an_answer_that_never_comes_holds_nothing_up() {
    let never = || loop {
        thread::park();
    };
    let (mut desk, go) = Desk::held_asking(never, &[]);
    assert!(desk.step().is_some(), "the page is there at once");
    go.send(()).unwrap();
    desk.until("the menu", Desk::plays_now);
    assert!(desk.game().has_menu());
    assert_eq!(
        desk.game().settings(),
        &Settings {
            full_screen: false,
            ..Settings::default()
        }
    );
}

/// "Impatient player", also with keys that are still down when the game appears.
#[test]
fn keys_pressed_while_the_game_loads_do_nothing() {
    let (mut desk, go) = Desk::held(&[]);
    for _ in 0..5 {
        desk.press(KeyCode::Enter);
    }
    for key in [
        KeyCode::Escape,
        KeyCode::ArrowDown,
        KeyCode::KeyQ,
        KeyCode::KeyV,
    ] {
        desk.press(key);
    }
    desk.click(5.0, 5.0);
    assert!(desk.0.should_exit().is_none());
    // One goes down right before the end, and stays down.
    desk.strike(KeyCode::Enter);
    go.send(()).unwrap();
    desk.until("the menu", Desk::plays_now);
    desk.frames(5);
    let game = desk.game();
    let chosen = game.chosen_entry();
    assert_eq!((chosen, game.sim().tick()), (Some(Entry::Play), 0));
    assert!(game.settings().sound);
}

/// A key that stays down does not act in a level that starts without the menu.
#[test]
fn a_held_key_does_not_scroll_the_level() {
    let (mut desk, go) = Desk::held(&["--level", "sandbox"]);
    desk.strike(KeyCode::ArrowRight);
    go.send(()).unwrap();
    desk.until("the level", Desk::plays_now);
    desk.frames(1);
    let before = desk.game().camera.at;
    desk.frames(20);
    assert_eq!(desk.game().camera.at, before);
    desk.release(KeyCode::ArrowRight);
    desk.hold(&[KeyCode::ArrowRight], 20);
    assert_ne!(desk.game().camera.at, before);
}

/// "Quit", with the mouse, with the keyboard, and by closing the window.
#[test]
fn the_player_can_leave_while_the_game_loads() {
    let page = Page::Loading {
        step: Step::Art,
        seconds: 0,
    };
    let ways: [fn(&mut Desk, [f64; 2]); 3] = [
        |desk, at| desk.click(at[0], at[1]),
        |desk, _| desk.hold(&[KeyCode::ControlLeft, KeyCode::KeyQ], 1),
        |desk, _| desk.close(),
    ];
    for leave in ways {
        let (mut desk, _go) = Desk::held(&[]);
        let at = desk.quit_entry(page);
        assert!(desk.0.should_exit().is_none());
        leave(&mut desk, at);
        assert_eq!(desk.0.should_exit(), Some(AppExit::Success));
    }
}

// ── The problem page ────────────────────────────────────────────────────

/// "No packed files", "Library not built" and "Keyboard alone or mouse alone".
#[test]
fn a_problem_stays_until_the_player_leaves() {
    let ways: [fn(&mut Desk, [f64; 2]); 6] = [
        |desk, _| desk.press(KeyCode::Enter),
        |desk, _| desk.press(KeyCode::NumpadEnter),
        |desk, _| desk.press(KeyCode::Escape),
        |desk, _| desk.hold(&[KeyCode::ControlLeft, KeyCode::KeyQ], 1),
        |desk, at| desk.click(at[0], at[1]),
        |desk, _| desk.close(),
    ];
    for leave in ways {
        let missing = || Err("Run the build command.".into());
        let mut desk = Desk::loading(missing, || false, &["--level", "sandbox"]);
        desk.until("the page", |desk| desk.problem().is_some());
        let detail = desk.problem().unwrap();
        let page = Page::Problem(&detail);
        for key in [KeyCode::Space, KeyCode::KeyQ, KeyCode::ArrowDown] {
            desk.press(key);
        }
        desk.click(5.0, 5.0);
        desk.frames(60);
        assert!(desk.0.should_exit().is_none() && !desk.plays());
        let at = desk.quit_entry(page);
        leave(&mut desk, at);
        assert_eq!(desk.0.should_exit(), Some(AppExit::error()));
    }
}

/// "Damaged sound" and "Damaged file": the page is there, and no menu or level.
#[test]
fn a_damaged_file_shows_the_page() {
    for (name, file) in [
        ("wav", "lantern-falls/music.wav"),
        ("png", "shared/atlas-0.png"),
    ] {
        let copy = Copy::new(name);
        copy.cut(file);
        let from = copy.packed();
        let mut desk = Desk::loading(move || Ok(from), || false, &[]);
        desk.until("the page", |desk| desk.problem().is_some());
        let detail = desk.problem().unwrap();
        assert!(
            detail.starts_with(&format!("assets/build/{file}: ")),
            "{detail}"
        );
        assert!(shows(&desk, Page::Problem(&detail)));
        desk.frames(10);
        assert!(!desk.plays());
    }
}

// ── Later on ────────────────────────────────────────────────────────────

/// "Slow level", from the menu, and that nothing reaches the level that follows.
#[test]
fn a_slow_level_shows_the_page() {
    let mut desk = Desk::new("slow-level");
    desk.press(KeyCode::Digit4);
    desk.frames(30);
    assert!(PATIENCE <= Duration::from_millis(500), "{PATIENCE:?}");
    let go = desk.game().hold_up(PATIENCE);
    desk.press(KeyCode::Escape);
    for key in [KeyCode::ArrowDown, KeyCode::ArrowDown, KeyCode::Enter] {
        desk.press(key); // the page with the levels
    }
    // The level starts to load with this key, between these two times. It is still held up when
    // the page is there.
    let earliest = Instant::now();
    desk.strike(KeyCode::Enter);
    let latest = Instant::now();
    count(&desk, Step::Level, Duration::ZERO, earliest.elapsed());
    desk.release(KeyCode::Enter);
    let mut keys = [KeyCode::Space, KeyCode::Digit4, KeyCode::Escape]
        .into_iter()
        .cycle();
    let runs = desk.game().sim().tick();
    loop {
        let least = latest.elapsed();
        desk.press(keys.next().unwrap());
        assert!(desk.game().loading().is_some());
        assert_eq!(desk.game().sim().tick(), runs);
        if count(&desk, Step::Level, least, earliest.elapsed()) >= 3 {
            break;
        }
        thread::sleep(FRAME);
    }
    go.send(()).unwrap();
    // One of the keys goes down in the very frame in which the level appears.
    let since = Instant::now();
    while desk.game().loading().is_some() {
        assert!(since.elapsed() < Duration::from_secs(60), "the level");
        let key = keys.next().unwrap();
        desk.strike(key);
        if desk.game().loading().is_some() {
            desk.release(key);
        }
        thread::sleep(FRAME);
    }
    let game = desk.game();
    assert!(!game.has_menu() && !game.is_paused());
    assert!(game.sim().tick() <= 1 && game.sim().walkers().is_empty());
    desk.frames(10);
    assert!(desk.game().sim().tick() <= 11);
}

/// "Fast level", and that the time of a start is not made up.
#[test]
fn a_fast_level_shows_no_page() {
    let mut desk = Desk::new("fast-level");
    let go = desk.game().hold_up(Duration::from_secs(60));
    desk.frames(30);
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        go.send(())
    });
    desk.strike(KeyCode::KeyR);
    assert!(desk.game().loading().is_none());
    assert!(desk.game().sim().tick() <= 1);
    let picture = desk.picture();
    assert!(
        picture != {
            let mut page = draw::Image::new(picture.w, picture.h);
            level_page(0).draw(&mut page, None);
            page
        }
    );
    // The next picture lasted as long as the start.
    let tick = desk.game().sim().tick();
    desk.game().update(0.1, Held::default());
    assert_eq!(desk.game().sim().tick(), tick + 1);
}

/// Ctrl+Q and the entry also work on the page for a slow level.
#[test]
fn the_player_can_leave_while_a_level_loads() {
    for click in [true, false] {
        let mut desk = Desk::new("leave-level");
        let _held = desk.game().hold_up(Duration::from_millis(10));
        desk.press(KeyCode::KeyR);
        assert!(desk.game().loading().is_some());
        if click {
            let [x, y] = desk.quit_entry(level_page(0));
            desk.click(x, y);
        } else {
            desk.hold(&[KeyCode::ControlLeft, KeyCode::KeyQ], 1);
        }
        assert_eq!(desk.0.should_exit(), Some(AppExit::Success));
    }
}

// ── No sound device ─────────────────────────────────────────────────────

/// Bevy's output is missing in these tests, which looks like a missing device to the game.
fn without_device(name: &str, mute: bool) -> Desk {
    Desk::with(name, |app| {
        app.init_asset::<Track>();
        if mute {
            app.world_mut().resource_mut::<Playing>().0.mute();
        }
        audio::find_device(app);
        audio::start(app.world_mut(), sounds());
    })
}

const NO_DEVICE: &str = "No sound device was found. The game goes on without sound.";

/// "Start without a device" and "Options".
#[test]
fn a_missing_device_is_said_once() {
    let mut desk = without_device("no-device", false);
    desk.frames(2);
    assert_eq!(desk.game().message(), Some(NO_DEVICE));
    desk.frames(310);
    assert_eq!(desk.game().message(), None);
    for key in [KeyCode::KeyR, KeyCode::KeyV, KeyCode::KeyV] {
        desk.press(key);
        assert_ne!(desk.game().message(), Some(NO_DEVICE));
        desk.frames(310);
        assert_eq!(desk.game().message(), None);
    }
}

/// "Started with the sound off".
#[test]
fn a_missing_device_is_said_when_the_sound_is_on() {
    let mut desk = without_device("mute-device", true);
    desk.frames(400);
    assert_eq!(desk.game().message(), None);
    desk.press(KeyCode::KeyV);
    assert_eq!(desk.game().message(), Some(NO_DEVICE));
}

/// "Device is there", as far as a test without a device can tell: nobody has looked for one.
#[test]
fn nothing_is_said_with_a_device() {
    let mut desk = Desk::new("device");
    desk.frames(10);
    assert_eq!(desk.game().message(), None);
}
