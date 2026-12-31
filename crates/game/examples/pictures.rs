//! Writes pictures of the game for judging it, in both colourways and in grey, without a window.
//! `first_picture` shows that the screen gives the same pixels.
//!
//! `cargo run --release -p game --example pictures -- <folder>`

use draw::Image;
use game::library::Library;
use game::play::{Command, Game, Held};
use game::strip::{Button, Layout};
use sim::{Level, Material, State, Vector};
use std::path::{Path, PathBuf};

const TICK: f64 = 1.0 / 60.0;

fn main() {
    let folder = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("the folder for the pictures"),
    );
    play(&folder, [3440, 1440], "");
    play(&folder, [1920, 1080], "-at-1080");
    trial_swim(&folder, [1920, 1080], "-at-1080");
    trial_swim(&folder, [3440, 1440], "");
    trial_soft_landing(&folder, [1920, 1080], "-at-1080");
    trial_soft_landing(&folder, [3440, 1440], "");
    trial_tunnel(&folder, [1920, 1080], "-at-1080");
    trial_tunnel(&folder, [3440, 1440], "");
    broken_crate(&folder);
    open_bucket(&folder, [1920, 1080]);
    for (name, level) in [("12-landing", landing()), ("13-water", water())] {
        loss(&folder, name, level);
    }
}

/// Everything that a session shows, on a screen of this size.
fn play(folder: &Path, screen: [u32; 2], suffix: &str) {
    let mut game = start(folder, Level::sandbox());
    game.camera.fit(screen);
    let shoot = |game: &mut Game, name: &str| shoot(game, folder, &format!("{name}{suffix}"));

    game.point(Some([900, 300]));
    game.command(Command::Press(Button::Remove));
    shoot(&mut game, "01-start");
    way_down(&mut game);
    for _ in 0..12 {
        game.command(Command::Press(Button::Spawn));
        run(&mut game, 14);
    }
    for spot in [[460, 560], [470, 570], [480, 580], [492, 588]] {
        place(&mut game, spot);
    }
    run(&mut game, 240);
    shoot(&mut game, "02-walkers");

    // The catapult's poses, with walkers in the bucket.
    game.camera.show([1100, 600], 330);
    until(&mut game, 1500, |g| {
        let on_arm = |x: f32| (462.0..480.0).contains(&x);
        g.sim()
            .walkers()
            .iter()
            .filter(|w| on_arm(w.feet.x))
            .count()
            >= 4
    });
    shoot(&mut game, "03-loaded");
    game.command(Command::Press(Button::Fire));
    let raised = |g: &Game| g.sim().catapult_angle();
    until(&mut game, 60, |g| raised(g) > 0.5);
    shoot(&mut game, "04-released-1-swing");
    until(&mut game, 60, |g| raised(g) > 0.99);
    shoot(&mut game, "04-released-2-crossbar");
    until(&mut game, 60, |g| raised(g) < 0.91);
    shoot(&mut game, "04-released-3-bounce");
    until(&mut game, 200, |g| raised(g) < 0.5);
    shoot(&mut game, "04-released-4-way-down");
    until(&mut game, 600, |g| {
        let tension = g.sim().catapult().map_or(0.0, |c| c.tension());
        (0.4..0.6).contains(&tension)
    });
    shoot(&mut game, "05-winding");
    run(&mut game, 60);
    shoot(&mut game, "05-wound");

    // A highlighted walker, a refused skill and a selected tool.
    game.command(Command::Press(Button::Dig));
    let walks = |w: &&sim::Walker| w.state == State::Walk && w.feet.x > 200.0;
    let walker = game.sim().walkers().iter().find(walks).expect("a walker");
    let pixel = game
        .camera
        .pixel(game.sim().walker_pose(walker).translation);
    game.camera.show(pixel, 200);
    let at = game.camera.at;
    game.point(Some([pixel[0] - at[0], pixel[1] - at[1]]));
    shoot(&mut game, "06-highlighted");
    game.command(Command::Press(Button::Fire));
    game.command(Command::Press(Button::Fire));
    run(&mut game, 1);
    shoot(&mut game, "07-refused");

    // The limits, and a press that they refuse.
    for _ in 0..101 {
        game.command(Command::Press(Button::Spawn));
    }
    run(&mut game, 1);
    game.point(Some([800, 200]));
    shoot(&mut game, "08-limit");
    game.command(Command::Pause);
    let size = size(&game).map(|v| v as i32);
    game.point(Some(Button::Spawn.place(size)));
    shoot(&mut game, "09-paused");
    game.command(Command::Help);
    shoot(&mut game, "10-help");
}

