//! `level-view`, and the parts of `sandbox-level`, `input-replay`, `walker-skills` and
//! `asset-presentation` that need a running game. They use the packed library, so build it first.

use super::*;
use crate::camera::STRIP;
use crate::library::{BUILD_COMMAND, Place};
use crate::painter::Painter;
use crate::scenery;
use crate::strip::tests::Seen;
use sim::Material::{Earth, Rock};
use sim::lattice;

const TICK: f64 = 1.0 / 60.0;
const SIZE: [usize; 2] = [1720, 720];

fn library(walkers: Option<&str>) -> Library {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/build");
    Library::open(&folder, walkers).unwrap_or_else(|e| panic!("{e}"))
}

/// A folder of its own for each test. Only saving creates it.
fn folder(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("tumblekin-game-{name}-{}", std::process::id()))
}

fn with(library: Library, level: Level) -> Game {
    let mut game = Game::new(library, level, folder("unused"));
    game.camera.fit([3440, 1440]);
    if game.level.name != "sandbox" {
        game.camera.at = [0, 352]; // the ground of the other levels is low
    }
    game
}

fn game(level: Level) -> Game {
    with(library(None), level)
}

fn run(game: &mut Game, ticks: u32) {
    assert!(!game.paused, "it would never end");
    let end = game.sim.tick() + ticks;
    while game.sim.tick() < end {
        game.update(TICK, Held::default());
    }
}

fn picture(game: &mut Game) -> Image {
    let mut picture = Image::new(SIZE[0], SIZE[1]);
    game.paint(&mut picture);
    picture
}

/// Points at a pixel of the level that is in view.
fn point(game: &mut Game, pixel: [i32; 2]) {
    let at = game.camera.at;
    let place = [pixel[0] - at[0], pixel[1] - at[1]];
    assert!(game.camera.level_pixel(place).is_some(), "not in view");
    game.point(Some(place));
}

fn point_at(game: &mut Game, at: Vector) {
    let pixel = game.camera.pixel(at);
    point(game, pixel);
}

fn click(game: &mut Game) {
    game.click(SIZE.map(|v| v as i32));
}

fn click_button(game: &mut Game, button: Button) {
    game.point(Some(button.place(SIZE.map(|v| v as i32))));
    click(game);
}

/// Flat ground with a walker, and walls at both ends.
fn meadow() -> Level {
    let mut level = Level::empty("meadow", 1024, 512);
    level.ground = vec![
        (0..1024, 0..64, Earth),
        (0..1024, 0..8, Rock),
        (0..8, 64..300, Rock),
        (392..400, 64..300, Rock),
    ];
    level.walkers = vec![Vector::new(100.0, 64.0)];
    level.hatch = Some(Vector::new(60.0, 74.0));
    level.catapult = Some((300, 72));
    level
}

// ── The picture does not affect the simulation ──────────────────────────

/// "Same action, different camera", "Another walker set", "Different colourway" and "Different
/// cycle speeds": four games get the same commands at the same places for 3,600 ticks.
#[test]
fn presentation_does_not_affect_the_simulation() {
    let mut games = [
        game(Level::sandbox()),
        game(Level::sandbox()),
        with(library(Some("newts")), Level::sandbox()),
        game(Level::sandbox()),
    ];
    games[1].camera.fit([2560, 1440]);
    games[1].camera.at = [500, 300];
    games[2].set_colourway(1);
    games[3].set_cycling(false);
    for tick in 0..3600 {
        for game in &mut games {
            let press = |game: &mut Game, button| game.command(Command::Press(button));
            match tick {
                0..600 if tick % 20 == 0 => press(game, Button::Spawn),
                600 => press(game, Button::Remove),
                601..660 => point(game, [820, 610 + tick - 601]),
                700 => press(game, Button::Pour),
                701..760 => point(game, [1200, 500]),
                800 => press(game, Button::Crate),
                801 => {
                    point(game, [1180, 560]);
                    game.command(Command::Use);
                }
                900 => press(game, Button::Dig),
                901 => {
                    game.command(Command::Choose { back: true });
                    game.command(Command::Use);
                }
                _ if tick % 300 == 0 => press(game, Button::Fire),
                _ => {}
            }
            let using = (601..660).contains(&tick) || (701..760).contains(&tick);
            let held = Held {
                using,
                ..Held::default()
            };
            game.update(TICK, held);
        }
        let hashes = games.each_ref().map(|g| g.sim.hash());
        assert_eq!(hashes, [hashes[0]; 4], "tick {tick}");
        assert_eq!(games[0].sim.tick(), tick as u32 + 1);
    }
    let kinds = |a: &Action| std::mem::discriminant(a);
    let used: Vec<Action> = games[0].recording.play().flatten().collect();
    for action in [
        Action::Spawn,
        Action::Fire,
        Action::Pour { x: 0, y: 0 },
        Action::Carve {
            x: 0,
            y: 0,
            radius: 0,
        },
    ] {
        assert!(used.iter().any(|a| kinds(a) == kinds(&action)));
    }
    assert_eq!(games[0].recording, games[1].recording);
}

/// "Another walker set": only the walkers look different.
#[test]
fn only_the_walkers_look_different() {
    let mut games = [None, Some("newts")].map(|set| with(library(set), Level::sandbox()));
    let pictures = games.each_mut().map(|game| {
        for _ in 0..5 {
            game.command(Command::Press(Button::Spawn));
            run(game, 20);
        }
        run(game, 100);
        game.camera.at = [0, 0];
        picture(game)
    });
    let game = &games[0];
    let walkers: Vec<[i32; 2]> = game
        .sim
        .walkers()
        .iter()
        .map(|w| game.camera.pixel(game.sim.walker_pose(w).translation))
        .collect();
    let mut different = 0;
    for (i, (a, b)) in pictures[0].px.iter().zip(&pictures[1].px).enumerate() {
        if a != b {
            different += 1;
            let (x, y) = ((i % SIZE[0]) as i32, (i / SIZE[0]) as i32);
            let near = |w: &[i32; 2]| (x - w[0]).abs() <= 24 && (y - w[1]).abs() <= 24;
            assert!(walkers.iter().any(near), "{x}, {y}");
        }
    }
    assert!(different > 100);
}

/// "Scroll across the level": the strip keeps every pixel while the view changes.
#[test]
fn strip_stays_while_the_camera_moves() {
    let mut game = game(Level::sandbox());
    let mut pictures = [[0, 0], [328, 352], [328, 0], [0, 352], [100, 50]].map(|at| {
        game.camera.at = at;
        picture(&mut game)
    });
    let above = SIZE[0] * (SIZE[1] - STRIP as usize);
    let views = pictures.each_mut().map(|p| p.px.split_off(above));
    for strip in &views {
        assert!(*strip == views[0]);
    }
    for (i, view) in pictures.iter().enumerate() {
        assert!(pictures[..i].iter().all(|other| other.px != view.px));
    }
}

