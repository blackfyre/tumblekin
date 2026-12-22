//! Shows the reference scene in a window and measures the display (gate F3).
//!
//! The simulation decides nothing from the display: it only learns how many ticks to run.

mod draw;
mod gate;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{MonitorSelection, PresentMode, WindowMode};
use sim::pacer::Pacer;
use sim::{Simulation, scenes, simulation::Script};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The same number of threads as in the measurements of gate F2.
const THREADS: usize = 4;

const USAGE: &str = "usage: viewer                 play the scene in a window
       viewer gate <trace>    measure F3 in fullscreen, and write the state hashes for F1
       viewer trace <trace>   write the state hashes from a window, without measuring the display
       viewer shots <folder>  save pictures of the scene at fixed ticks";

#[derive(Resource)]
pub struct Scene {
    pub sim: Simulation,
    script: Script,
    pacer: Pacer,
    paused: bool,
    /// Whether terrain changed since it was last drawn.
    pub terrain_changed: bool,
    /// State hashes after each tick, only collected in gate mode.
    pub hashes: Option<Vec<u8>>,
}

impl Scene {
    fn new() -> Self {
        let (sim, script) = scenes::reference(THREADS);
        Self {
            sim,
            script,
            pacer: Pacer::default(),
            paused: false,
            terrain_changed: true,
            hashes: None,
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Writes the hashes of the script's ticks. Returns whether this succeeded.
    fn save_hashes(&mut self, file: &Path) -> bool {
        let mut hashes = self.hashes.take().unwrap_or_default();
        hashes.truncate(gate::TICKS as usize * 8);
        std::fs::write(file, hashes)
            .inspect_err(|e| eprintln!("writing the trace: {e}"))
            .is_ok()
    }

    fn tick(&mut self) {
        let actions = scenes::actions_at(&self.script, self.sim.tick);
        self.terrain_changed |= actions
            .iter()
            .any(|a| matches!(a, sim::Action::Carve { .. }));
        self.sim.step(&actions);
        if let Some(hashes) = &mut self.hashes {
            hashes.extend(self.sim.hash().to_le_bytes());
        }
    }

    /// Runs the ticks that are due after a frame of this length.
    pub fn advance(&mut self, frame_seconds: f64) {
        for _ in 0..self.pacer.ticks(frame_seconds) {
            self.tick();
        }
    }
}

/// Where to save pictures, and the ticks at which to take them.
#[derive(Resource)]
struct Shots {
    folder: PathBuf,
    ticks: Vec<u32>,
}

#[derive(Resource)]
struct TraceFile(PathBuf);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut app = App::new();
    // Without vertical sync, frames also continue while the screen sleeps or the window is hidden.
    let (mode, present_mode) = match args[..] {
        ["gate", _] => (
            WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            PresentMode::Fifo,
        ),
        [] => (WindowMode::Windowed, PresentMode::Fifo),
        ["trace", _] | ["shots", _] => (WindowMode::Windowed, PresentMode::AutoNoVsync),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Physics spike".into(),
            name: Some("physics-spike".into()),
            resolution: (1600, 800).into(),
            present_mode,
            mode,
            ..default()
        }),
        ..default()
    }))
    .insert_resource(Scene::new())
    .add_plugins(draw::plugin);
    match args[..] {
        ["gate", trace] => {
            app.add_plugins(gate::plugin(trace.into()));
        }
        ["trace", file] => {
            app.world_mut().resource_mut::<Scene>().hashes = Some(vec![]);
            app.insert_resource(TraceFile(file.into()));
            app.add_systems(Update, write_trace.before(draw::DrawSet));
        }
        ["shots", folder] => {
            // Before the breach: a throw. Then the breach, the flood, and later removals.
            let ticks = vec![119, 160, 890, 915, 1000, 1360, 2160];
            app.insert_resource(Shots {
                folder: folder.into(),
                ticks,
            });
            app.add_systems(Update, take_shots.before(draw::DrawSet));
        }
        _ => {
            app.add_systems(Update, play.before(draw::DrawSet));
        }
    }
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// Runs the scene in real time and handles the keys.
fn play(
    mut scene: ResMut<Scene>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *scene = Scene::new();
    }
    if keys.just_pressed(KeyCode::Space) {
        scene.paused = !scene.paused;
    }
    if !scene.paused {
        scene.advance(time.delta_secs_f64());
    } else if keys.just_pressed(KeyCode::ArrowRight) {
        scene.tick();
    }
}

/// Runs the scene in real time and writes the hashes of its 3,600 ticks for gate F1.
fn write_trace(
    mut scene: ResMut<Scene>,
    file: Res<TraceFile>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    if scene.sim.tick < gate::TICKS {
        scene.advance(time.delta_secs_f64());
    } else if scene.save_hashes(&file.0) {
        exit.write(AppExit::Success);
    } else {
        exit.write(AppExit::error());
    }
}

/// Runs one tick per frame and saves a picture at each listed tick, then closes the window.
fn take_shots(
    mut commands: Commands,
    mut scene: ResMut<Scene>,
    mut shots: ResMut<Shots>,
    mut wait: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    if *wait > 0 {
        // The picture shows the frame that is drawn after the request.
        *wait -= 1;
        return;
    }
    let Some(&next) = shots.ticks.first() else {
        exit.write(AppExit::Success);
        return;
    };
    if scene.sim.tick < next {
        scene.tick();
    }
    if scene.sim.tick >= next {
        let path = shots.folder.join(format!("tick-{next:04}.png"));
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        shots.ticks.remove(0);
        *wait = 20;
    }
}
