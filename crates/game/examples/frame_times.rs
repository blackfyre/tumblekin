//! Opens the game for some seconds with a crowded level, and states how long the frames took.
//! It closes itself.
//!
//! `cargo run --release -p game --example frame_times -- [--window | --hidden] [picture.png]`
//!
//! The picture is that of the window, taken after the measured frames.
//!
//! `--hidden` draws the full size into a picture on the graphics card, one frame after another,
//! without a window. It shows how much time a frame needs, not how evenly the screen gets it.

use bevy::app::{AppExit, ScheduleRunnerPlugin};
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::Real;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use game::library::Library;
use game::play::{Command, Game, Held};
use game::screen::{self, Frame, Screen};
use game::shell::{self, Playing, advance};
use game::sounds::Sounds;
use game::strip::Button;
use sim::{Level, State};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const SCREEN: [u32; 2] = [3440, 1440];
/// Frames that do not count, while the window opens.
const OPENING: usize = 60;
/// Frames of each part.
const PART: usize = 300;
const PARTS: [&str; 2] = ["still view", "scrolling"];

#[derive(Resource)]
struct Measured {
    picture: Option<PathBuf>,
    frame: usize,
    started: Instant,
    /// Milliseconds between two frames, and those that the game needed for a frame.
    between: Vec<f64>,
    needed: Vec<f64>,
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut option = |name: &str| {
        let count = args.len();
        args.retain(|arg| arg != name);
        args.len() < count
    };
    let (windowed, hidden) = (option("--window"), option("--hidden"));
    let library = Library::find().unwrap_or_else(|e| panic!("{e}"));
    let mut game = Game::new(library, Level::sandbox(), std::env::temp_dir());
    game.camera.fit([3440, 1440]);
    crowd(&mut game);
    let measured = Measured {
        picture: args.pop().map(PathBuf::from),
        frame: 0,
        started: Instant::now(),
        between: vec![],
        needed: vec![],
    };
    let mut app = if hidden {
        without_window(game)
    } else {
        // It opens the output for sound as the game does, but nothing is heard.
        game.mute();
        let folder = Library::folder().unwrap_or_else(|e| panic!("{e}"));
        let sounds = Sounds::open(&folder).unwrap_or_else(|e| panic!("{e}"));
        game.set_full_screen(!windowed);
        let mut app = shell::app(windowed);
        shell::play(app.world_mut(), game, sounds);
        app
    };
    app.insert_resource(measured);
    if hidden {
        app.add_systems(Update, (before, advance_hidden, after).chain());
    } else {
        app.add_systems(Update, before.before(advance))
            .add_systems(Update, after.after(advance));
    }
    app.run();
}

fn without_window(game: Game) -> App {
    let mut app = App::new();
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..default()
    });
    app.add_plugins((
        plugins.disable::<WinitPlugin>(),
        ScheduleRunnerPlugin::run_loop(Duration::ZERO),
        screen::plugin,
    ));
    let format = TextureFormat::Rgba8UnormSrgb;
    let target = Image::new_target_texture(SCREEN[0], SCREEN[1], format, None);
    let target = app.world_mut().resource_mut::<Assets<Image>>().add(target);
    let screen = Screen::new(app.world_mut(), RenderTarget::Image(target.into()));
    app.insert_resource(screen)
        .insert_resource(Playing(game))
        .insert_resource(Frame {
            picture: draw::Image::new(1, 1),
            colours: vec![[0; 3]; 256],
            zoom: 1,
        });
    app
}

/// What `advance` does, for a screen that is always 1/60 s later.
fn advance_hidden(mut playing: ResMut<Playing>, mut frame: ResMut<Frame>) {
    let game = &mut playing.0;
    let (picture, zoom) = game.camera.fit(SCREEN);
    game.update(1.0 / 60.0, Held::default());
    shell::draw_into(game, &mut frame, picture, zoom);
}