// ── The catapult and the moving colours ─────────────────────────────────

/// "Fire" and "Paused while it rises": the frame follows the simulated angle, and rest, winding,
/// loaded and released differ.
#[test]
fn catapult_shows_its_state() {
    let mut game = game(meadow());
    game.set_cycling(false);
    let frames = game.library.sprite("catapult.arm").frames.len();
    let last = (frames - 1) as f32;
    assert!(game.sim.catapult().unwrap().is_ready());
    let loaded = (picture(&mut game), game.colours());
    game.command(Command::Press(Button::Fire));
    let (mut highest, mut wound) = (0.0_f32, vec![]);
    let (mut released, mut rest) = (None, None);
    for _ in 0..400 {
        run(&mut game, 1);
        let (raised, tension) = (
            game.sim.catapult_angle(),
            game.sim.catapult().unwrap().tension(),
        );
        // The arm turns by 0.85 radians.
        let frame = game.library.sprite("catapult.arm").at_value(raised) as f32;
        assert!((frame / last - raised.clamp(0.0, 1.0)).abs() * 0.85 < 0.03);
        highest = highest.max(raised);
        if raised > 0.99 && released.is_none() {
            assert_eq!(tension, 0.0);
            released = Some((picture(&mut game), game.colours()));
        }
        if released.is_some() && raised < 0.01 && tension == 0.0 && rest.is_none() {
            rest = Some((picture(&mut game), game.colours()));
        }
        if (0.4..0.6).contains(&tension) && wound.is_empty() {
            wound.push((picture(&mut game), game.colours()));
        }
    }
    assert!(highest > 0.99);
    assert!(game.sim.catapult().unwrap().is_ready());
    let poses = [
        loaded,
        released.expect("released"),
        rest.expect("at rest"),
        wound.pop().expect("half wound"),
    ];
    // Only the catapult counts: the walker stays on the left.
    let shape = |(p, _): &(Image, Vec<Colour>)| p.crop(420, 280, 380, 270).px;
    for (i, pose) in poses.iter().enumerate() {
        for other in &poses[..i] {
            assert!(shape(pose) != shape(other), "two poses look the same");
        }
    }
    // The lamps are dark after the shot and light up with the tension.
    assert!(poses[0].1 != poses[1].1 && poses[1].1 == poses[2].1 && poses[3].1 != poses[1].1);
}

/// "Catapult tension" and "Reduced motion": colours that time moves stop with cycling, and those
/// of the lamps wait with the simulation.
#[test]
fn colours_follow_their_own_clocks() {
    let mut game = game(meadow());
    game.command(Command::Press(Button::Fire));
    while !(0.4..0.6).contains(&game.sim.catapult().unwrap().tension()) || game.sim.tick() < 60 {
        run(&mut game, 1);
    }
    game.command(Command::Pause);
    let hash = game.sim.hash();
    let half = game.colours();
    let mut moved = vec![false; 256];
    for _ in 0..300 {
        game.update(TICK, Held::default());
        for (n, colour) in game.colours().iter().enumerate() {
            moved[n] |= *colour != half[n];
        }
    }
    assert_eq!(game.sim.hash(), hash);
    game.command(Command::Cycling);
    let still = game.colours();
    for _ in 0..300 {
        game.update(TICK, Held::default());
        assert!(game.colours() == still);
    }
    // The still picture is the one that the palette names, whenever cycling was turned off.
    let named = |tension| {
        let ns = u64::from(game.library.still_ms) * 1_000_000;
        game.library.colours(0, ns, tension)
    };
    assert!(still == named(game.sim.catapult().unwrap().tension()));
    let by_tension: Vec<usize> = (0..256)
        .filter(|n| named(0.0)[*n] != named(1.0)[*n])
        .collect();
    assert!(!by_tension.is_empty() && moved.iter().any(|m| *m));
    assert!(by_tension.iter().all(|n| !moved[*n]));
}

// ── Time ────────────────────────────────────────────────────────────────

/// "Pause", "Single step", "Use while paused" and "Reset".
#[test]
fn time_controls() {
    let mut game = game(meadow());
    let first = game.sim.hash();
    run(&mut game, 60);
    game.command(Command::Pause);
    let (hash, before) = (game.sim.hash(), picture(&mut game));
    for _ in 0..600 {
        game.update(TICK, Held::default());
    }
    assert_eq!(game.sim.hash(), hash);
    assert!(picture(&mut game).px == before.px);

    game.command(Command::Press(Button::Spawn));
    game.update(TICK, Held::default());
    assert_eq!((game.sim.walkers().len(), game.sim.tick()), (1, 60));
    game.command(Command::Press(Button::Step));
    game.update(TICK, Held::default());
    assert_eq!((game.sim.walkers().len(), game.sim.tick()), (2, 61));
    assert!(game.is_paused());

    game.command(Command::Pause);
    run(&mut game, 30);
    game.command(Command::Press(Button::Step));
    assert_eq!(game.sim.tick(), 91, "a step needs a pause");
    game.command(Command::Press(Button::Reset));
    assert_eq!((game.sim.hash(), game.sim.tick()), (first, 0));
}

// ── Commands ────────────────────────────────────────────────────────────

