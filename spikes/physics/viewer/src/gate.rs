//! Gate F3: frame intervals of the reference scene in fullscreen, and the proof of what ran it.

use crate::Scene;
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{Monitor, PrimaryWindow, RawHandleWrapper};
use std::path::PathBuf;

const WARM_UP_SECONDS: f64 = 5.0;
const FRAMES: usize = 3600;
pub const TICKS: u32 = 3600;
const LONG_FRAME_MS: f64 = 25.0;
const LONG_FRAMES_ALLOWED: usize = 18;

#[derive(Resource)]
struct Gate {
    trace: PathBuf,
    warm_up: f64,
    intervals: Vec<f64>,
}

/// The scene waits at tick 0 during the warm-up, so the measured minute holds all 3,600 ticks.
pub fn plugin(trace: PathBuf) -> impl Fn(&mut App) + Send + Sync + 'static {
    move |app| {
        app.world_mut().resource_mut::<Scene>().hashes = Some(vec![]);
        app.insert_resource(Gate {
            trace: trace.clone(),
            warm_up: 0.0,
            intervals: vec![],
        })
        .add_systems(Update, measure.before(crate::draw::DrawSet));
    }
}

/// `Time<Real>` advances by the interval between the moments at which the renderer has handed a
/// frame to the display queue.
fn measure(
    mut gate: ResMut<Gate>,
    mut scene: ResMut<Scene>,
    time: Res<Time<Real>>,
    adapter: Res<RenderAdapterInfo>,
    window: Single<(&Window, &RawHandleWrapper), With<PrimaryWindow>>,
    monitors: Query<&Monitor>,
    mut exit: MessageWriter<AppExit>,
) {
    let interval = time.delta_secs_f64();
    if gate.warm_up < WARM_UP_SECONDS {
        gate.warm_up += interval;
        return;
    }
    if gate.intervals.len() < FRAMES {
        gate.intervals.push(interval * 1000.0);
    }
    if scene.sim.tick < TICKS {
        scene.advance(interval);
    }
    if gate.intervals.len() < FRAMES || scene.sim.tick < TICKS {
        return;
    }

    let (window, handle) = *window;
    let display = format!("{:?}", handle.get_display_handle());
    let system = display.split('(').next().unwrap_or_default();
    let size = window.physical_size();
    println!("F3 display system: {system}");
    println!(
        "F3 window: {} x {}, {:?}, {:?}",
        size.x, size.y, window.mode, window.present_mode
    );
    for monitor in &monitors {
        println!(
            "F3 monitor: {} x {}, {:?} mHz",
            monitor.physical_width, monitor.physical_height, monitor.refresh_rate_millihertz
        );
    }
    println!(
        "F3 adapter: {}, {:?}, driver {} {}",
        adapter.name, adapter.backend, adapter.driver, adapter.driver_info
    );
    let mut sorted = gate.intervals.clone();
    sorted.sort_by(f64::total_cmp);
    let long = sorted.iter().filter(|ms| **ms > LONG_FRAME_MS).count();
    let at = |share: f64| sorted[((FRAMES as f64 * share).ceil() as usize).max(1) - 1];
    let native = system == "Wayland" && adapter.name.contains("B50");
    let screen = size == UVec2::new(3440, 1440);
    let pass = long <= LONG_FRAMES_ALLOWED && native && screen;
    println!(
        "F3 {}  {FRAMES} frames: {long} longer than {LONG_FRAME_MS} ms, p50 {:.2} ms, p99 {:.2} ms, \
         max {:.2} ms  (limit: at most {LONG_FRAMES_ALLOWED}, Wayland, B50, 3440 x 1440)",
        if pass { "PASS" } else { "FAIL" },
        at(0.5),
        at(0.99),
        at(1.0),
    );
    let pass = scene.save_hashes(&gate.trace) && pass;
    exit.write(if pass {
        AppExit::Success
    } else {
        AppExit::error()
    });
}
