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
    /// The tick reached in each frame, and the time that its ticks took.
    work: Vec<(u32, f64)>,
}

/// The scene waits at tick 0 during the warm-up, so the measured minute holds all 3,600 ticks.
pub fn plugin(trace: PathBuf) -> impl Fn(&mut App) + Send + Sync + 'static {
    move |app| {
        app.world_mut().resource_mut::<Scene>().hashes = Some(vec![]);
        app.insert_resource(Gate {
            trace: trace.clone(),
            warm_up: 0.0,
            intervals: vec![],
            work: vec![],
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
        let start = std::time::Instant::now();
        scene.advance(interval);
        gate.work
            .push((scene.sim.tick, start.elapsed().as_secs_f64() * 1000.0));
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
    // Which ticks came just before each long interval, and what they cost.
    let mut before = 0;
    let mut doubles = 0;
    for (frame, &(tick, cost)) in gate.work.iter().enumerate() {
        doubles += u32::from(tick - before > 1);
        if let Some(next) = gate
            .intervals
            .get(frame + 1)
            .filter(|ms| **ms > LONG_FRAME_MS)
        {
            println!(
                "F3 long: {next:.2} ms after ticks {before} to {tick}, which took {cost:.2} ms"
            );
        }
        before = tick;
    }
    println!("F3 frames that ran more than one tick: {doubles}");
    let mut sorted = gate.intervals.clone();
    sorted.sort_by(f64::total_cmp);
    let long = sorted.iter().filter(|ms| **ms > LONG_FRAME_MS).count();
    let at = |share: f64| sorted[((FRAMES as f64 * share).ceil() as usize).max(1) - 1];
    let native = system == "Wayland" && adapter.name.contains("B50");
    let screen = size == UVec2::new(3440, 1440);
    // Bevy reports the refresh rate of every monitor, and this machine has one.
    let sixty = monitors.iter().any(|m| {
        m.refresh_rate_millihertz
            .is_some_and(|rate| (59_000..=61_000).contains(&rate))
    });
    let pass = long <= LONG_FRAMES_ALLOWED && native && screen && sixty;
    println!(
        "F3 {}  {FRAMES} frames: {long} longer than {LONG_FRAME_MS} ms, p50 {:.2} ms, p99 {:.2} ms, \
         max {:.2} ms  (limit: at most {LONG_FRAMES_ALLOWED}, Wayland, B50, 3440 x 1440 at 60 Hz)",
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
