//! `skill-supply` and `clear-all`, as far as they need a running game, and the strip of a level that
//! offers less.

use super::tests::*;
use super::*;
use crate::strip::Kind;
use crate::strip::tests::{Seen, Shown};
use sim::Material::{Earth, Rock};
use sim::{Item, Supply};

/// Flat ground with walls at both ends and three walkers, in a level that offers this.
fn offering(numbers: &[(Item, u8)]) -> Game {
    let mut level = Level::empty("field", 1024, 512);
    level.ground = vec![
        (0..1024, 0..64, Earth),
        (0..8, 64..300, Rock),
        (392..400, 64..300, Rock),
    ];
    level.walkers = [100.0, 160.0, 220.0].map(|x| Vector::new(x, 64.0)).to_vec();
    level.hatch = Some(Vector::new(60.0, 74.0));
    level.supply = Supply::only(numbers);
    let mut game = game(level);
    run(&mut game, 5); // the walkers touch the ground
    game
}

const SWIM: Item = Item::Skill(Skill::Swim);
const BLOCK: Item = Item::Skill(Skill::Block);

/// What the picture shows of a button.
fn shown(game: &mut Game, button: Button) -> Shown {
    let picture = picture(game);
    Seen(&picture, &game.library).button_of(&game.camera.strip, button)
}

/// The words above the strip in the picture.
fn words(game: &mut Game) -> String {
    let picture = picture(game);
    Seen(&picture, &game.library).message()
}

fn press(game: &mut Game, button: Button) {
    game.command(Command::Press(button));
}

/// Gives the selected skill to a walker, without waiting for the next tick.
fn give(game: &mut Game, walker: u32) {
    game.chosen = Some(walker);
    game.command(Command::Use);
}

/// Lets real time pass, in frames.
fn wait(game: &mut Game, seconds: f64) {
    for _ in 0..(seconds / TICK).round() as u32 {
        game.update(TICK, Held::default());
    }
}

/// "Not offered": no skill is selected, the game says why, and the strip has no such button.
#[test]
fn what_is_not_offered_has_no_button() {
    let mut game = offering(&[(SWIM, 3)]);
    press(&mut game, Button::Swim);
    for button in [Button::Dig, Button::Fire, Button::Spawn] {
        press(&mut game, button);
        let expected = format!("{button:?}: this level does not offer it.");
        assert_eq!(game.message(), Some(&*expected));
        assert_eq!(game.tool, Some(Button::Swim));
        assert!(game.waiting.is_empty());
    }
    let buttons: Vec<Button> = game.camera.strip.iter().collect();
    let expected = [
        Button::Swim,
        Button::Clear,
        Button::Pause,
        Button::Resume,
        Button::Step,
        Button::Reset,
        Button::Menu,
    ];
    assert_eq!(buttons, expected);
    game.message = None;
    // Each is where it is drawn, and a click on it does what it shows.
    let size = SIZE.map(|v| v as i32);
    for button in buttons {
        let place = game.camera.strip.place(button, size).unwrap();
        assert_eq!(game.camera.strip.at(place, size), Some(button));
        shown(&mut game, button);
    }
    let place = game.camera.strip.place(Button::Pause, size);
    game.point(place);
    click(&mut game);
    assert!(game.is_paused());
}