/// Every command with the mouse. `shell` tests the same with keys.
#[test]
fn every_command_with_the_mouse() {
    let mut game = game(meadow());
    run(&mut game, 5); // the walker touches the ground
    let replays = folder("mouse");
    game.replays.clone_from(&replays);
    let walker = |game: &Game, i: usize| {
        let walker = &game.sim.walkers()[i];
        (walker.state, game.sim.walker_pose(walker).translation)
    };
    for (button, skill) in [
        (Button::Block, State::Block),
        (Button::Dig, State::Dig { worked: 0 }),
    ] {
        click_button(&mut game, button);
        let at = walker(&game, 0).1;
        point_at(&mut game, at);
        assert_eq!(game.target(), Some(0));
        click(&mut game);
        run(&mut game, 1);
        let now = walker(&game, 0).0;
        assert_eq!(
            std::mem::discriminant(&now),
            std::mem::discriminant(&skill),
            "{button:?}: {:?}",
            game.message()
        );
        if button == Button::Block {
            click(&mut game);
            run(&mut game, 1);
            assert_eq!(walker(&game, 0).0, State::Walk, "a second click releases");
        }
    }
    click_button(&mut game, Button::Spawn);
    run(&mut game, 60);
    assert_eq!(game.sim.walkers().len(), 2);
    click_button(&mut game, Button::Bridge);
    let at = walker(&game, 1).1;
    point_at(&mut game, at);
    click(&mut game);
    run(&mut game, 1);
    assert!(matches!(walker(&game, 1).0, State::Bridge { .. }));

    for density in [0.3, 3.0] {
        click_button(&mut game, Button::Crate);
        point_at(&mut game, Vector::new(180.0, 200.0));
        click(&mut game);
        run(&mut game, 60);
        assert_eq!(game.sim.crates().last().unwrap().density, density);
    }
    click_button(&mut game, Button::Pour);
    point_at(&mut game, Vector::new(200.0, 150.0));
    click(&mut game);
    run(&mut game, 1);
    assert!(!game.sim.liquid().positions().is_empty());
    click_button(&mut game, Button::Remove);
    point_at(&mut game, Vector::new(350.0, 60.0));
    click(&mut game);
    run(&mut game, 1);
    assert!(!game.sim.terrain().solid(350, 60));
    click_button(&mut game, Button::Fire);
    run(&mut game, 1);
    assert!(!game.sim.catapult().unwrap().is_ready());

    click_button(&mut game, Button::Pause);
    let tick = game.sim.tick();
    click_button(&mut game, Button::Step);
    game.update(1.0, Held::default());
    assert_eq!(game.sim.tick(), tick + 1);
    click_button(&mut game, Button::Resume);
    run(&mut game, 1);
    click_button(&mut game, Button::Save);
    assert_eq!(game.message(), Some("Saved: session-0001.replay"));
    click_button(&mut game, Button::Open);
    // The recording's level is one of the test, so the game does not know it.
    assert_eq!(
        game.message(),
        Some("This replay is for a level that this game does not have.")
    );
    click_button(&mut game, Button::Reset);
    assert_eq!(game.sim.tick(), 0);
    fs::remove_dir_all(replays).unwrap();
}

/// A held tool goes on, but not while the pointer is on the strip.
#[test]
fn held_tools() {
    let mut game = game(meadow());
    let held = Held {
        using: true,
        ..Held::default()
    };
    game.command(Command::Press(Button::Pour));
    point_at(&mut game, Vector::new(200.0, 150.0));
    for _ in 0..60 {
        game.update(TICK, held);
    }
    let count = |game: &Game| game.recording.play().flatten().count();
    let used = count(&game);
    assert!((14..=16).contains(&used), "{used}");
    // The mouse does the same when it went down in the level.
    let drag = Held {
        dragging: true,
        ..Held::default()
    };
    click(&mut game);
    for _ in 0..60 {
        game.update(TICK, drag);
    }
    let dragged = count(&game) - used;
    assert!((14..=16).contains(&dragged), "{dragged}");
    let used = used + dragged;
    game.point(Some([600, 700]));
    for _ in 0..60 {
        game.update(TICK, held);
    }
    assert_eq!(count(&game), used);
}

/// "Drag from the strip": a press that began on a button never acts in the level, until the
/// mouse goes down there.
#[test]
fn drag_from_the_strip_does_nothing_in_the_level() {
    let mut game = game(meadow());
    let drag = Held {
        dragging: true,
        ..Held::default()
    };
    let cells = |game: &Game| {
        let cells = game.sim.terrain().cells().iter();
        cells.filter(|c| **c != sim::Material::Empty).count()
    };
    let whole = cells(&game);
    click_button(&mut game, Button::Remove);
    for x in 0..60 {
        point_at(&mut game, Vector::new(200.0 + x as f32, 60.0));
        game.update(TICK, drag);
    }
    assert_eq!(cells(&game), whole);
    game.update(TICK, Held::default());
    click(&mut game);
    game.update(TICK, drag);
    assert!(cells(&game) < whole);
}

/// "Help is open": the game waits, a click on the page does nothing, and one beside it closes
/// the page and does nothing else, also on a button.
#[test]
fn help_waits_and_takes_the_clicks() {
    let mut game = game(meadow());
    game.command(Command::Press(Button::Remove));
    let size = SIZE.map(|v| v as i32);
    let ground = Vector::new(20.0, 50.0);
    let (hash, tick) = (game.sim.hash(), game.sim.tick());
    let wait = |game: &mut Game| {
        for _ in 0..60 {
            game.update(TICK, Held::default());
        }
    };
    for outside in [None, Some(Button::Spawn)] {
        game.command(Command::Help);
        wait(&mut game);
        game.point(Some([size[0] / 2, (size[1] - STRIP) / 2]));
        click(&mut game);
        assert!(game.help);
        wait(&mut game);
        match outside {
            Some(button) => click_button(&mut game, button),
            None => {
                point_at(&mut game, ground);
                click(&mut game);
            }
        }
        assert!(!game.help && game.waiting.is_empty());
        assert_eq!((game.sim.tick(), game.sim.hash()), (tick, hash));
    }
    assert!(!game.is_paused());
    run(&mut game, 1);
    // A pause of the player's own stays. A key that plays closes the page and does its work.
    game.command(Command::Pause);
    game.command(Command::Help);
    game.command(Command::Help);
    assert!(game.is_paused());
    game.command(Command::Pause);
    game.command(Command::Help);
    game.command(Command::Press(Button::Spawn));
    assert!(!game.help);
    run(&mut game, 1);
    assert_eq!(game.sim.walkers().len(), 2);
}

/// "Small window": what the strip says can be read in the picture, at the sizes of common
/// screens and of windows on half of them.
#[test]
fn strip_can_be_read_at_every_size() {
    for window in [
        [3440, 1440],
        [1920, 1080],
        [1720, 1440],
        [1280, 1440],
        [1280, 400],
        [960, 1080],
    ] {
        let mut game = game(meadow());
        let (size, _) = game.camera.fit(window);
        let shown = |game: &mut Game| {
            let mut picture = Image::new(size[0], size[1]);
            game.paint(&mut picture);
            picture
        };
        for _ in 0..=MAX_WALKERS {
            game.command(Command::Press(Button::Spawn));
        }
        run(&mut game, 1);
        let picture = shown(&mut game);
        let seen = Seen(&picture, &game.library);
        assert_eq!(seen.message(), "Spawn: 100 walkers are the limit.");
        assert_eq!(seen.sign(), Sign::Limit);
        assert_eq!(seen.counts(), ["100", "000", "000"], "{window:?}");
        assert_eq!(seen.button(Button::Spawn), (Look::Unavailable, true));
        assert_eq!(seen.button(Button::Open), (Look::Idle, false));

        game.refuse(
            "This replay is for a level that this game does not have.",
            None,
        );
        let picture = shown(&mut game);
        let seen = Seen(&picture, &game.library);
        assert_eq!(Some(&*seen.message()), game.message(), "{window:?}");
        assert_eq!(seen.sign(), Sign::Refused);

        game.message = None;
        let picture = shown(&mut game);
        let seen = Seen(&picture, &game.library);
        assert_eq!(seen.message(), "F1 shows all keys.");
        assert_eq!(seen.sign(), Sign::None);
        // Every button can be clicked where it is shown.
        let size = size.map(|v| v as i32);
        for button in Button::ALL {
            assert_eq!(Button::at(button.place(size), size), Some(button));
        }
    }
}

