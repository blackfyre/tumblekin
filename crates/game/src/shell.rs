//! The window: hands input to the game, and its picture to the screen.

use crate::audio::{self, Track};
use crate::camera::STRIP;
use crate::loading::{Loading, Problem};
use crate::pages::{self, Page, Step};
use crate::play::{Command, Game, Held};
use crate::screen::{self, Frame, Screen};
use crate::sounds::Sounds;
use crate::strip::Button;
use bevy::audio::AddAudioSource;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::time::Real;
use bevy::window::{
    CursorOptions, ExitCondition, MonitorSelection, PresentMode, PrimaryWindow, WindowMode,
    WindowResizeConstraints,
};

const FULL: WindowMode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);

#[derive(Resource)]
pub struct Playing(pub Game);

/// The game while it is not there yet. Loading begins with the first picture of the window.
#[derive(Resource)]
enum Waiting {
    Window(Option<Box<dyn FnOnce() -> Loading + Send + Sync>>),
    Loading(Loading),
    /// Why the game cannot start.
    Problem(String),
}

/// Keys that went down while a level loaded. They do nothing until the player lets them go.
#[derive(Resource, Default)]
pub struct Stale(Vec<KeyCode>);

/// A window that waits for [`load`] or [`play`]. Run it with `run`.
pub fn app(windowed: bool) -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Tumblekin: Back by Morning".into(),
                name: Some("tumblekin".into()),
                resolution: (1720, 720).into(),
                resize_constraints: WindowResizeConstraints {
                    min_width: 1280.0,
                    min_height: 400.0,
                    ..default()
                },
                present_mode: PresentMode::Fifo,
                mode: if windowed { WindowMode::Windowed } else { FULL },
                visible: false, // until the first picture is ready: see `screen`
                ..default()
            }),
            primary_cursor_options: Some(CursorOptions {
                visible: false,
                ..default()
            }),
            exit_condition: ExitCondition::DontExit, // `leave_without_window` does it
            ..default()
        }),
        screen::plugin,
    ));
    let screen = Screen::new(app.world_mut(), RenderTarget::default());
    app.insert_resource(screen)
        .insert_resource(Frame {
            picture: draw::Image::new(1, 1),
            colours: pages::colours(),
            zoom: 1,
        })
        .add_audio_source::<Track>();
    systems(&mut app);
    audio::find_device(&mut app);
    app
}

/// Everything that needs no graphics card and no sound device.
fn systems(app: &mut App) {
    let playing = resource_exists::<Playing>;
    let waiting = resource_exists::<Waiting>;
    app.add_systems(
        Update,
        (
            (input, advance).chain().run_if(playing),
            // Last, so that nothing pressed while the game loads can reach the game.
            wait.run_if(waiting),
        )
            .chain(),
    )
    .add_systems(PostUpdate, leave_without_window);
    audio::plugin(app);
}

/// Loads the game as soon as the window is there. The window shows the state until then.
pub fn load(world: &mut World, start: impl FnOnce() -> Loading + Send + Sync + 'static) {
    world.insert_resource(Waiting::Window(Some(Box::new(start))));
}

/// Shows a game that is ready.
pub fn play(world: &mut World, game: Game, sounds: Sounds) {
    let keys = world.get_resource::<ButtonInput<KeyCode>>();
    let down = keys.map_or(vec![], |keys| keys.get_pressed().copied().collect());
    world.remove_resource::<Waiting>();
    world.insert_resource(Stale(down));
    world.insert_resource(Playing(game));
    audio::start(world, sounds);
}

/// Closing the window ends the game, and states a failure when it could not start.
fn leave_without_window(
    windows: Query<(), With<Window>>,
    waiting: Option<Res<Waiting>>,
    mut exit: MessageWriter<AppExit>,
) {
    if windows.is_empty() {
        exit.write(match waiting.as_deref() {
            Some(Waiting::Problem(_)) => AppExit::error(),
            _ => AppExit::Success,
        });
    }
}

/// The pointer's place in the picture.
fn pointer(window: &Window, zoom: u32) -> Option<[i32; 2]> {
    let at = window.physical_cursor_position()?;
    Some([at.x, at.y].map(|v| (v / zoom as f32) as i32))
}

