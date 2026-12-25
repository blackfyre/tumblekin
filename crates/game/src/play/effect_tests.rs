//! `game-sound`: the effects of what happens in a running game. They use the packed library, so
//! build it first.

use super::*;
use sim::Material::{Earth, Rock};

const TICK: f64 = 1.0 / 60.0;

fn game(level: Level) -> Game {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/build");
    let library = Library::open(&folder, None).unwrap_or_else(|e| panic!("{e}"));
    Game::new(library, level, PathBuf::new())
}

/// A walker with the number 0 on flat ground, a hatch and a catapult.
fn meadow() -> Level {
    let mut level = Level::empty("meadow", 400, 300);
    level.ground = vec![(0..400, 0..64, Earth), (0..400, 0..8, Rock)];
    level.walkers = vec![Vector::new(100.0, 64.0)];
    level.hatch = Some(Vector::new(60.0, 74.0));
    level.catapult = Some((300, 72));
    level
}

/// Advances by one tick, and returns the effects that go with its picture.
fn tick(game: &mut Game, actions: &[Action]) -> Vec<Effect> {
    game.waiting.extend(actions);
    let before = game.sim.tick();
    while game.sim.tick() == before {
        assert!(!game.paused, "it would never end");
        game.update(TICK, Held::default());
    }
    assert_eq!(game.sim.tick(), before + 1);
    game.take_effects()
}

#[test]
fn what_the_player_does_is_heard() {
    let mut game = game(meadow());
    for _ in 0..5 {
        assert_eq!(tick(&mut game, &[]), []);
    }
    let (walker, skill) = (0, Skill::Block);
    let crate_ = Action::Crate {
        kind: CrateKind::Light,
        x: 180,
        y: 200,
    };
    let carve = Action::Carve {
        x: 350,
        y: 60,
        radius: 6,
    };
    for (action, effect) in [
        (Action::Assign { walker, skill }, Effect::Skill),
        (Action::Release { walker }, Effect::Skill),
        (Action::Spawn, Effect::Spawn),
        (crate_, Effect::Crate),
        (Action::Pour { x: 200, y: 150 }, Effect::Pour),
        (carve, Effect::Remove),
        (Action::Fire, Effect::Throw),
        // "Catapult not ready": it has not been wound again yet.
        (Action::Fire, Effect::Refusal),
    ] {
        let heard = tick(&mut game, &[action]);
        assert_eq!(heard, [effect], "{action:?}: {:?}", game.message());
    }
}

/// What the game refuses itself never becomes an action, but it is heard as well.
#[test]
fn a_refused_command_is_heard_while_the_game_is_paused() {
    let mut game = game(meadow());
    game.command(Command::Pause);
    assert_eq!(game.take_effects(), []);
    game.command(Command::Use);
    assert_eq!(game.message(), Some("Choose a skill or a tool first."));
    game.update(TICK, Held::default());
    assert_eq!(game.take_effects(), [Effect::Refusal]);
    game.update(TICK, Held::default());
    assert_eq!(game.take_effects(), []);
}

/// "Rescue".
#[test]
fn a_rescue_is_heard_with_the_higher_count() {
    let mut level = meadow();
    level.exit = Some(Vector::new(160.0, 64.0));
    let mut game = game(level);
    for _ in 0..1200 {
        let before = game.sim.rescued();
        let heard = tick(&mut game, &[]);
        let rescued = game.sim.rescued() > before;
        assert_eq!(heard.contains(&Effect::Rescue), rescued);
        if rescued {
            return;
        }
    }
    panic!("nobody was rescued");
}

/// "Many at once".
#[test]
fn many_losses_are_heard_once() {
    let mut level = meadow();
    level.walkers = vec![Vector::new(390.0, 64.0); 20];
    let mut game = game(level);
    for _ in 0..600 {
        let heard = tick(&mut game, &[]);
        if game.sim.lost() > 0 {
            assert_eq!((game.sim.lost(), heard), (20, vec![Effect::Loss]));
            return;
        }
        assert_eq!(heard, []);
    }
    panic!("nobody was lost");
}

/// "Bobbing walker", in the pool of the practice level, and once more after a reset.
#[test]
fn a_walker_in_the_pool_splashes_once() {
    let mut level = Level::sandbox();
    level.walkers = vec![Vector::new(620.0, 200.0)]; // beside the crate that swims there
    let mut game = game(level);
    for _ in 0..2 {
        let (mut splashes, mut floated) = (0, 0);
        for _ in 0..900 {
            let heard = tick(&mut game, &[]);
            splashes += usize::from(heard.contains(&Effect::Splash));
            let Some(walker) = game.sim.walkers().first() else {
                break;
            };
            match walker.state {
                State::Body { afloat, .. } => floated += usize::from(afloat),
                State::Fall { .. } => {}
                _ => break, // it stands on ground
            }
        }
        assert!(floated > 60, "{floated}");
        assert_eq!(splashes, 1);
        game.command(Command::Press(Button::Reset));
    }
}

/// "Replay": every tick has the same effects as in play.
#[test]
fn a_replay_has_the_same_effects() {
    let mut game = game(Level::sandbox());
    let actions = |tick: u32| match tick {
        0 | 100 | 200 => vec![Action::Spawn],
        300 => vec![Action::Pour { x: 600, y: 240 }, Action::Fire],
        301 => vec![Action::Fire],
        _ => vec![],
    };
    let played: Vec<_> = (0..1500).map(|t| tick(&mut game, &actions(t))).collect();
    let heard = |effect| played.iter().any(|of| of.contains(&effect));
    for effect in [Effect::Spawn, Effect::Pour, Effect::Throw, Effect::Refusal] {
        assert!(heard(effect), "{effect:?}");
    }
    let recording = game.recording.clone();
    assert_eq!(recording.seed, 0);
    game.start(Level::sandbox());
    game.playback = Some(recording);
    let replayed: Vec<_> = (0..1500).map(|_| tick(&mut game, &[])).collect();
    assert!(played == replayed);
}