/// "Fire" and "Skill selection": the buttons show what can be used and what is selected.
#[test]
fn buttons_show_the_state() {
    let mut game = game(meadow());
    let look = |game: &mut Game, button| {
        let picture = picture(game);
        Seen(&picture, &game.library).button(button).0
    };
    assert_eq!(look(&mut game, Button::Fire), Look::Idle);
    assert_eq!(look(&mut game, Button::Resume), Look::Unavailable);
    game.command(Command::Press(Button::Fire));
    run(&mut game, 1);
    assert_eq!(look(&mut game, Button::Fire), Look::Unavailable);
    while !game.sim.catapult().unwrap().is_ready() {
        run(&mut game, 1);
    }
    assert_eq!(look(&mut game, Button::Fire), Look::Idle);
    for tool in [Button::Dig, Button::Pour] {
        assert_eq!(look(&mut game, tool), Look::Idle);
        game.command(Command::Press(tool));
        assert_eq!(look(&mut game, tool), Look::Selected);
    }
    assert_eq!(look(&mut game, Button::Dig), Look::Idle);
    game.command(Command::Pause);
    assert_eq!(look(&mut game, Button::Pause), Look::Unavailable);
    assert_eq!(look(&mut game, Button::Resume), Look::Idle);
}

/// "A walker is lost": each count stands on its own plate.
#[test]
fn counts_stand_on_their_plates() {
    let mut level = meadow();
    level.exit = Some(Vector::new(150.0, 64.0));
    // Two walk into the exit, one falls to its death, and three stay on a high ledge.
    level.ground.push((220..260, 64..300, Rock));
    level.ground.push((220..223, 300..320, Rock));
    level.ground.push((257..260, 300..320, Rock));
    level.walkers = [(120.0, 64.0), (130.0, 64.0), (350.0, 300.0)]
        .into_iter()
        .chain([(230.0, 300.0), (240.0, 300.0), (250.0, 300.0)])
        .map(|(x, y)| Vector::new(x, y))
        .collect();
    level.catapult = None;
    let mut game = game(level);
    run(&mut game, 200);
    let picture = picture(&mut game);
    let counts = Seen(&picture, &game.library).counts();
    assert_eq!(counts, ["003", "002", "001"]);
}

/// The cursor, a refused place, crates and liquid are in the picture.
#[test]
fn level_shows_what_the_player_does() {
    let mut game = game(meadow());
    let place = [600, 200];
    game.point(Some(place));
    for (tool, cursor) in [
        (None, "cursor.pointer"),
        (Some(Button::Dig), "cursor.assign"),
        (Some(Button::Crate), "cursor.place"),
    ] {
        game.tool = tool;
        let picture = picture(&mut game);
        let seen = Seen(&picture, &game.library);
        assert!(seen.sprite(cursor, 0, place), "{cursor}");
    }

    // A crate and water, each against the same moment without it.
    let changed = |game: &mut Game, before: &Image, at: Vector, reach: i32| {
        let after = picture(game);
        let at = game.camera.pixel(at);
        let [x, y] = [0, 1].map(|i| at[i] - game.camera.at[i] - reach);
        let side = 2 * reach as usize;
        let (a, b) = (before.crop(x, y, side, side), after.crop(x, y, side, side));
        a.px.iter().zip(&b.px).filter(|(a, b)| a != b).count()
    };
    game.set_cycling(false);
    let free = Vector::new(180.0, 180.0);
    point_at(&mut game, free);
    click(&mut game);
    game.point(None);
    let before = picture(&mut game);
    run(&mut game, 1);
    let crate_pixels = changed(&mut game, &before, free, 14);
    assert!(crate_pixels > 300, "{crate_pixels}");

    game.command(Command::Press(Button::Pour));
    let free = Vector::new(120.0, 180.0);
    point_at(&mut game, free);
    click(&mut game);
    game.point(None);
    let before = picture(&mut game);
    run(&mut game, 1);
    let water = changed(&mut game, &before, free, 14);
    assert!(water > 60, "{water}");

    // The sign stays for a second at the refused place.
    game.command(Command::Press(Button::Crate));
    let ground = Vector::new(200.0, 30.0);
    point_at(&mut game, ground);
    click(&mut game);
    game.point(None);
    run(&mut game, 1);
    let at = game.camera.pixel(ground);
    let at = [0, 1].map(|i| at[i] - game.camera.at[i]);
    let signed = |game: &mut Game| {
        let picture = picture(game);
        Seen(&picture, &game.library).sprite("hud.refused", 0, at)
    };
    assert!(signed(&mut game));
    run(&mut game, 65);
    assert!(!signed(&mut game) && game.message().is_some());
}

/// The pointer that rests at an edge scrolls the level.
#[test]
fn pointer_at_the_edge_scrolls() {
    let mut game = game(Level::sandbox());
    game.camera.at = [0, 0];
    game.point(Some([SIZE[0] as i32 - 1, SIZE[1] as i32 - STRIP - 1]));
    run(&mut game, 60);
    assert_eq!(game.camera.at, [328, 352]);
}

/// "Overlapping walkers": the marker stands over the walker that receives the skill.
#[test]
fn highlighted_walker_receives_the_skill() {
    let mut level = meadow();
    level.walkers = [100.0, 102.0, 105.0].map(|x| Vector::new(x, 64.0)).to_vec();
    let mut game = game(level);
    game.command(Command::Press(Button::Block));
    run(&mut game, 5); // the walkers touch the ground
    let feet = |i: usize| game.sim.walkers()[i].feet.x;
    for (aim, nearest) in [(feet(0) - 2.0, 0), (feet(1) + 0.4, 1), (feet(2) + 3.0, 2)] {
        point_at(&mut game, Vector::new(aim, 69.0));
        assert_eq!(game.target(), Some(nearest));
        let marked = picture(&mut game);
        game.tool = None;
        let unmarked = picture(&mut game);
        game.tool = Some(Button::Block);
        // The marker's pixels lie above the walker's head. The cursor is lower.
        let above = game.camera.pixel(Vector::new(0.0, 76.0))[1] - game.camera.at[1];
        let row = |p: &Image| p.crop(0, above - 12, 400, 12).px;
        let (a, b) = (row(&marked), row(&unmarked));
        let columns: Vec<usize> = (0..a.len())
            .filter(|i| a[*i] != b[*i])
            .map(|i| i % 400)
            .collect();
        let middle = columns.iter().sum::<usize>() as f32 / columns.len() as f32;
        let expected = game.sim.walkers()[nearest as usize].feet.x * SCALE as f32;
        let expected = expected - game.camera.at[0] as f32;
        assert!((middle - expected).abs() < 2.0, "{middle}, {expected}");
    }
    click(&mut game);
    run(&mut game, 1);
    let blocks = |w: &sim::Walker| w.state == State::Block;
    let blocking: Vec<bool> = game.sim.walkers().iter().map(blocks).collect();
    assert_eq!(blocking, [false, false, true], "{:?}", game.message());
}