/// As much as the level allows: 100 walkers, some of them digging, and water up to the limit.
fn crowd(game: &mut Game) {
    // Two crates below the ledge soften the impact of the walkers.
    game.camera.at = [0, 352];
    game.command(Command::Press(Button::Crate));
    for y in [624, 596] {
        game.point(Some([376, y - 352]));
        game.command(Command::Use);
        for _ in 0..90 {
            game.update(1.0 / 60.0, Held::default());
        }
    }
    game.camera.at = [328, 200];
    game.command(Command::Press(Button::Pour));
    for i in 0..500 {
        // Rows of drops above the pool and the meadow behind it.
        game.point(Some([740 + i % 12 * 40, 60 + i / 12 % 4 * 40]));
        game.command(Command::Use);
        game.update(1.0 / 60.0, Held::default());
    }
    game.command(Command::Leave);
    game.point(None);
    for _ in 0..100 {
        game.command(Command::Press(Button::Spawn));
        for _ in 0..15 {
            game.update(1.0 / 60.0, Held::default());
        }
    }
    game.command(Command::Press(Button::Dig));
    let walks = |w: &&sim::Walker| w.state == State::Walk;
    let diggers: Vec<_> = game.sim().walkers().iter().filter(walks).collect();
    let pixels: Vec<[i32; 2]> = diggers
        .iter()
        .step_by(4)
        .map(|w| game.camera.pixel(game.sim().walker_pose(w).translation))
        .collect();
    for pixel in pixels.into_iter().take(20) {
        game.camera.show(pixel, 60);
        let at = game.camera.at;
        game.point(Some([pixel[0] - at[0], pixel[1] - at[1]]));
        game.command(Command::Use);
    }
    game.point(None);
    game.command(Command::Leave);
    game.camera.at = [0, 200];
}

fn before(mut playing: ResMut<Playing>, mut measured: ResMut<Measured>, time: Res<Time<Real>>) {
    let game = &mut playing.0;
    measured.frame += 1;
    let frame = measured.frame;
    if frame > OPENING {
        measured.between.push(time.delta_secs_f64() * 1000.0);
    }
    if frame > OPENING + PART {
        // From one side of the level to the other and back.
        let way = (frame % 60) as i32 * 10;
        game.camera.at[0] = if way < 300 { way } else { 600 - way };
    }
    if frame.is_multiple_of(40) {
        game.command(Command::Press(Button::Spawn));
        game.command(Command::Press(Button::Fire));
    }
    measured.started = Instant::now();
}

fn after(
    playing: Res<Playing>,
    mut measured: ResMut<Measured>,
    window: Option<Single<&Window>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let needed = measured.started.elapsed().as_secs_f64() * 1000.0;
    if measured.frame > OPENING {
        measured.needed.push(needed);
    }
    // After the last measured frame only the picture is missing.
    if measured.needed.len() != PARTS.len() * PART {
        return;
    }
    let sim = playing.0.sim();
    println!(
        "{:?}, {} walkers, {} drops, tick {}",
        window.as_ref().map(|w| w.physical_size()),
        sim.walkers().len(),
        sim.liquid().positions().len(),
        sim.tick()
    );
    for (i, part) in PARTS.iter().enumerate() {
        let part_of = |times: &[f64]| times[i * PART..(i + 1) * PART].to_vec();
        for (name, mut times) in [
            ("between frames", part_of(&measured.between)),
            ("game's work", part_of(&measured.needed)),
        ] {
            times.sort_by(f64::total_cmp);
            let late = times.iter().filter(|t| **t > 25.0).count();
            println!(
                "{part}, {name}: median {:.2} ms, p99 {:.2} ms, longest {:.2} ms, {late} over 25 ms",
                times[PART / 2],
                times[PART * 99 / 100],
                times[PART - 1]
            );
        }
    }
    let Some(path) = measured.picture.take().filter(|_| window.is_some()) else {
        exit.write(AppExit::Success);
        return;
    };
    // Taking a picture holds up a frame for about 50 ms, so it comes after the measurement.
    let end = move |shot: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
        write(&shot.image, &path);
        exit.write(AppExit::Success);
    };
    commands.spawn(Screenshot::primary_window()).observe(end);
}

fn write(image: &Image, path: &PathBuf) {
    let picture = image
        .clone()
        .try_into_dynamic()
        .expect("a picture")
        .to_rgb8();
    let file = std::fs::File::create(path).expect("writing the picture");
    let mut encoder = png::Encoder::new(file, picture.width(), picture.height());
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("writing the picture");
    writer
        .write_image_data(&picture)
        .expect("writing the picture");
}