/// "Last one used", and "End a block at 0" as the player does it.
#[test]
fn last_one_used() {
    let mut game = offering(&[(SWIM, 2), (BLOCK, 1)]);
    let swim = |look, left: &str| Shown {
        look,
        marked: false,
        key: "9".into(),
        left: left.into(),
    };
    assert_eq!(shown(&mut game, Button::Swim), swim(Look::Idle, "2"));
    press(&mut game, Button::Swim);
    for (walker, look, left) in [(0, Look::Selected, "1"), (1, Look::Unavailable, "0")] {
        give(&mut game, walker);
        run(&mut game, 1);
        assert_eq!(shown(&mut game, Button::Swim), swim(look, left));
    }
    assert_eq!(words(&mut game), "Swim: none is left.");
    give(&mut game, 2);
    run(&mut game, 1);
    assert_eq!(words(&mut game), "Swim: none is left in this level.");
    assert!(!game.sim.walkers()[2].can_swim());

    let state = |game: &Game| game.sim.walkers()[0].state;
    press(&mut game, Button::Block);
    give(&mut game, 0);
    run(&mut game, 1);
    assert_eq!(state(&game), State::Block);
    assert_eq!(shown(&mut game, Button::Block).left, "0");
    game.tool = None;
    press(&mut game, Button::Block);
    assert!(words(&mut game).ends_with("Click on a blocking walker to end it."));
    give(&mut game, 0);
    run(&mut game, 1);
    assert_eq!(state(&game), State::Walk);
    assert_eq!(shown(&mut game, Button::Block).left, "0");
}

/// "Reset": the numbers are back, and the state is that of a new level.
#[test]
fn reset_brings_the_supply_back() {
    let mut game = offering(&[(SWIM, 2), (BLOCK, 1)]);
    for (walker, button) in [(0, Button::Swim), (1, Button::Swim), (2, Button::Block)] {
        press(&mut game, button);
        give(&mut game, walker);
        run(&mut game, 1);
    }
    let lefts = |game: &mut Game| [Button::Swim, Button::Block].map(|b| shown(game, b).left);
    assert_eq!(lefts(&mut game), ["0", "0"]);
    press(&mut game, Button::Reset);
    assert_eq!(lefts(&mut game), ["2", "1"]);
    let new = Simulation::new(&game.level, 0, THREADS);
    assert_eq!(game.sim.hash(), new.hash());
}

/// "Last one used" in grey: the bar over the icon differs from everything below it by its light.
#[test]
fn used_up_can_be_seen_in_grey() {
    let mut game = offering(&[(SWIM, 1)]);
    let grey = |game: &mut Game| {
        let picture = picture(game);
        let size = SIZE.map(|v| v as i32);
        let [x, y] = game.camera.strip.place(Button::Swim, size).unwrap();
        let part = picture.crop(x - 18, y - 25, 36, 50);
        [0, 1].map(|colourway| {
            let colours = game.library.colours(colourway, 0, 0.0);
            let grey = |n: &u8| palette::luminance(colours[usize::from(*n)]);
            part.px.iter().map(grey).collect::<Vec<f32>>()
        })
    };
    let before = grey(&mut game);
    press(&mut game, Button::Swim);
    give(&mut game, 0);
    run(&mut game, 1);
    game.tool = None;
    game.chosen = None;
    for (before, after) in before.iter().zip(&grey(&mut game)) {
        let contrast = |(a, b): (&f32, &f32)| (a.max(*b) + 0.05) / (a.min(*b) + 0.05);
        let different = before.iter().zip(after).map(contrast);
        let different = different.filter(|c| *c >= 1.5).count();
        assert!(different >= 60, "{different} of {}", before.len());
    }
}

/// "Two digits": both can be read on every control, and neither they nor the key cover a pixel of
/// the icon.
#[test]
fn two_digits() {
    let numbers = Item::ALL.map(|item| (item, 99));
    for window in [[3440, 1440], [1920, 1080]] {
        let mut level = offering(&numbers).level;
        // Without a catapult the bar lies over the icon of Fire.
        level.catapult = Some((200, 72));
        let mut game = game(level);
        let ([w, h], _) = game.camera.fit(window);
        let mut picture = Image::new(w, h);
        game.paint(&mut picture);
        let seen = Seen(&picture, &game.library);
        for button in game.camera.strip.iter().filter(|b| b.item().is_some()) {
            let control = button.control(Look::Idle, false);
            let icon = control.icon.unwrap();
            // The middle of the icon stands above that of a wooden button.
            let above = if control.kind == Kind::Tool { 3 } else { 0 };
            let shown = seen.button_of(&game.camera.strip, button);
            assert_eq!((&*shown.key, &*shown.left), (control.key, "99"));
            let place = game.camera.strip.place(button, [w as i32, h as i32]);
            let [x, y] = place.unwrap();
            assert!(seen.sprite(icon, 0, [x, y - above]), "{icon} is covered");
        }
    }
}