/// Every refusal has a text that the panel shows completely, and a sign beside it. "Walker
/// limit", "Refused assignment" and "Below the surface" look different without colour.
#[test]
fn refusals_are_told() {
    let mut game = game(meadow());
    let actions = [
        Action::Spawn,
        Action::Fire,
        Action::Pour { x: 1, y: 1 },
        Action::Carve {
            x: 1,
            y: 1,
            radius: 6,
        },
        Action::Crate {
            kind: CrateKind::Light,
            x: 1,
            y: 1,
        },
        Action::Release { walker: 0 },
    ];
    let assign = [Skill::Dig, Skill::Bridge, Skill::Block];
    let assign = assign.map(|skill| Action::Assign { walker: 0, skill });
    for action in actions.into_iter().chain(assign) {
        for refusal in [
            Refusal::WalkerLimit,
            Refusal::CrateLimit,
            Refusal::LiquidLimit,
            Refusal::NotFree,
            Refusal::NothingToRemove,
            Refusal::NotReady,
            Refusal::NoSuchWalker,
            Refusal::NotOnGround,
            Refusal::NotPossible,
        ] {
            game.explain(action, refusal);
            let message = game.message.as_ref().unwrap();
            assert!(strip::tests::fits(&message.text), "{}", message.text);
            assert_ne!(message.sign, Sign::None);
        }
    }
    game.message = None;
    let quiet = picture(&mut game);
    for _ in 0..=MAX_WALKERS {
        game.command(Command::Press(Button::Spawn));
    }
    run(&mut game, 1);
    assert_eq!(game.sim.walkers().len(), MAX_WALKERS);
    assert_eq!(game.message(), Some("Spawn: 100 walkers are the limit."));
    let top = SIZE[1] as i32 - STRIP;
    let strip = |p: &Image| p.crop(300, top, 1420, STRIP as usize).px;
    assert!(strip(&picture(&mut game)) != strip(&quiet));
    // The message goes, and the control still shows the limit.
    for _ in 0..(MESSAGE / TICK) as usize + 2 {
        game.update(TICK, Held::default());
    }
    assert_eq!(game.message(), None);
    assert!(strip(&picture(&mut game)) != strip(&quiet));

    // A place in the level shows the sign too.
    game.command(Command::Press(Button::Crate));
    point_at(&mut game, Vector::new(200.0, 30.0));
    click(&mut game);
    run(&mut game, 1);
    assert_eq!(game.message(), Some("Crate: this place is not free."));
    assert_eq!(game.sim.crates().len(), 0);
    assert_eq!(
        game.message.as_ref().unwrap().at,
        Some(Vector::new(200.0, 30.0))
    );
}

/// "Hatch is not free" and "Crate that falls below the arm": the player learns both.
#[test]
fn hatch_and_broken_crates_are_told() {
    let mut game = game(meadow());
    game.command(Command::Press(Button::Crate));
    point_at(&mut game, Vector::new(60.0, 84.0));
    click(&mut game);
    run(&mut game, 1);
    game.command(Command::Press(Button::Spawn));
    run(&mut game, 1);
    assert_eq!(game.message(), Some("Spawn: the hatch is not free."));
    assert_eq!(game.sim.walkers().len(), 1);

    point_at(&mut game, Vector::new(240.0, 260.0));
    click(&mut game);
    run(&mut game, 30);
    game.command(Command::Press(Button::Fire));
    for _ in 0..600 {
        run(&mut game, 1);
        if game.sim.crates().len() == 1 {
            break;
        }
    }
    assert_eq!(game.message(), Some("The catapult's arm broke a crate."));
    // Its pieces fly apart, fade and are gone.
    let mut wide = vec![];
    while let [pieces] = &game.pieces[..] {
        let at = game.camera.pixel(pieces.of.pose.translation);
        let [x, y] = [0, 1].map(|i| at[i] - game.camera.at[i]);
        let with = picture(&mut game).crop(x - 80, y - 80, 160, 160);
        let pieces = std::mem::take(&mut game.pieces);
        let without = picture(&mut game).crop(x - 80, y - 80, 160, 160);
        game.pieces = pieces;
        let differs = |i: &usize| with.px[*i] != without.px[*i];
        let columns: Vec<usize> = (0..160 * 160).filter(differs).map(|i| i % 160).collect();
        let span = columns.iter().max().zip(columns.iter().min());
        wide.push((columns.len(), span.map_or(0, |(most, least)| most - least)));
        run(&mut game, 1);
    }
    assert_eq!(wide.len(), PIECES as usize);
    assert!(wide[0].0 > 300, "{wide:?}");
    assert!(wide[20].1 > wide[0].1 + 20, "{wide:?}");
    assert!(wide[44].0 < wide[20].0 / 4, "{wide:?}");
}

// ── Replays ─────────────────────────────────────────────────────────────