/// The trial level for Swim at its start, and while its walkers cross the pool.
fn trial_swim(folder: &Path, screen: [u32; 2], suffix: &str) {
    let mut game = start(folder, sim::trial_swim::level());
    game.camera.fit(screen);
    shoot(&mut game, folder, &format!("14-trial-swim{suffix}"));
    game.command(Command::Press(Button::Swim));
    for _ in 0..10 {
        game.command(Command::Press(Button::Spawn));
        run(&mut game, 45);
        let newest = game.sim().walkers().last().expect("a walker");
        let pixel = game
            .camera
            .pixel(game.sim().walker_pose(newest).translation);
        place(&mut game, pixel);
        run(&mut game, 14);
    }
    game.point(None);
    shoot(&mut game, folder, &format!("15-swimmers{suffix}"));
}

/// The trial level for Soft landing at its start, and while walkers sink beside one that falls.
fn trial_soft_landing(folder: &Path, screen: [u32; 2], suffix: &str) {
    let mut game = start(folder, sim::trial_soft_landing::level());
    game.camera.fit(screen);
    shoot(&mut game, folder, &format!("17-trial-soft-landing{suffix}"));
    game.command(Command::Press(Button::SoftLanding));
    for i in 0..6 {
        game.command(Command::Press(Button::Spawn));
        run(&mut game, 25);
        if i != 2 {
            let newest = game.sim().walkers().last().expect("a walker");
            let pixel = game
                .camera
                .pixel(game.sim().walker_pose(newest).translation);
            place(&mut game, pixel);
        }
        run(&mut game, 14);
    }
    game.point(None);
    // The one without help is the third that falls.
    until(&mut game, 600, |g| {
        let mut walkers = g.sim().walkers().iter();
        walkers.any(|w| !w.can_land_softly() && w.feet.y < 360.0)
    });
    shoot(&mut game, folder, &format!("18-soft-landing{suffix}"));
}

/// The trial level for Tunnel at its start, with a walker on its way to the wall, and in the wall.
fn trial_tunnel(folder: &Path, screen: [u32; 2], suffix: &str) {
    let mut game = start(folder, sim::trial_tunnel::level());
    game.camera.fit(screen);
    shoot(&mut game, folder, &format!("19-trial-tunnel{suffix}"));
    for _ in 0..3 {
        game.command(Command::Press(Button::Spawn));
        run(&mut game, 45);
    }
    until(&mut game, 600, |g| g.sim().walkers()[0].feet.x > 230.0);
    game.command(Command::Press(Button::Tunnel));
    let first = &game.sim().walkers()[0];
    let pixel = game.camera.pixel(game.sim().walker_pose(first).translation);
    place(&mut game, pixel);
    game.point(None);
    run(&mut game, 10);
    shoot(&mut game, folder, &format!("20-tunnel-sign{suffix}"));
    run(&mut game, 130);
    shoot(&mut game, folder, &format!("21-tunnel{suffix}"));
}

/// Width and height of the whole picture.
fn size(game: &Game) -> [usize; 2] {
    let [w, h] = game.camera.size;
    [w, h + Layout::new(w).height()].map(|v| v as usize)
}

fn start(folder: &Path, level: Level) -> Game {
    let library = Library::find().unwrap_or_else(|e| panic!("{e}"));
    let mut game = Game::new(library, level, folder.join("replays"));
    game.camera.fit([3440, 1440]);
    game.set_cycling(false);
    game
}

/// A crate that falls below the raised arm of the sandbox, and stops it.
fn broken_crate(folder: &Path) {
    let mut game = start(folder, Level::sandbox());
    game.command(Command::Press(Button::Crate));
    place(&mut game, [932, 224]);
    game.camera.at = [100, 200];
    game.point(None);
    run(&mut game, 10);
    game.command(Command::Press(Button::Fire));
    let crates = game.sim().crates().len();
    until(&mut game, 1000, |g| g.sim().crates().len() < crates);
    for age in [0, 10, 20, 32] {
        shoot(&mut game, folder, &format!("11-broken-crate-{age:02}"));
        run(&mut game, if age == 20 { 12 } else { 10 });
    }
}