/// "Number and key": each digit of the number has clearly more ink than the same one of a key.
#[test]
fn number_is_bolder_than_the_key() {
    let game = offering(&[(SWIM, 1)]);
    for digit in '0'..='9' {
        let ink = |font: &str| {
            let letter = game.library.sprite(font).letter(digit).unwrap();
            letter.px.iter().filter(|n| **n != 0).count()
        };
        let (number, key) = (ink("hud.supply-digits"), ink("hud.typeface"));
        assert!(number * 2 > key * 3, "{digit}: {number} and {key}");
    }
}

/// "Level that offers less": four skills and one tool, without empty places.
#[test]
fn level_that_offers_less() {
    let mut numbers = Item::ALL[..5].to_vec();
    assert_eq!(numbers.pop(), Some(Item::Skill(Skill::SoftLanding)));
    numbers.push(Item::Crate);
    let numbers: Vec<(Item, u8)> = numbers.into_iter().map(|item| (item, 7)).collect();
    let game = offering(&numbers);
    let size = SIZE.map(|v| v as i32);
    let buttons: Vec<Button> = game.camera.strip.iter().take(6).collect();
    let expected = [
        Button::Dig,
        Button::Bridge,
        Button::Block,
        Button::Swim,
        Button::Crate,
        Button::Clear,
    ];
    assert_eq!(buttons, expected);
    let left = |b: Button| game.camera.strip.place(b, size).unwrap()[0];
    let steps: Vec<i32> = buttons
        .windows(2)
        .map(|b| left(b[1]) - left(b[0]))
        .collect();
    // Neighbours, a gap between the kinds, and the wider space before Clear all.
    assert_eq!(steps, [38, 38, 38, 52, 42]);
}

/// "One press", also with the pointer still on the button.
#[test]
fn one_press_of_clear_all() {
    for paused in [false, true] {
        let mut game = offering(&[(SWIM, 1)]);
        game.paused = paused;
        let place = game
            .camera
            .strip
            .place(Button::Clear, SIZE.map(|v| v as i32));
        for _ in 0..3 {
            game.point(place);
            click(&mut game);
            assert_eq!(shown(&mut game, Button::Clear).look, Look::Selected);
            let asks = "Clear all: use it again now, and every walker winds down.";
            assert_eq!(words(&mut game), asks);
            wait(&mut game, 4.0);
            assert_eq!(words(&mut game), "Clear all, if used twice: key X");
        }
        assert!(game.waiting.is_empty() && game.sim.clearing().is_none());
        assert_eq!(shown(&mut game, Button::Clear).look, Look::Idle);
        assert_eq!(game.sim.walkers().len(), 3);
    }
}

/// "Nobody there".
#[test]
fn clear_all_with_nobody_there() {
    let mut level = Level::empty("empty", 1024, 512);
    level.ground = vec![(0..1024, 0..64, Earth)];
    let mut game = game(level);
    assert_eq!(shown(&mut game, Button::Clear).look, Look::Unavailable);
    press(&mut game, Button::Clear);
    assert_eq!(words(&mut game), "Clear all: no walker is there.");
    assert_eq!(game.message.as_ref().unwrap().sign, Sign::Refused);
    assert!(game.armed == 0.0 && game.waiting.is_empty());
}

