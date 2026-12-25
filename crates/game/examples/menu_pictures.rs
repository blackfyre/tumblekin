//! Writes pictures of each page of the menu, of the tool strip, and of the pages for loading and for
//! a problem, at several sizes, in every colourway and in grey, without a window.
//!
//! `cargo run --release -p game --example menu_pictures -- <folder>`

use draw::Image;
use game::library::Library;
use game::pages::{self, Page, Step};
use game::play::{Command, Game, Held};
use game::settings::Store;
use game::strip::{Button, Layout};
use sim::Level;
use std::path::{Path, PathBuf};

const SCREENS: [[u32; 2]; 5] = [
    [1280, 400],
    [1280, 720],
    [1920, 1080],
    [3440, 1440],
    [3440, 400],
];

fn main() {
    let folder = std::env::args().nth(1).map(PathBuf::from);
    let folder = folder.expect("the folder for the pictures");
    for [w, h] in SCREENS {
        let name = |page: &str| format!("{w}x{h}-{page}");
        let shoot = |game: &mut Game, page: &str| shoot(game, &folder, [w, h], &name(page));
        let arrow = |game: &mut Game, times: u32| {
            for _ in 0..times {
                game.command(Command::Arrow([0, 1]));
            }
        };
        let mut game = start([w, h], false);
        game.open_menu_at_start();
        shoot(&mut game, "1-start");
        arrow(&mut game, 1);
        game.command(Command::Use);
        shoot(&mut game, "2-levels");
        game.command(Command::Leave);
        arrow(&mut game, 1);
        game.command(Command::Use);
        shoot(&mut game, "3-options");
        game.command(Command::Leave);
        arrow(&mut game, 1);
        game.command(Command::Use);
        shoot(&mut game, "4-controls");

        // Every value changed, and a system that asks for reduced motion.
        let mut game = start([w, h], true);
        game.open_menu_at_start();
        arrow(&mut game, 2);
        game.command(Command::Use);
        game.command(Command::Sound);
        game.command(Command::Screen);
        for left in [7, 10] {
            arrow(&mut game, 1);
            for _ in 0..left {
                game.command(Command::Arrow([-1, 0]));
            }
        }
        shoot(&mut game, "5-options-changed");

        // The strip in play, and the menu with a refusal.
        let mut game = start([w, h], false);
        for _ in 0..3 {
            game.command(Command::Press(Button::Spawn));
            run(&mut game, 40);
        }
        let size = size(&game).map(|v| v as i32);
        game.point(Some(Button::Menu.place(size)));
        shoot(&mut game, "6-strip");
        game.command(Command::Press(Button::Menu));
        arrow(&mut game, 6);
        game.command(Command::Use);
        shoot(&mut game, "7-in-a-level");

        // Play that does not keep up, beside a message of two lines, and no sound device.
        let mut game = start([w, h], false);
        game.no_sound_device();
        for _ in 0..40 {
            game.update(0.1, Held::default());
        }
        shoot(&mut game, "8-running-slow");
        game.command(Command::Press(Button::Menu));
        arrow(&mut game, 3);
        game.command(Command::Use);
        shoot(&mut game, "9-no-sound-device");

        let seconds = |seconds| Page::Loading {
            step: Step::Sound,
            seconds,
        };
        let file = "assets/build/lantern-falls/music.wav: The file is too short.";
        for (page, name) in [
            (seconds(0), "10-loading"),
            (seconds(12), "11-loading-longer"),
            (Page::Problem(file), "12-problem"),
        ] {
            let named = |page: &str| format!("{w}x{h}-{page}");
            let ([w, h], zoom) = pages::fit([w, h]);
            let mut picture = Image::new(w, h);
            page.draw(&mut picture, Some([w as i32 / 3, h as i32 / 3]));
            save(&folder, &named(name), &picture, zoom, &pages::colours());
        }
    }
}

fn start(screen: [u32; 2], less_motion: bool) -> Game {
    let library = Library::find().unwrap_or_else(|e| panic!("{e}"));
    // No folder is known, so the pictures do not depend on the player's files.
    let mut game = Game::new(library, Level::sandbox(), PathBuf::new());
    game.keep_settings(Store::open(None).0, less_motion);
    game.set_cycling(false);
    game.camera.fit(screen);
    game
}

fn run(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        game.update(1.0 / 60.0, Held::default());
    }
}

/// Width and height of the whole picture.
fn size(game: &Game) -> [usize; 2] {
    let [w, h] = game.camera.size;
    [w, h + Layout::new(w).height()].map(|v| v as usize)
}

/// Writes the picture in the size of the screen.
fn shoot(game: &mut Game, folder: &Path, screen: [u32; 2], name: &str) {
    let [w, h] = size(game);
    let (_, zoom) = game.camera.fit(screen);
    let mut picture = Image::new(w, h);
    let kept = game.settings().colourway;
    for (colourway, light) in ["dusk", "moonlight"].into_iter().enumerate() {
        game.set_colourway(colourway);
        game.paint(&mut picture);
        let colours = game.colours();
        save(folder, &format!("{name}-{light}"), &picture, zoom, &colours);
    }
    game.set_colourway(kept);
}

/// Writes a picture in its colours and in grey.
fn save(folder: &Path, name: &str, picture: &Image, zoom: u32, colours: &[[u8; 3]]) {
    let large = picture.enlarged(zoom as usize);
    write(folder, name, &large, |n| colours[n]);
    let grey = |n: usize| [(palette::luminance(colours[n]).powf(1.0 / 2.2) * 255.0) as u8; 3];
    write(folder, &format!("{name}-grey"), &large, grey);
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
