//! Writes pictures of the tool strip for judging it, as large as on a screen, without a window:
//! the icons in grey without a label, and the strip with all 21 planned controls. The answers for
//! the icons are in a text file of their own.
//!
//! `cargo run --release -p game --example strip_pictures -- <folder>`

use draw::Image;
use game::library::Library;
use game::strip::{self, Button, Control, Kind, Layout, Look, Sign, Strip};
use std::path::{Path, PathBuf};

/// Screen pixels for each art pixel, at 1920 × 1080 and at 3440 × 1440.
const ZOOM: usize = 2;
/// Width of the picture at 1920 × 1080.
const WIDTH: usize = 960;
/// An order in which the neighbours of the strip do not stand together.
const ORDER: [usize; 14] = [6, 0, 12, 8, 3, 10, 5, 1, 13, 7, 2, 11, 4, 9];

fn main() {
    let folder = std::env::args().nth(1);
    let folder = PathBuf::from(folder.expect("the folder for the pictures"));
    std::fs::create_dir_all(&folder).expect("the folder for the pictures");
    let library = Library::find().unwrap_or_else(|e| panic!("{e}"));
    icons(&library, &folder);
    all_controls(&library, &folder);
}

/// Each icon on its ground, without its key. The place in the picture is its number.
fn icons(library: &Library, folder: &Path) {
    let buttons = ORDER.map(|i| Button::ALL[i]);
    let mut picture = Image::new(7 * 60, 2 * 80);
    let mut answers = String::from("The icons from left to right, first the upper row:\n\n");
    for (i, button) in buttons.into_iter().enumerate() {
        let control = Control {
            key: "",
            ..button.control(Look::Idle, false)
        };
        // A strip with this control alone, cut out around it.
        let controls = [control];
        let mut strip = Image::new(WIDTH, 76);
        draw(library, &mut strip, &controls, Sign::None, "");
        let [x, _] = Layout::of(WIDTH as i32, &[(control.kind, false)]).controls()[0];
        let part = strip.crop(x - 12, 0, 60, 76);
        picture.draw(&part, (i % 7 * 60) as i32, (i / 7 * 80) as i32);
        answers += &format!("{}. {}\n", i + 1, button.label());
    }
    write(library, folder, "icons-without-labels", &picture, true);
    std::fs::write(folder.join("icons-answers.txt"), answers).expect("writing the answers");
}

/// Ten skills, six tools, and time and the menu. What has no icon yet shows its bare ground.
fn all_controls(library: &Library, folder: &Path) {
    let bare = |kind| Control {
        kind,
        icon: None,
        key: "",
        left: None,
        apart: false,
        look: Look::Idle,
        focused: false,
    };
    let of = |kind: Kind| {
        let all = Button::ALL.map(|b| b.control(Look::Idle, false));
        all.into_iter().filter(move |c| c.kind == kind)
    };
    let mut controls: Vec<Control> = of(Kind::Skill).collect();
    controls.resize(10, bare(Kind::Skill));
    controls.extend(of(Kind::Tool));
    controls.push(Control {
        apart: true,
        ..bare(Kind::Tool)
    });
    controls.extend(of(Kind::Game));
    for (i, control) in controls[..10].iter_mut().enumerate() {
        control.left = Some([5, 12, 3, 0, 8, 2, 20, 1, 4, 10][i]);
    }
    controls[1].look = Look::Selected;
    controls[1].focused = true;
    controls[2].focused = true;
    controls[3].look = Look::Unavailable;
    controls[10].look = Look::Limit;
    controls[12].look = Look::Selected;
    controls[14].look = Look::Unavailable;
    controls[17].look = Look::Unavailable;
    let text = "Bridge: click on a walker.";
    let mut picture = Image::new(WIDTH, 110);
    picture.px.fill(1);
    draw(library, &mut picture, &controls, Sign::None, text);
    write(library, folder, "all-21-controls", &picture, false);
    // As narrow as on the Smart Pro, where the rows are low.
    let mut picture = Image::new(640, 130);
    picture.px.fill(1);
    draw(library, &mut picture, &controls, Sign::None, text);
    write(library, folder, "all-21-controls-narrow", &picture, false);
}

fn draw(library: &Library, to: &mut Image, controls: &[Control], sign: Sign, text: &str) {
    let strip = Strip {
        counts: [61, 24, 3],
        controls,
        sign,
        text,
        slow: !text.is_empty(),
    };
    strip::draw(to, library, &strip);
}

/// In both colourways, in grey, and in colour unless only grey is wanted.
fn write(library: &Library, folder: &Path, name: &str, picture: &Image, only_grey: bool) {
    let picture = picture.enlarged(ZOOM);
    for (colourway, light) in ["dusk", "moonlight"].into_iter().enumerate() {
        let colours = library.colours(colourway, 0, 0.0);
        if !only_grey {
            save(folder, &format!("{name}-{light}"), &picture, |n| colours[n]);
        }
        let grey = |n: usize| [(palette::luminance(colours[n]).powf(1.0 / 2.2) * 255.0) as u8; 3];
        save(folder, &format!("{name}-{light}-grey"), &picture, grey);
    }
}

fn save(folder: &Path, name: &str, picture: &Image, colour: impl Fn(usize) -> [u8; 3]) {
    let path = folder.join(format!("{name}.png"));
    let file = std::fs::File::create(path).expect("writing a picture");
    let mut encoder = png::Encoder::new(file, picture.w as u32, picture.h as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("writing a picture");
    let numbers = picture.px.iter().map(|n| usize::from(*n));
    let rgb: Vec<u8> = numbers.flat_map(colour).collect();
    writer.write_image_data(&rgb).expect("writing a picture");
}
