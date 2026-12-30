//! Task 4.2: draws a walker, dug ground and liquid through Bevy without a window, checks every
//! pixel against the colours of the palette, and writes the pictures.
//!
//! `cargo run --release -p game --example first_picture -- <folder>`

use bevy::app::ScheduleRunnerPlugin;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use game::library::Library;
use game::painter::{Painter, View};
use game::screen::{self, Frame, Screen};
use palette::Colour;
use sim::{Action, Simulation, sandbox};
use std::path::{Path, PathBuf};
use std::time::Duration;

const SIZE: [usize; 2] = [860, 360];
const ZOOM: u32 = 4;
/// Meadow, catapult and pool.
const CAMERA: [i32; 2] = [560, 470];

/// The pictures still to take: name, colours, and the picture of numbers.
#[derive(Resource)]
struct Shots {
    folder: PathBuf,
    left: Vec<(String, Vec<Colour>)>,
    target: Handle<Image>,
    wait: u32,
    wrong: usize,
}

fn main() {
    let folder = std::env::args()
        .nth(1)
        .expect("the folder for the pictures");
    let library = Library::find().unwrap_or_else(|e| panic!("{e}"));
    let level = sandbox::level();
    let mut sim = Simulation::new(&level, 0, 4);
    let mut painter = Painter::new(&library, &sim);
    for tick in 0..960 {
        let actions = match tick {
            _ if tick % 40 == 0 && tick < 600 => vec![Action::Spawn],
            700 => vec![Action::Carve {
                x: 420,
                y: 200,
                radius: 14,
            }],
            710 => vec![Action::Carve {
                x: 640,
                y: 212,
                radius: 9,
            }],
            _ => vec![],
        };
        sim.step(&actions);
    }
    let mut picture = draw::Image::new(SIZE[0], SIZE[1]);
    let scenery = library.scenery(level.name);
    painter.paint(
        &mut picture,
        &library,
        &View {
            sim: &sim,
            run: 0,
            camera: CAMERA,
            scenery,
            fallen: &vec![false; scenery.len()],
            ghosts: &[],
            pieces: &[],
            lit: None,
        },
    );
    // The still picture and 1.4 seconds later, when every range of the liquid has moved.
    let mut left = vec![];
    for colourway in 0..library.colourways() {
        for ms in [2200, 3600] {
            let name = format!("{}-{ms}", library.colourway_name(colourway));
            left.push((name, library.colours(colourway, ms * 1_000_000, 1.0)));
        }
    }

    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>(),
        ScheduleRunnerPlugin::run_loop(Duration::from_millis(5)),
        screen::plugin,
    ));
    let (w, h) = (SIZE[0] as u32 * ZOOM, SIZE[1] as u32 * ZOOM);
    let target = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
    let target = app.world_mut().resource_mut::<Assets<Image>>().add(target);
    let screen = Screen::new(app.world_mut(), RenderTarget::Image(target.clone().into()));
    app.insert_resource(screen)
        .insert_resource(Frame {
            picture,
            colours: left[0].1.clone(),
            zoom: ZOOM,
        })
        .insert_resource(Shots {
            folder: folder.into(),
            left,
            target,
            wait: 60,
            wrong: 0,
        })
        .add_systems(Update, shoot)
        .run();
}

/// Takes one picture after the other. Each needs some frames until the card has drawn it.
fn shoot(
    mut commands: Commands,
    mut shots: ResMut<Shots>,
    mut frame: ResMut<Frame>,
    mut exit: MessageWriter<AppExit>,
) {
    if shots.wait > 0 {
        shots.wait -= 1;
        if shots.wait == 20 {
            commands
                .spawn(Screenshot::image(shots.target.clone()))
                .observe(keep);
        }
        return;
    }
    shots.left.remove(0);
    if let Some((_, colours)) = shots.left.first() {
        frame.colours.clone_from(colours);
        shots.wait = 40;
    } else if shots.wrong == 0 {
        exit.write(AppExit::Success);
    } else {
        exit.write(AppExit::error());
    }
}

fn keep(shot: On<ScreenshotCaptured>, frame: Res<Frame>, mut shots: ResMut<Shots>) {
    let (name, colours) = &shots.left[0];
    let data = shot.image.data.as_deref().unwrap_or_default();
    let (picture, zoom) = (&frame.picture, ZOOM as usize);
    let width = picture.w * zoom;
    let mut wrong = usize::from(data.len() != width * picture.h * zoom * 4);
    let mut rgb = vec![];
    for (i, pixel) in data.as_chunks::<4>().0.iter().enumerate() {
        let number = picture.px[i / width / zoom * picture.w + i % width / zoom];
        wrong += usize::from(pixel[..3] != colours[usize::from(number)]);
        rgb.extend(&pixel[..3]);
    }
    println!("{name}: {wrong} pixels differ from the palette");
    write(&shots.folder.join(format!("{name}.png")), width, &rgb);
    shots.wrong += wrong;
}

fn write(path: &Path, width: usize, rgb: &[u8]) {
    let file = std::fs::File::create(path).expect("writing a picture");
    let height = rgb.len() / 3 / width;
    let mut encoder = png::Encoder::new(file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("writing a picture");
    writer.write_image_data(rgb).expect("writing a picture");
}