/// Saving, playing, stopping and going on. A session with a stopped replay in it plays again.
#[test]
fn replays() {
    let mut game = game(Level::sandbox());
    let replays = folder("replays");
    game.replays.clone_from(&replays);
    game.command(Command::Press(Button::Open));
    assert_eq!(game.message(), Some("There is no saved replay."));
    let mut hashes = vec![];
    for tick in 0..200 {
        if tick % 40 == 0 {
            game.command(Command::Press(Button::Spawn));
        }
        if tick == 90 {
            game.command(Command::Press(Button::Fire));
        }
        run(&mut game, 1);
        hashes.push(game.sim.hash());
    }
    game.command(Command::Press(Button::Save));
    let path = replays.join("session-0001.replay");
    game.command(Command::Press(Button::Open));
    for hash in &hashes {
        assert!(game.playback.is_some());
        run(&mut game, 1);
        assert_eq!(game.sim.hash(), *hash);
    }
    assert!(game.is_paused() && game.playback.is_none());
    assert_eq!(game.message(), Some("The replay has ended."));

    // The player can stop it and go on from there.
    game.open(&path);
    run(&mut game, 100);
    game.command(Command::Press(Button::Spawn));
    assert_eq!(game.message(), Some("A replay is playing. Esc stops it."));
    assert_eq!(game.sim.hash(), hashes[99]);
    game.command(Command::Leave);
    game.command(Command::Press(Button::Spawn));
    run(&mut game, 1);
    let walkers = game.sim.walkers().len();
    assert_eq!(walkers, 4, "three from the replay and the new one");
    let end = game.sim.hash();
    game.command(Command::Press(Button::Save));
    game.open(&replays.join("session-0002.replay"));
    run(&mut game, 101);
    assert_eq!(game.sim.hash(), end);

    // Unsuitable files leave the game as it is.
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, &text[..text.len() / 2]).unwrap();
    game.open(&path);
    assert_eq!(game.message(), Some("This replay is damaged."));
    game.open(&replays.join("missing"));
    assert_eq!(game.message(), Some("entity not found."));
    assert_eq!(game.sim.hash(), end);
    game.command(Command::Pause);
    run(&mut game, 1);

    // "Save fails": the folder's place is taken by a file.
    game.replays = path;
    game.command(Command::Press(Button::Save));
    let message = game.message.as_ref().unwrap();
    assert!(message.text.starts_with("Not saved: "), "{}", message.text);
    assert!(message.sign == Sign::Refused && strip::tests::fits(&message.text));
    run(&mut game, 1);
    fs::remove_dir_all(replays).unwrap();
}

/// "Opening keeps the session" and "The session cannot be saved".
#[test]
fn opening_a_replay_saves_the_session_first() {
    let mut game = game(Level::sandbox());
    let replays = folder("keep");
    game.replays.clone_from(&replays);
    let files = || fs::read_dir(&replays).unwrap().count();
    let spawn = |game: &mut Game| {
        game.command(Command::Press(Button::Spawn));
        run(game, 30);
    };
    spawn(&mut game);
    game.command(Command::Press(Button::Save));
    let first = game.recording.clone();
    // Nothing new since: the file is not written twice.
    run(&mut game, 30);
    game.command(Command::Press(Button::Open));
    assert_eq!((files(), game.message()), (1, None));
    assert_eq!(game.playback.as_ref(), Some(&first));
    // Also not when one replay follows another.
    game.command(Command::Press(Button::Open));
    assert_eq!(files(), 1);

    game.command(Command::Leave);
    spawn(&mut game);
    let second = game.recording.clone();
    game.command(Command::Press(Button::Open));
    assert_eq!(
        game.message(),
        Some("Your session was saved: session-0002.replay")
    );
    let kept = replay_file::load(&replays.join("session-0002.replay"));
    assert_eq!(kept.unwrap(), second);
    assert_eq!(game.playback.as_ref(), Some(&first), "not the new file");

    // An unsuitable file changes nothing, so nothing is saved.
    game.command(Command::Leave);
    spawn(&mut game);
    game.open(&replays.join("missing"));
    assert_eq!(files(), 2);

    // The folder's place is taken by a file, so the session cannot be saved.
    let hash = game.sim.hash();
    game.replays = replays.join("session-0001.replay");
    game.open(&replays.join("session-0002.replay"));
    let message = game.message.as_ref().unwrap();
    assert!(message.text.starts_with("Not opened, session not saved: "));
    assert!(message.sign == Sign::Refused && strip::tests::fits(&message.text));
    assert!(game.playback.is_none());
    assert_eq!(game.sim.hash(), hash);
    fs::remove_dir_all(replays).unwrap();
}

/// "Different build": it is refused with its reason, and the session goes on. F9 plays the
/// newest file, whatever its name. A replay starts with its own seed.
#[test]
fn which_replays_are_played() {
    let mut game = game(Level::sandbox());
    let replays = folder("which");
    fs::create_dir(&replays).unwrap();
    game.replays.clone_from(&replays);
    let write = |name: &str, seed: u64, build: Option<&str>, age: u64| {
        let mut recording = Recording::new(&Level::sandbox(), seed);
        if let Some(build) = build {
            recording.build = build.into();
        }
        recording.note(&[Action::Spawn]);
        recording.note(&[]);
        let path = replays.join(name);
        replay_file::save(&recording, &path).unwrap();
        let time = SystemTime::now() - std::time::Duration::from_secs(age);
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(time).unwrap();
        path
    };
    write("session-0001.replay", 7, None, 10);
    write("session-0002.replay", 1, None, 200);
    write("session-0003.replay", 2, None, 100);
    game.command(Command::Press(Button::Open));
    assert_eq!(game.playback.as_ref().map(|p| p.seed), Some(7));
    assert_eq!(game.recording.seed, 7);
    run(&mut game, 1);
    let mut same = Simulation::new(&Level::sandbox(), 7, THREADS);
    same.step(&[Action::Spawn]);
    assert_eq!(game.sim.hash(), same.hash());

    game.command(Command::Press(Button::Reset));
    run(&mut game, 5);
    let hash = game.sim.hash();
    let other = write("other.replay", 0, Some("another build"), 0);
    for by_key in [false, true] {
        if by_key {
            game.command(Command::Press(Button::Open));
        } else {
            game.open(&other);
        }
        assert_eq!(
            game.message(),
            Some("This replay belongs to another build of the game.")
        );
        assert!(game.playback.is_none());
        assert_eq!(game.sim.hash(), hash);
    }
    fs::remove_dir_all(replays).unwrap();
}

// ── Scenery ─────────────────────────────────────────────────────────────

/// Removes the ground that carries a piece, cell by cell, through a tool that a test needs and
/// the player does not have: circles of radius 0.
fn dig_below(game: &mut Game, piece: usize, cells: usize) {
    let carriers = game.scenery.carriers[piece].clone();
    for (x, y) in carriers.into_iter().take(cells) {
        game.act(Action::Carve { x, y, radius: 0 });
    }
    run(game, 1);
}

fn pieces(game: &Game, asset: &str) -> Vec<usize> {
    let places = game.scenery.places.iter().enumerate();
    places
        .filter(|(_, p)| p.asset == asset)
        .map(|(i, _)| i)
        .collect()
}

