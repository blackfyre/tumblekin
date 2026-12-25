//! The time in which the game composes a picture, without a window.

use crate::library::Library;
use crate::play::{Command, Game, Held};
use crate::progress::Progress;
use crate::strip::Button;
use crate::{device, keep, ms};
use draw::Image;
use palette::Colour;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use stress::{Load, Summary};

const SCREEN: [usize; 2] = [1280, 720];
/// Pictures of one case, and the longest time for it.
const PICTURES: usize = 40;
/// Three loads, two zooms and two views, and one more view at full load.
const CASES: u32 = 14;
const EACH: Duration = Duration::from_secs(7);
/// Seconds of a picture at the lowest speed that has to hold.
const PICTURE: f64 = 1.0 / 26.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Still,
    Scrolling,
    /// Ground is removed every 4 ticks, so parts of it are painted again.
    Removing,
}

pub fn run(share: f64) -> Result<(), String> {
    println!("== 2. Drawing a picture for 1280 x 720, in ms ==");
    println!("Nothing is shown. The time to hand a picture to the screen is not measured.");
    println!("A picture may take 38.4 ms at 26 in a second, together with 2 or 3 ticks.");
    println!(
        "Water is what finding the liquid's pixels takes. It is part of the picture's time after each tick."
    );
    println!(
        "Colours: palette numbers become screen colours, with this program's own loop. The game leaves this to the graphics chip."
    );
    let start = Instant::now();
    let library = || Library::open(Path::new("assets/build"), None);
    library()?;
    println!("opening the art: {:.0} ms", ms(start.elapsed()));
    println!(
        "zoom view      walkers particles | median    99%    max | water | colours median  max | pictures | MHz"
    );
    let (mut progress, mut done) = (Progress::new(2), 0);
    for load in [Load::new(25, 0), Load::new(100, 0), Load::FULL] {
        for zoom in [2, 1] {
            let start = Instant::now();
            let mut game = Game::new(library()?, load.level(), PathBuf::new());
            game.set_cycling(true);
            teach(&mut game, load);
            let opened = ms(start.elapsed());
            let size = SCREEN.map(|side| side / zoom);
            game.camera.fit(size.map(|side| side as u32));
            if load == Load::FULL {
                let [w, h] = game.camera.size;
                println!(
                    "     (level opened in {opened:.0} ms; the view above the tool strip is {w} x {h} art pixels)"
                );
            }
            for way in [Way::Still, Way::Scrolling, Way::Removing] {
                if way != Way::Removing || load == Load::FULL {
                    case(&mut game, zoom, size, way, share, |pictures| {
                        let line = || {
                            format!(
                                "Drawing {} of {CASES}, picture {pictures} of {PICTURES}.",
                                done + 1
                            )
                        };
                        let part = pictures as f64 / PICTURES as f64;
                        progress.show(line, (f64::from(done) + part) / f64::from(CASES));
                    });
                    done += 1;
                    keep();
                }
            }
        }
    }
    progress.report();
    Ok(())
}

/// Teaches as many walkers to swim as the reference scene does, the way a player does it.
fn teach(game: &mut Game, load: Load) {
    game.command(Command::Press(Button::Swim));
    // From the last one backwards: those start in the pool.
    for _ in 0..load.walkers * 2 / 5 {
        game.command(Command::Choose { back: true });
        game.command(Command::Use);
    }
    game.update(1.0001 / 60.0, Held::default());
    // Puts the skill away again.
    game.command(Command::Leave);
}

/// `between` is called before each picture, outside the measured times, with their number so far.
fn case(
    game: &mut Game,
    zoom: usize,
    size: [usize; 2],
    way: Way,
    share: f64,
    mut between: impl FnMut(usize),
) {
    let mut picture = Image::new(size[0], size[1]);
    let mut screen = vec![0; SCREEN[0] * SCREEN[1]];
    // The pool, whose water is drawn wherever the view is.
    game.camera.show([400, 800], size[1] as i32);
    let mut held = Held::default();
    if way == Way::Removing {
        game.command(Command::Press(Button::Remove));
        held.using = true;
    }
    game.paint(&mut picture);
    let (mut paints, mut dry, mut colours) = (vec![], vec![], vec![]);
    let (mut across, start) = (1, Instant::now());
    while paints.len() < PICTURES && (paints.len() < 3 || start.elapsed() < EACH.mul_f64(share)) {
        between(paints.len());
        if way == Way::Removing {
            // Along the surface of the plain, in the middle of the view.
            game.camera.show([700, 880], size[1] as i32);
            let at = [660 + 4 * paints.len() as i32, 900];
            game.point(Some([0, 1].map(|i| at[i] - game.camera.at[i])));
        }
        // One tick for each picture. A little more than its length, so that it always comes.
        game.update(1.0001 / 60.0, held);
        if way == Way::Scrolling {
            let before = game.camera.at;
            game.camera.scroll([across, 0], None, PICTURE);
            if game.camera.at == before {
                across = -across;
                game.camera.scroll([across, 0], None, PICTURE);
            }
        }
        let from = Instant::now();
        game.paint(&mut picture);
        paints.push(ms(from.elapsed()));
        // The same tick and view again: everything but the search for the liquid's pixels, and
        // in a moving view but the background.
        let from = Instant::now();
        game.paint(&mut picture);
        dry.push(ms(from.elapsed()));
        let from = Instant::now();
        show(&picture, &game.colours(), zoom, &mut screen);
        colours.push(ms(from.elapsed()));
        std::hint::black_box(&screen);
    }
    let (paint, colour) = (Summary::of(&paints), Summary::of(&colours));
    let water = match way {
        Way::Still => format!("{:5.2}", paint.median - Summary::of(&dry).median),
        _ => "    -".into(),
    };
    println!(
        "{zoom:4} {:9} {:7} {:9} | {:6.2} {:6.2} {:6.2} | {water} | {:14.2} {:4.2} | {:8} | {}",
        format!("{way:?}"),
        game.sim().walkers().len(),
        game.sim().liquid().positions().len(),
        paint.median,
        paint.high,
        paint.most,
        colour.median,
        colour.most,
        paints.len(),
        device::megahertz(),
    );
}

/// Turns palette numbers into screen colours. Each art pixel covers `zoom` × `zoom` of them.
fn show(picture: &Image, colours: &[Colour], zoom: usize, screen: &mut [u32]) {
    let mut table = [0; 256];
    for (to, [r, g, b]) in table.iter_mut().zip(colours) {
        *to = u32::from_be_bytes([255, *r, *g, *b]);
    }
    let wide = picture.w * zoom;
    let rows = screen.chunks_exact_mut(wide * zoom);
    for (rows, art) in rows.zip(picture.px.chunks_exact(picture.w)) {
        let (first, others) = rows.split_at_mut(wide);
        for (to, n) in first.chunks_exact_mut(zoom).zip(art) {
            to.fill(table[usize::from(*n)]);
        }
        for row in others.chunks_exact_mut(wide) {
            row.copy_from_slice(first);
        }
    }
}