/// The countdown can be read on the button and beside it, stands still in a pause, and ends with
/// every walker asleep on the ground.
#[test]
fn clear_all_counts_down() {
    let mut game = offering(&[(Item::Spawn, 5)]);
    press(&mut game, Button::Clear);
    wait(&mut game, 1.0);
    press(&mut game, Button::Clear);
    run(&mut game, 1);
    for seconds in ["3", "2", "1"] {
        let clear = shown(&mut game, Button::Clear);
        assert_eq!((clear.look, &*clear.key), (Look::Selected, seconds));
        let text = format!("Clear all in {seconds} s. X stops it.");
        assert_eq!(words(&mut game), text);
        assert_eq!(shown(&mut game, Button::Spawn).look, Look::Unavailable);
        game.command(Command::Pause);
        let hash = game.sim.hash();
        wait(&mut game, 5.0);
        assert_eq!(game.sim.hash(), hash);
        assert_eq!(words(&mut game), format!("Paused. {text}"));
        game.command(Command::Pause);
        run(&mut game, if seconds == "1" { 58 } else { 60 });
    }
    // A refusal does not hide the countdown.
    press(&mut game, Button::Spawn);
    assert_eq!(game.sim.walkers().len(), 3);
    run(&mut game, 1);
    assert_eq!((game.sim.lost(), game.sim.walkers().len()), (3, 0));
    let ghosts: Vec<_> = game.ghosts.iter().map(|g| (g.asset, g.at.y)).collect();
    assert_eq!(ghosts, [("walker.impact", 64.0); 3]);
    assert_eq!(words(&mut game), "Spawn: not while Clear all is running.");
}

/// "Called off", while the game runs and while it is paused, where the choice waits for the next
/// tick.
#[test]
fn clear_all_is_called_off() {
    let mut game = offering(&[(SWIM, 1)]);
    let twice = |game: &mut Game| [(); 2].map(|()| press(game, Button::Clear));
    twice(&mut game);
    run(&mut game, 171);
    press(&mut game, Button::Clear);
    assert_eq!(words(&mut game), "Clear all is called off.");
    run(&mut game, 200);
    assert_eq!((game.sim.lost(), game.sim.clearing()), (0, None));

    game.command(Command::Pause);
    twice(&mut game);
    let waits = "Paused. Clear all begins when you go on. X stops it.";
    assert_eq!(words(&mut game), waits);
    press(&mut game, Button::Clear);
    assert_eq!(words(&mut game), "Clear all is called off.");
    // Started, called off and started again in one pause, and then for good.
    twice(&mut game);
    assert_eq!(words(&mut game), waits);
    game.command(Command::Pause);
    run(&mut game, 1);
    assert_eq!(game.sim.clearing(), Some(Clearing::Countdown(179)));
    // Called off and started again in one pause: it counts from the start.
    run(&mut game, 100);
    game.command(Command::Pause);
    press(&mut game, Button::Clear);
    twice(&mut game);
    game.command(Command::Pause);
    run(&mut game, 1);
    assert_eq!(game.sim.clearing(), Some(Clearing::Countdown(179)));
    run(&mut game, 179);
    assert_eq!((game.sim.lost(), game.sim.walkers().len()), (3, 0));
}

/// A first press does not reach into a level that starts meanwhile, nor does a replay offer to stop
/// its countdown.
#[test]
fn clear_all_and_other_sessions() {
    let mut game = offering(&[(SWIM, 1)]);
    press(&mut game, Button::Clear);
    press(&mut game, Button::Reset);
    press(&mut game, Button::Clear);
    assert!(game.waiting.is_empty(), "it was only the first press");
    press(&mut game, Button::Clear);
    run(&mut game, 60);
    let recording = game.recording.clone();
    press(&mut game, Button::Reset);
    game.playback = Some(recording);
    game.message = None;
    run(&mut game, 30);
    assert_eq!(
        words(&mut game),
        "Clear all in 3 s. Replay: 0 s left. Esc stops."
    );
    press(&mut game, Button::Clear);
    assert_eq!(game.message(), Some("A replay is playing. Esc stops it."));
}