/// "Lantern post undermined": it goes, stays away, and is back after a reset. The state equals
/// that of a simulation without any scenery.
#[test]
fn lantern_post_undermined() {
    let mut game = game(Level::sandbox());
    game.set_cycling(false);
    game.camera.at = [0, 200];
    let post = pieces(&game, "scenery.lantern-post")[0];
    let carriers = game.scenery.carriers[post].len();
    let whole = picture(&mut game);
    dig_below(&mut game, post, carriers / 2 + 1);
    assert!(game.scenery.fallen[post]);
    assert_eq!(game.scenery.fallen.iter().filter(|f| **f).count(), 1);
    let gone = picture(&mut game);
    // The post's top is far above the hole.
    let place = &game.scenery.places[post];
    let [x, y] = [0, 1].map(|i| (place.at[i] * SCALE as f32) as i32 - game.camera.at[i]);
    let top = |p: &Image| p.crop(x - 10, y - 60, 20, 40).px;
    assert!(top(&whole) != top(&gone));
    game.scenery.places[post].asset = "scenery.fern".into();
    game.camera.at[0] += 1;
    picture(&mut game); // so that the picture is made anew
    game.camera.at[0] -= 1;
    assert!(
        top(&picture(&mut game)) == top(&gone),
        "nothing is drawn there"
    );

    let mut plain = Simulation::new(&Level::sandbox(), 0, THREADS);
    for actions in game.recording.play() {
        plain.step(&actions);
    }
    assert_eq!(plain.hash(), game.sim.hash());
    run(&mut game, 60);
    assert!(game.scenery.fallen[post]);
    game.command(Command::Press(Button::Reset));
    assert!(!game.scenery.fallen[post]);
    assert!(picture(&mut game).crop(0, 0, 1720, 660).px == whole.crop(0, 0, 1720, 660).px);
}

/// "Ground partly dug": exactly half of the cells that carry a cottage are gone, and it stays.
/// One more, and it goes.
#[test]
fn cottage_on_half_of_its_ground() {
    let mut game = game(Level::sandbox());
    let cottage = pieces(&game, "scenery.cottage")[0];
    // An even number of cells, so that half of them is exact.
    let cells = &mut game.scenery.carriers[cottage];
    cells.truncate(cells.len() / 2 * 2);
    let half = cells.len() / 2;
    assert!(half > 5);
    dig_below(&mut game, cottage, half);
    assert!(!game.scenery.fallen[cottage]);
    dig_below(&mut game, cottage, half + 1);
    assert!(game.scenery.fallen[cottage]);
}

/// A hanging lantern and a boat afloat have no ground that carries them, so they stay when all
/// ground is dug away. Every other piece of this scene goes.
#[test]
fn only_what_stands_on_ground_goes() {
    let library = library(None);
    let mut level = Level::empty("pond", 300, 200);
    level.ground = vec![
        (0..300, 0..4, Rock),
        (0..100, 4..60, Earth),
        (200..300, 4..60, Earth),
        (0..100, 120..130, Earth),
    ];
    level.liquid = lattice(Vector::new(100.0, 4.0), 50, 25);
    let mut sim = Simulation::new(&level, 0, 1);
    let place = |asset: &str, x: f32, height: f32| Place {
        asset: asset.into(),
        frame: 0,
        at: [x, 200.0 - height],
        mirror: false,
        front: false,
    };
    let places = [
        place("scenery.lantern-hanging", 50.0, 120.0),
        place("scenery.boat", 150.0, 52.0),
        place("scenery.lantern-post", 40.0, 60.0),
        place("scenery.boat", 250.0, 60.0),
    ];
    let mut scenery = Scenery::new(&library, &places, sim.terrain());
    for x in (0..300).step_by(3) {
        for y in [57, 62, 125] {
            sim.step(&[Action::Carve { x, y, radius: 6 }]);
        }
    }
    scenery.update(sim.terrain());
    assert_eq!(scenery.fallen, [false, false, true, true]);
}

/// Every piece of the sandbox that a player would expect to stand has ground below it.
#[test]
fn scenery_of_the_sandbox_stands() {
    let game = game(Level::sandbox());
    for (place, cells) in game.scenery.places.iter().zip(&game.scenery.carriers) {
        let hangs = ["canopy", "branch", "lantern-hanging"];
        let hangs = hangs.iter().any(|name| place.asset.ends_with(name));
        assert_eq!(cells.is_empty(), hangs, "{place:?}");
    }
    // The wheels of the catapult stand on the ground too, and sink only into the grass.
    let hinge = game.sim.catapult().unwrap().pivot();
    let base = &game.library.sprite("catapult.base").frames[0];
    let place = Place {
        asset: "catapult.base".into(),
        frame: 0,
        at: [hinge.x, 512.0 - hinge.y + 8.0],
        mirror: false,
        front: false,
    };
    let terrain = game.sim.terrain();
    let cells = scenery::carriers(base, &place, terrain);
    assert!(cells.len() >= 20);
    for (x, y) in cells {
        assert_eq!(y, hinge.y as i32 - 8);
        assert!(terrain.solid(x, y) && !terrain.solid(x, y + 2), "{x}");
    }
}

// ── The end of a walker ─────────────────────────────────────────────────

/// "Picture of a loss ends": 75 ticks, then a fade, then nothing. The lost count rises at once.
fn loss_ends(level: &Level, asset: &str, most: u32) {
    let mut game = game(level.clone());
    game.set_cycling(false);
    // The same moment of a level without the walker shows what stands behind it.
    let mut bare = level.clone();
    bare.walkers.clear();
    let mut without = with(library(None), bare);
    without.set_cycling(false);
    while game.sim.lost() == 0 {
        assert!(game.sim.tick() < most, "nothing was lost");
        run(&mut game, 1);
    }
    assert_eq!(game.sim.walkers().len(), 0);
    assert_eq!(game.ghosts.len(), 1);
    assert_eq!(game.ghosts[0].asset, asset);
    let lost_at = game.sim.tick();
    let at = game.camera.pixel(game.ghosts[0].at);
    // The painter alone, so that liquid that the walker moved does not count.
    let shown = |game: &mut Game| {
        let mut with_ghost = Image::new(SIZE[0], SIZE[1] - STRIP as usize);
        let mut without = Image::new(SIZE[0], SIZE[1] - STRIP as usize);
        for (to, ghosts) in [(&mut with_ghost, &game.ghosts[..]), (&mut without, &[])] {
            let view = View {
                sim: &game.sim,
                run: game.run,
                camera: game.camera.at,
                scenery: &[],
                fallen: &[],
                ghosts,
                pieces: &[],
            };
            game.painter.paint(to, &game.library, &view);
        }
        let changed = with_ghost.px.iter().zip(&without.px).enumerate();
        let changed: Vec<usize> = changed
            .filter(|(_, (a, b))| a != b)
            .map(|(i, _)| i)
            .collect();
        for i in &changed {
            let x = (i % SIZE[0]) as i32 + game.camera.at[0] - at[0];
            let y = (i / SIZE[0]) as i32 + game.camera.at[1] - at[1];
            assert!(x.abs() <= 40 && y.abs() <= 40, "it moved away");
        }
        changed.len()
    };
    let mut last = 0;
    for age in 0..75 {
        assert_eq!(game.sim.tick(), lost_at + age);
        last = shown(&mut game);
        assert!(last > 60, "{asset} at {age}: {last}");
        run(&mut game, 1);
    }
    let mut counts = vec![last];
    for _ in 0..FADE {
        counts.push(shown(&mut game));
        run(&mut game, 1);
    }
    assert!(counts.is_sorted_by(|a, b| a >= b), "{counts:?}");
    assert!(counts[FADE as usize / 2] < last * 3 / 4, "{counts:?}");
    assert!(counts[FADE as usize] < last / 5, "{counts:?}");
    assert_eq!(shown(&mut game), 0);
    assert!(game.ghosts.is_empty());
    assert_eq!(game.sim.lost(), 1);
}