/// Whether the player leaves through a page: with Ctrl+Q, or with a click on its entry.
fn leaves(
    page: Page,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    place: Option<[i32; 2]>,
    picture: &draw::Image,
) -> bool {
    let size = [picture.w as i32, picture.h as i32];
    let clicked = mouse.just_pressed(MouseButton::Left);
    quits(keys) || (clicked && place.is_some_and(|place| page.is_quit(place, size)))
}

/// Ctrl+Q ends the game everywhere.
fn quits(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
        && keys.just_pressed(KeyCode::KeyQ)
}

/// Shows the page for a game that is not there yet, and puts the game in its place.
fn wait(
    mut commands: Commands,
    mut waiting: ResMut<Waiting>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut frame: ResMut<Frame>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(window) = window else { return };
    if let Waiting::Window(start) = &mut *waiting
        && let Some(start) = start.take()
    {
        *waiting = Waiting::Loading(start());
    }
    if let Waiting::Loading(loading) = &mut *waiting {
        match loading.poll() {
            None => {}
            Some(Ok(ready)) => {
                info!("Loading took {:.2} s.", loading.elapsed().as_secs_f64());
                let (game, sounds) = *ready;
                commands.queue(move |world: &mut World| play(world, game, sounds));
            }
            Some(Err(Problem { detail, terminal })) => {
                eprintln!("{terminal}");
                *waiting = Waiting::Problem(detail);
            }
        }
    }
    let page = match &*waiting {
        Waiting::Window(_) => Page::Loading {
            step: Step::Art,
            seconds: 0,
        },
        Waiting::Loading(loading) => Page::Loading {
            step: loading.step(),
            seconds: loading.seconds(),
        },
        Waiting::Problem(detail) => Page::Problem(detail),
    };
    let size = window.physical_size();
    let (picture, zoom) = pages::fit([size.x, size.y]);
    let place = pointer(&window, zoom);
    show_page(page, &mut frame, picture, zoom, place);
    let failed = matches!(page, Page::Problem(_));
    let done = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Escape];
    if leaves(page, &keys, &mouse, place, &frame.picture) || (failed && keys.any_just_pressed(done))
    {
        exit.write(if failed {
            AppExit::error()
        } else {
            AppExit::Success
        });
    }
}

/// Draws a page into the frame that the screen shows next.
fn show_page(
    page: Page,
    frame: &mut Frame,
    size: [usize; 2],
    zoom: u32,
    pointer: Option<[i32; 2]>,
) {
    if [frame.picture.w, frame.picture.h] != size {
        frame.picture = draw::Image::new(size[0], size[1]);
    }
    frame.zoom = zoom;
    frame.colours = pages::colours();
    page.draw(&mut frame.picture, pointer);
}

/// The page for a level that takes long.
fn level_page(seconds: u64) -> Page<'static> {
    Page::Loading {
        step: Step::Level,
        seconds,
    }
}

/// Keys that do one thing when they go down. The place on the keyboard counts, not the letter.
const KEYS: [(KeyCode, Command); 24] = [
    (KeyCode::Digit1, Command::Press(Button::Dig)),
    (KeyCode::Digit2, Command::Press(Button::Bridge)),
    (KeyCode::Digit3, Command::Press(Button::Block)),
    (KeyCode::Digit4, Command::Press(Button::Spawn)),
    (KeyCode::Digit5, Command::Press(Button::Crate)),
    (KeyCode::Digit6, Command::Press(Button::Pour)),
    (KeyCode::Digit7, Command::Press(Button::Remove)),
    (KeyCode::Digit8, Command::Press(Button::Fire)),
    (KeyCode::Digit9, Command::Press(Button::Swim)),
    (KeyCode::Digit0, Command::Press(Button::SoftLanding)),
    (KeyCode::KeyG, Command::Press(Button::Tunnel)),
    (KeyCode::KeyX, Command::Press(Button::Clear)),
    (KeyCode::Space, Command::Pause),
    (KeyCode::KeyN, Command::Press(Button::Step)),
    (KeyCode::KeyR, Command::Press(Button::Reset)),
    (KeyCode::F5, Command::Save),
    (KeyCode::F9, Command::Open),
    (KeyCode::KeyC, Command::Colourway),
    (KeyCode::KeyM, Command::Cycling),
    (KeyCode::KeyV, Command::Sound),
    (KeyCode::KeyB, Command::Music),
    (KeyCode::F11, Command::Screen),
    (KeyCode::F1, Command::Help),
    (KeyCode::Escape, Command::Leave),
];