/// A walker that floats when Clear all ends it is shown as lost in liquid.
#[test]
fn cleared_afloat() {
    let mut level = Level::empty("pool", 1024, 512);
    level.ground = vec![
        (0..1024, 0..64, Rock),
        (0..100, 64..200, Rock),
        (300..1024, 64..200, Rock),
    ];
    level.liquid = sim::lattice(Vector::new(100.0, 64.0), 100, 30);
    level.walkers = vec![Vector::new(200.0, 126.0)];
    let mut game = game(level);
    run(&mut game, 60);
    for _ in 0..2 {
        press(&mut game, Button::Clear);
    }
    run(&mut game, 181);
    let ghosts: Vec<&str> = game.ghosts.iter().map(|ghost| ghost.asset).collect();
    assert_eq!(ghosts, ["walker.lost-in-water"]);
}

/// A level can offer less than the one before it: no skill stays selected that has no button.
#[test]
fn level_change_puts_away_what_is_not_offered() {
    for (offered, tool) in [(SWIM, None), (BLOCK, Some(Button::Block))] {
        let mut game = offering(&[(BLOCK, 1)]);
        press(&mut game, Button::Block);
        let mut other = game.level.clone();
        other.name = "trial-swim";
        other.supply = Supply::only(&[(offered, 3)]);
        game.start(other);
        assert_eq!(game.tool, tool);
    }
}

/// "Countdown" on a fast display: the second use comes in a picture in which no tick is due.
#[test]
fn countdown_is_shown_before_its_first_tick() {
    let mut game = offering(&[(SWIM, 1)]);
    press(&mut game, Button::Clear);
    press(&mut game, Button::Clear);
    assert_eq!(words(&mut game), "Clear all in 3 s. X stops it.");
    run(&mut game, 1);
    assert_eq!(words(&mut game), "Clear all in 3 s. X stops it.");
}

/// "Rescued at the last moment": the countdown goes on without a walker and can be called off, so
/// its button does not look unavailable.
#[test]
fn everybody_rescued_during_the_countdown() {
    let mut level = offering(&[(Item::Spawn, 5)]).level;
    level.walkers = vec![Vector::new(100.0, 64.0)];
    level.exit = Some(Vector::new(130.0, 64.0));
    let mut game = game(level);
    run(&mut game, 5);
    press(&mut game, Button::Clear);
    press(&mut game, Button::Clear);
    run(&mut game, 80);
    assert_eq!(game.sim.rescued(), 1);
    assert_eq!(shown(&mut game, Button::Clear).look, Look::Selected);
    press(&mut game, Button::Clear);
    run(&mut game, 1);
    assert_eq!(game.sim.clearing(), None);
    assert_eq!(shown(&mut game, Button::Clear).look, Look::Unavailable);
}

/// Spawn looks as the next tick will treat it, when Clear all is started or called off in a pause.
#[test]
fn spawn_and_clear_all_in_a_pause() {
    let mut game = offering(&[(Item::Spawn, 5)]);
    game.command(Command::Press(Button::Pause));
    press(&mut game, Button::Clear);
    press(&mut game, Button::Clear);
    assert_eq!(shown(&mut game, Button::Spawn).look, Look::Unavailable);
    press(&mut game, Button::Step);
    press(&mut game, Button::Clear);
    assert_eq!(shown(&mut game, Button::Spawn).look, Look::Idle);
    press(&mut game, Button::Spawn);
    press(&mut game, Button::Step);
    assert_eq!(shown(&mut game, Button::Spawn).left, "4");
}

/// "One press": the time for the second one runs on while a file loads.
#[test]
fn loading_does_not_keep_the_first_press() {
    let mut game = offering(&[(SWIM, 1)]);
    let go = game.hold_up(std::time::Duration::from_millis(1));
    press(&mut game, Button::Clear);
    game.open(Path::new("missing.replay"));
    assert!(game.loading().is_some());
    wait(&mut game, 4.0);
    go.send(()).unwrap();
    while game.loading().is_some() {
        std::thread::sleep(std::time::Duration::from_millis(1));
        game.update(TICK, Held::default());
    }
    press(&mut game, Button::Clear);
    run(&mut game, 1);
    assert_eq!(game.sim.clearing(), None);
}