/// The bucket of the practice level with 10 walkers in it: closed, just opened, and while they walk
/// out.
fn open_bucket(folder: &Path, screen: [u32; 2]) {
    let mut level = Level::sandbox();
    level.walkers = (0..10)
        .map(|k| Vector::new(452.0 - 6.0 * k as f32, 220.0))
        .collect();
    let mut game = start(folder, level);
    game.camera.fit(screen);
    let kept = |g: &Game| {
        let walkers = g.sim().walkers().iter();
        walkers.filter(|w| g.sim().is_kept(w)).count()
    };
    until(&mut game, 600, |g| kept(g) == 10);
    let bucket = game.camera.pixel(Vector::new(470.0, 214.0));
    game.camera.show(bucket, 300);
    let at = game.camera.at;
    // The first message is over by then, so the strip shows what a click does.
    run(&mut game, 400);
    game.point(Some([bucket[0] - at[0], bucket[1] - at[1]]));
    shoot(&mut game, folder, "16-bucket-1-closed");
    game.click(size(&game).map(|v| v as i32));
    run(&mut game, 2);
    shoot(&mut game, folder, "16-bucket-2-open");
    run(&mut game, 50);
    shoot(&mut game, folder, "16-bucket-3-walking-out");
}

fn landing() -> Level {
    let mut level = Level::empty("landing", 1024, 512);
    level.ground = vec![(0..1024, 0..64, Material::Earth)];
    level.walkers = vec![Vector::new(200.0, 280.0)];
    level
}

/// A ceiling below the surface keeps a walker under water.
fn water() -> Level {
    let mut level = Level::empty("water", 1024, 512);
    let rock = Material::Rock;
    level.ground = vec![
        (0..1024, 0..64, Material::Earth),
        (150..158, 64..160, rock),
        (250..258, 64..160, rock),
        (172..236, 90..100, rock),
    ];
    level.liquid = sim::lattice(Vector::new(158.0, 64.0), 46, 40);
    let free = |p: &Vector| !((171.0..237.0).contains(&p.x) && (89.0..101.0).contains(&p.y));
    level.liquid.retain(free);
    level.walkers = vec![Vector::new(200.0, 79.0)];
    level
}

/// The end of a walker: its first and last frames, and the fade.
fn loss(folder: &Path, name: &str, level: Level) {
    let mut game = start(folder, level);
    game.camera.at = [0, 380];
    until(&mut game, 900, |g| g.sim().lost() == 1);
    let mut age = 0;
    for next in [10, 40, 74, 82, 90, 98, 105] {
        run(&mut game, next - age);
        age = next;
        shoot(&mut game, folder, &format!("{name}-{age:03}"));
    }
}

fn run(game: &mut Game, ticks: u32) {
    let end = game.sim().tick() + ticks;
    while game.sim().tick() < end {
        game.update(TICK, Held::default());
    }
}

fn until(game: &mut Game, most: u32, done: impl Fn(&Game) -> bool) {
    for _ in 0..most {
        if done(game) {
            return;
        }
        run(game, 1);
    }
    panic!("the scene never came");
}

/// Two crates below the ledge, which soften the impact of the walkers. Leaves the view and the
/// tool as they were.
fn way_down(game: &mut Game) {
    let view = game.camera.at;
    game.command(Command::Press(Button::Crate));
    for pixel in [[376, 624], [376, 596]] {
        place(game, pixel);
        run(game, 90);
    }
    game.camera.at = view;
    game.command(Command::Press(Button::Remove));
}

fn place(game: &mut Game, pixel: [i32; 2]) {
    game.camera.show(pixel, 60);
    let at = game.camera.at;
    game.point(Some([pixel[0] - at[0], pixel[1] - at[1]]));
    game.command(Command::Use);
    run(game, 1);
}

fn shoot(game: &mut Game, folder: &Path, name: &str) {
    let [w, h] = size(game);
    let mut picture = Image::new(w, h);
    for (colourway, light) in ["dusk", "moonlight"].into_iter().enumerate() {
        game.set_colourway(colourway);
        game.paint(&mut picture);
        let colours = game.colours();
        write(folder, &format!("{name}-{light}"), &picture, |n| colours[n]);
        let grey = |n: usize| [(palette::luminance(colours[n]).powf(1.0 / 2.2) * 255.0) as u8; 3];
        write(folder, &format!("{name}-{light}-grey"), &picture, grey);
    }
    game.set_colourway(0);
}

fn write(folder: &Path, name: &str, picture: &Image, colour: impl Fn(usize) -> [u8; 3]) {
    let path = folder.join(format!("{name}.png"));
    let file = std::fs::File::create(path).expect("writing a picture");
    let mut encoder = png::Encoder::new(file, picture.w as u32, picture.h as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("writing a picture");
    let numbers = picture.px.iter().map(|n| usize::from(*n));
    let rgb: Vec<u8> = numbers.flat_map(colour).collect();
    writer.write_image_data(&rgb).expect("writing a picture");
}