#[test]
fn picture_of_a_hard_landing_ends() {
    let mut level = meadow();
    level.catapult = None;
    level.walkers = vec![Vector::new(200.0, 280.0)];
    loss_ends(&level, "walker.impact", 300);
}

#[test]
fn picture_of_a_loss_in_water_ends() {
    let mut level = meadow();
    level.catapult = None;
    level.ground.push((100..108, 64..160, Rock));
    level.ground.push((200..208, 64..160, Rock));
    level.liquid = lattice(Vector::new(108.0, 64.0), 46, 40);
    // A ceiling below the surface keeps the walker under water.
    level.ground.push((122..186, 90..100, Rock));
    let in_ceiling = |p: &Vector| (121.0..187.0).contains(&p.x) && (89.0..101.0).contains(&p.y);
    level.liquid.retain(|p| !in_ceiling(p));
    level.walkers = vec![Vector::new(150.0, 79.0)];
    loss_ends(&level, "walker.lost-in-water", 900);
}

/// "Change of walker state": the picture's anchor moves with the simulated outline when a thrown
/// walker lands, gets up and walks, and when one steps over an edge.
#[test]
fn outline_does_not_jump() {
    let mut level = Level::sandbox();
    level.walkers = (0..6)
        .map(|i| Vector::new(300.0 + 15.0 * i as f32, 230.0))
        .collect();
    let mut game = game(level);
    let mut before: Vec<(u32, bool, Vector, [i32; 2])> = vec![];
    let mut changes = 0;
    for tick in 0..2400 {
        if tick % 400 == 0 {
            game.command(Command::Press(Button::Fire));
        }
        run(&mut game, 1);
        let now: Vec<_> = game
            .sim
            .walkers()
            .iter()
            .map(|w| {
                let body = matches!(w.state, State::Body { .. });
                let middle = game.sim.walker_pose(w).translation;
                // Standing art has its pivot at the feet, that of a body in the middle.
                let feet = game.camera.pixel(w.feet);
                let drawn = if body {
                    game.camera.pixel(middle)
                } else {
                    [feet[0], feet[1] - 10]
                };
                (w.id, body, middle, drawn)
            })
            .collect();
        for (id, body, middle, drawn) in &now {
            let Some((_, was, from, at)) = before.iter().find(|(old, ..)| old == id) else {
                continue;
            };
            if was != body {
                changes += 1;
                let moved = [middle.x - from.x, from.y - middle.y].map(|v: f32| v.abs() * 2.0);
                for i in 0..2 {
                    let shift = (drawn[i] - at[i]).abs() as f32;
                    assert!(shift <= moved[i] + 1.0, "{shift} {moved:?}");
                }
            }
        }
        before = now;
    }
    assert!(changes >= 2, "{changes}");
}

// ── The word for the lost count ─────────────────────────────────────────

/// "Readable at real size" and "A walker is lost": the word is complete at a count of 100 and of
/// 9,999 in both colourways, touches nothing, and only the number changes.
#[test]
fn stopped_stands_above_the_number() {
    let library = library(None);
    let paint = |lost: u32| {
        let mut to = Image::new(1720, STRIP as usize);
        let strip = Strip {
            counts: [0, 0, lost],
            look: &|_| Look::Idle,
            sign: Sign::None,
            text: "",
        };
        strip::draw(&mut to, &library, &strip);
        to
    };
    let font = library.sprite("hud.typeface");
    let (left, top) = (10 + 2 * 88 + 30, 27 - 14);
    let mut word = vec![];
    for (i, letter) in "Stopped".chars().enumerate() {
        let art = font.letter(letter).unwrap();
        for (j, _) in art.px.iter().enumerate().filter(|(_, n)| **n != 0) {
            let x = left + i as i32 * font.cell()[0] + (j % art.w) as i32;
            word.push((x, top + (j / art.w) as i32));
        }
    }
    assert!(word.len() > 60);
    for lost in [0, 1, 100, 9999] {
        let strip = paint(lost);
        let text = strip.get(word[0].0, word[0].1);
        for (x, y) in &word {
            assert_eq!(strip.get(*x, *y), text, "covered at {lost}");
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let beside = (x + dx, y + dy);
                if word.contains(&beside) {
                    continue;
                }
                let n = strip.get(beside.0, beside.1);
                for colourway in 0..library.colourways() {
                    let colours = library.colours(colourway, 0, 0.0);
                    let [a, b] = [text, n].map(|n| palette::luminance(colours[usize::from(n)]));
                    assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5, "{beside:?}");
                }
            }
        }
    }
    // Between two counts only pixels below the word change.
    let (a, b) = (paint(7), paint(8));
    let changed =
        a.px.iter()
            .zip(&b.px)
            .enumerate()
            .filter(|(_, (a, b))| a != b);
    let changed: Vec<(i32, i32)> = changed
        .map(|(i, _)| ((i % 1720) as i32, (i / 1720) as i32))
        .collect();
    assert!(!changed.is_empty());
    let lowest = word.iter().map(|(_, y)| *y).max().unwrap();
    assert!(
        changed
            .iter()
            .all(|(x, y)| *y > lowest && (left..left + 50).contains(x))
    );
}

/// The message of a missing library names the command, and no game starts without a library.
#[test]
fn missing_library() {
    let error = Library::open(&folder("no-library"), None).err().unwrap();
    assert!(error.contains(BUILD_COMMAND), "{error}");
}

/// A painter that has followed the digging shows the same as one that paints everything anew.
#[test]
fn repainted_ground_equals_a_new_picture() {
    let mut game = game(Level::sandbox());
    for (i, x) in (100..900).step_by(37).enumerate() {
        game.act(Action::Carve {
            x,
            y: 214 - (i as i32 % 7) * 5,
            radius: 6,
        });
        run(&mut game, 1);
        picture(&mut game);
    }
    let followed = picture(&mut game);
    let fresh = Simulation::new(&Level::sandbox(), 0, THREADS);
    game.painter = Painter::new(&game.library, &fresh);
    assert!(picture(&mut game).px == followed.px);
}