/// In the menu a press of an arrow is one step. Elsewhere arrows scroll as long as they are down.
const ARROWS: [(KeyCode, [i32; 2]); 4] = [
    (KeyCode::ArrowUp, [0, -1]),
    (KeyCode::ArrowDown, [0, 1]),
    (KeyCode::ArrowLeft, [-1, 0]),
    (KeyCode::ArrowRight, [1, 0]),
];

fn input(
    mut playing: ResMut<Playing>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut moved: MessageReader<CursorMoved>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
    frame: Res<Frame>,
) {
    let game = &mut playing.0;
    // The pointer takes over only when it moves, so that it does not disturb the keys.
    let place = pointer(&window, frame.zoom);
    let moved = moved.read().count() > 0;
    let clicked = mouse.just_pressed(MouseButton::Left);
    if moved || clicked || place.is_none() {
        game.point(place);
    }
    if let Some(seconds) = game.loading() {
        // Everything else would do nothing now, and must not act later.
        if leaves(level_page(seconds), &keys, &mouse, place, &frame.picture) {
            exit.write(AppExit::Success);
        }
        return;
    }
    if clicked {
        game.click([frame.picture.w as i32, frame.picture.h as i32]);
    }
    let control = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if control {
        if quits(&keys) {
            exit.write(AppExit::Success);
        }
        return;
    }
    for (key, command) in KEYS {
        if keys.just_pressed(key) {
            game.command(command);
        }
    }
    for (key, way) in ARROWS {
        if game.has_menu() && keys.just_pressed(key) {
            game.command(Command::Arrow(way));
        }
    }
    if keys.just_pressed(KeyCode::Tab) {
        game.command(Command::Choose { back: shift });
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        game.command(Command::Use);
    }
    if game.wants_to_quit() {
        exit.write(AppExit::Success);
    }
    let mode = if game.settings().full_screen {
        FULL
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
}

pub fn advance(
    mut playing: ResMut<Playing>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time<Real>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut frame: ResMut<Frame>,
    mut stale: ResMut<Stale>,
) {
    let game = &mut playing.0;
    stale.0.retain(|key| keys.pressed(*key));
    let down = |key: KeyCode| keys.pressed(key) && !stale.0.contains(&key);
    let way = |less: KeyCode, more: KeyCode| i32::from(down(more)) - i32::from(down(less));
    let held = Held {
        scroll: [
            way(KeyCode::ArrowLeft, KeyCode::ArrowRight),
            way(KeyCode::ArrowUp, KeyCode::ArrowDown),
        ],
        aim: [
            way(KeyCode::KeyA, KeyCode::KeyD),
            way(KeyCode::KeyW, KeyCode::KeyS),
        ],
        fast: down(KeyCode::ShiftLeft) || down(KeyCode::ShiftRight),
        using: down(KeyCode::Enter) || down(KeyCode::NumpadEnter),
        dragging: mouse.pressed(MouseButton::Left),
    };
    let size = window.physical_size();
    let (picture, zoom) = game.camera.fit([size.x, size.y]);
    let loaded = game.loading().is_some();
    game.update(time.delta_secs_f64(), held);
    if loaded && game.loading().is_none() {
        stale.0 = keys.get_pressed().copied().collect();
    }
    draw_into(game, &mut frame, picture, zoom);
}

/// Draws the game into the frame that the screen shows next.
pub fn draw_into(game: &mut Game, frame: &mut Frame, size: [usize; 2], zoom: u32) {
    // A window that is lower than the strip shows only a part of it.
    let size = [size[0], size[1].max(STRIP as usize + 1)];
    if let Some(seconds) = game.loading() {
        return show_page(level_page(seconds), frame, size, zoom, game.pointer());
    }
    if [frame.picture.w, frame.picture.h] != size {
        frame.picture = draw::Image::new(size[0], size[1]);
    }
    frame.zoom = zoom;
    frame.colours = game.colours();
    game.paint(&mut frame.picture);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::library::Library;
    use bevy::math::DVec2;
    use bevy::time::TimeUpdateStrategy;
    use sim::{Level, State, Vector};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    /// The systems of the game with a window that exists only as data.
    pub struct Desk(pub App);

    pub fn packed() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/build")
    }

    pub fn sounds() -> Sounds {
        Sounds::open(&packed()).unwrap_or_else(|e| panic!("{e}"))
    }

    impl Desk {
        /// With everything for sound except an output, so no test is heard.
        pub fn new(name: &str) -> Self {
            Self::with(name, |app| {
                app.init_asset::<Track>();
                audio::start(app.world_mut(), sounds());
            })
        }

        pub fn without_sound(name: &str) -> Self {
            Self::with(name, |_| {})
        }

        pub fn with(name: &str, sound: impl FnOnce(&mut App)) -> Self {
            let library = Library::open(&packed(), None).unwrap_or_else(|e| panic!("{e}"));
            let replays = format!("tumblekin-shell-{name}-{}", std::process::id());
            let replays = std::env::temp_dir().join(replays);
            let mut game = Game::new(library, Level::sandbox(), replays);
            game.set_full_screen(false); // as the window below
            let mut desk = Self::empty();
            desk.0
                .insert_resource(Playing(game))
                .init_resource::<Stale>();
            sound(&mut desk.0);
            desk.frames(3);
            desk
        }

        /// A window without a game.
        pub fn empty() -> Self {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_nanos(
                    16_666_667,
                )))
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .add_message::<CursorMoved>()
                .insert_resource(Frame {
                    picture: draw::Image::new(1, 1),
                    colours: vec![],
                    zoom: 1,
                });
            systems(&mut app);
            app.world_mut().spawn((
                Window {
                    resolution: (3440, 1440).into(),
                    ..default()
                },
                PrimaryWindow,
            ));
            Self(app)
        }

        pub fn game(&mut self) -> &mut Game {
            &mut self.0.world_mut().resource_mut::<Playing>().into_inner().0
        }

        pub fn frames(&mut self, count: u32) {
            for _ in 0..count {
                self.0.update();
                let world = self.0.world_mut();
                world.resource_mut::<ButtonInput<KeyCode>>().clear();
                world.resource_mut::<ButtonInput<MouseButton>>().clear();
            }
        }

        pub fn hold(&mut self, keys: &[KeyCode], frames: u32) {
            let mut input = self.0.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.iter().for_each(|key| input.press(*key));
            self.frames(frames);
            let mut input = self.0.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.iter().for_each(|key| input.release(*key));
            self.frames(1);
        }

        /// The first of the two frames of `press`.
        pub fn strike(&mut self, key: KeyCode) {
            let world = self.0.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().press(key);
            self.frames(1);
        }

        pub fn release(&mut self, key: KeyCode) {
            let world = self.0.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().release(key);
            self.frames(1);
        }

        pub fn press(&mut self, key: KeyCode) {
            self.hold(&[key], 1);
        }

        pub fn click(&mut self, x: f64, y: f64) {
            let world = self.0.world_mut();
            let mut windows = world.query::<&mut Window>();
            let mut window = windows.single_mut(world).unwrap();
            window.set_physical_cursor_position(Some(DVec2::new(x, y)));
            let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
            mouse.press(MouseButton::Left);
            self.frames(1);
            let mut mouse = self
                .0
                .world_mut()
                .resource_mut::<ButtonInput<MouseButton>>();
            mouse.release(MouseButton::Left);
            self.frames(1);
        }

        fn state(&mut self, id: u32) -> State {
            let walkers = self.game().sim().walkers();
            let walker = walkers.iter().find(|w| w.id == id);
            walker.expect("the walker is there").state
        }
    }

    #[test]
    fn every_control_has_a_key() {
        for button in Button::ALL {
            let key = match button {
                Button::Pause | Button::Resume => Command::Pause,
                Button::Menu => Command::Leave,
                other => Command::Press(other),
            };
            assert!(
                KEYS.iter().any(|(_, command)| *command == key),
                "{button:?}"
            );
        }
        for (i, (key, _)) in KEYS.iter().enumerate() {
            assert!(KEYS[..i].iter().all(|(other, _)| other != key), "{key:?}");
        }
    }

    /// "Assign without a mouse" and "Keyboard only": every command through its key, in the
    /// sandbox. No test touches the pointer here.
    #[test]
    fn every_command_with_the_keyboard() {
        let mut desk = Desk::new("keys");
        for _ in 0..3 {
            desk.press(KeyCode::Digit4);
            desk.frames(40);
        }
        assert_eq!(desk.game().sim().walkers().len(), 3);
        desk.frames(10);

        // Tab chooses the first walker, then the second. Shift turns the order round.
        for (key, skill) in [
            (KeyCode::Digit3, "Block"),
            (KeyCode::Digit2, "Bridge"),
            (KeyCode::Digit1, "Dig"),
        ] {
            desk.press(KeyCode::Tab);
            let chosen = desk.game().target().expect("a chosen walker");
            while desk.state(chosen) != State::Walk {
                desk.frames(1);
            }
            desk.press(key);
            desk.press(KeyCode::Enter);
            let state = format!("{:?}", desk.state(chosen));
            assert!(state.starts_with(skill), "{skill}: {state}");
        }
        desk.hold(&[KeyCode::ShiftLeft, KeyCode::Tab], 1);
        assert_eq!(desk.game().target(), Some(1));
        desk.press(KeyCode::Tab);
        desk.press(KeyCode::Tab);
        assert_eq!(desk.game().target(), Some(0));
        desk.press(KeyCode::Digit3);
        desk.press(KeyCode::Enter);
        assert_eq!(desk.state(0), State::Walk, "the key also ends blocking");
        desk.press(KeyCode::Digit9);
        desk.press(KeyCode::Enter);
        assert!(desk.game().sim().walkers()[0].can_swim());
        desk.press(KeyCode::Digit0);
        desk.press(KeyCode::Enter);
        assert!(desk.game().sim().walkers()[0].can_land_softly());
        desk.press(KeyCode::KeyG);
        desk.press(KeyCode::Enter);
        let told = "Tunnel: no ground to go through close ahead.";
        assert_eq!(desk.game().message(), Some(told));
        desk.press(KeyCode::Escape);

        // The aim starts in the middle of the view and moves with W, A, S and D.
        let before = desk.game().sim().crates().len();
        desk.hold(&[KeyCode::KeyW, KeyCode::ShiftLeft], 20);
        desk.press(KeyCode::Digit5);
        desk.press(KeyCode::Enter);
        assert_eq!(desk.game().sim().crates().len(), before + 1);
        let density = |desk: &mut Desk| desk.game().sim().crates().last().unwrap().density;
        assert!(density(&mut desk) < 1.0);
        desk.press(KeyCode::Digit5);
        desk.hold(&[KeyCode::KeyA, KeyCode::ShiftLeft], 10);
        desk.press(KeyCode::Enter);
        assert_eq!(desk.game().sim().crates().len(), before + 2);
        assert!(density(&mut desk) > 1.0);
        let drops = desk.game().sim().liquid().positions().len();
        desk.press(KeyCode::Digit6);
        desk.hold(&[KeyCode::KeyA, KeyCode::ShiftLeft], 10);
        desk.hold(&[KeyCode::Enter], 20);
        // One use adds at most 12, so a held key goes on.
        assert!(desk.game().sim().liquid().positions().len() > drops + 12);
        let ground = |desk: &mut Desk| {
            let cells = desk.game().sim().terrain().cells().iter();
            cells.filter(|c| **c != sim::Material::Empty).count()
        };
        let cells = ground(&mut desk);
        desk.press(KeyCode::Digit7);
        desk.hold(&[KeyCode::KeyS, KeyCode::ShiftLeft], 60);
        desk.press(KeyCode::Enter);
        assert!(ground(&mut desk) < cells);
        desk.press(KeyCode::Digit8);
        assert!(!desk.game().sim().catapult().unwrap().is_ready());

        // Time, colours and the help.
        desk.press(KeyCode::Space);
        assert!(desk.game().is_paused());
        let tick = desk.game().sim().tick();
        desk.press(KeyCode::KeyN);
        assert_eq!(desk.game().sim().tick(), tick + 1);
        let colours = |desk: &mut Desk| desk.0.world().resource::<Frame>().colours.clone();
        desk.press(KeyCode::KeyM);
        let still = colours(&mut desk);
        desk.frames(30);
        assert!(colours(&mut desk) == still);
        desk.press(KeyCode::KeyC);
        assert!(colours(&mut desk) != still);
        let shown = |desk: &mut Desk| desk.0.world().resource::<Frame>().picture.px.clone();
        let plain = shown(&mut desk);
        desk.press(KeyCode::F1);
        assert!(shown(&mut desk) != plain);
        desk.press(KeyCode::Escape);
        assert!(shown(&mut desk) == plain);
        desk.press(KeyCode::Space);
        assert!(!desk.game().is_paused());

        // Sound: each change is named.
        for (key, text) in [
            (KeyCode::KeyV, "Sound: off."),
            (KeyCode::KeyB, "Music: off."),
            (KeyCode::KeyB, "Music: 10, but the sound is off."),
            (KeyCode::KeyV, "Sound: on."),
            (KeyCode::KeyB, "Music: off."),
            (KeyCode::KeyB, "Music: 10."),
        ] {
            desk.press(key);
            assert_eq!(desk.game().message(), Some(text));
        }

        // Replays, and the start again.
        desk.press(KeyCode::F5);
        let message = desk.game().message().map(str::to_owned);
        assert_eq!(message.as_deref(), Some("Saved: session-0001.replay"));
        desk.press(KeyCode::F9);
        assert!(desk.game().sim().tick() < 10);
        desk.press(KeyCode::Escape);
        let message = desk.game().message().map(str::to_owned);
        assert_eq!(message.as_deref(), Some("Replay stopped. You can go on."));
        desk.frames(30);
        desk.press(KeyCode::KeyR);
        assert!(desk.game().sim().tick() < 5);

        // The arrows reach the corners.
        for (keys, corner) in [
            ([KeyCode::ArrowRight, KeyCode::ArrowDown], [328, 380]),
            ([KeyCode::ArrowLeft, KeyCode::ArrowDown], [0, 380]),
            ([KeyCode::ArrowLeft, KeyCode::ArrowUp], [0, 0]),
            ([KeyCode::ArrowRight, KeyCode::ArrowUp], [328, 0]),
        ] {
            desk.hold(&keys, 60);
            assert_eq!(desk.game().camera.at, corner);
        }
        let replays = format!("tumblekin-shell-keys-{}", std::process::id());
        std::fs::remove_dir_all(std::env::temp_dir().join(replays)).unwrap();
    }

    /// Clicks of the real pointer: the zoom is 2, so a screen pixel is half an art pixel.
    #[test]
    fn mouse_reaches_the_strip_and_the_level() {
        let mut desk = Desk::new("mouse");
        let place = |button: Button| button.place([1720, 720]).map(|v| 2.0 * f64::from(v));
        let [x, y] = place(Button::Spawn);
        desk.click(x, y);
        desk.frames(200);
        assert_eq!(desk.game().sim().walkers().len(), 1);
        let [x, y] = place(Button::Block);
        desk.click(x, y);
        let game = desk.game();
        let walker = &game.sim().walkers()[0];
        let middle: Vector = game.sim().walker_pose(walker).translation;
        let pixel = game.camera.pixel(middle);
        let at = [0, 1].map(|i| 2.0 * f64::from(pixel[i] - game.camera.at[i]));
        desk.click(at[0], at[1]);
        assert_eq!(desk.state(0), State::Block);
    }

    /// A pointer that rests in the level does not take the aim away from the keys.
    #[test]
    fn keys_aim_while_the_pointer_rests() {
        let mut desk = Desk::new("rest");
        desk.press(KeyCode::Digit5);
        desk.click(1200.0, 200.0);
        desk.frames(2);
        let crates = desk.game().sim().crates().len();
        desk.hold(&[KeyCode::KeyD, KeyCode::ShiftLeft], 20);
        desk.press(KeyCode::Enter);
        desk.frames(2);
        let sim = desk.game().sim();
        assert_eq!(sim.crates().len(), crates + 1);
        let [a, b] = [2, 1].map(|i| &sim.crates()[crates + 1 - i]);
        let apart = sim.crate_pose(b).translation.x - sim.crate_pose(a).translation.x;
        assert!(apart > 40.0, "{apart}");
    }

    #[test]
    fn f11_changes_between_window_and_full_screen() {
        let mut desk = Desk::new("full");
        let mode = |desk: &mut Desk| {
            let world = desk.0.world_mut();
            let mut windows = world.query::<&Window>();
            windows.single(world).unwrap().mode
        };
        assert_eq!(mode(&mut desk), WindowMode::Windowed);
        desk.press(KeyCode::F11);
        assert_eq!(mode(&mut desk), FULL);
        desk.press(KeyCode::F11);
        assert_eq!(mode(&mut desk), WindowMode::Windowed);
    }

    #[test]
    fn control_and_q_quit() {
        let mut desk = Desk::new("quit");
        desk.press(KeyCode::KeyQ);
        assert!(desk.0.should_exit().is_none());
        desk.hold(&[KeyCode::ControlLeft, KeyCode::KeyQ], 1);
        assert!(desk.0.should_exit().is_some());
    }
}

#[cfg(test)]
mod loading_tests;
