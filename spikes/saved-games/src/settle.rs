//! Question 5: a level built from the lasting part alone, beside the level as it went on.

use crate::Outcome;
use crate::session::Session;
use sim::save::File;
use sim::{Simulation, Vector};
use std::fs;

const TICKS: u32 = 60;
/// A crate that the original moves by less than this in the 60 ticks is at rest.
const REST: f32 = 0.5;

/// What stands in the ground, and must not: middles of crates and walkers, and particles.
fn in_ground(sim: &Simulation) -> [usize; 3] {
    let solid = |p: Vector| sim.terrain().solid_at(p);
    let crates = sim.crates().iter();
    let walkers = sim.walkers().iter();
    [
        crates
            .filter(|c| solid(sim.crate_pose(c).translation))
            .count(),
        walkers
            .filter(|w| solid(sim.walker_pose(w).translation))
            .count(),
        sim.liquid()
            .positions()
            .iter()
            .filter(|p| solid(**p))
            .count(),
    ]
}

/// Deepest that a corner of a crate lies in the ground, in whole cells.
fn deepest(sim: &Simulation) -> i32 {
    let mut deepest = 0;
    for item in sim.crates() {
        let pose = sim.crate_pose(item);
        for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let corner = pose.transform_point(Vector::new(x, y) * item.half);
            let free = |r: &i32| {
                let r = *r as f32;
                [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
                    .iter()
                    .any(|(x, y)| !sim.terrain().solid_at(corner + Vector::new(*x, *y)))
            };
            deepest = deepest.max((0..12).find(free).unwrap_or(12));
        }
    }
    deepest
}

fn middles(sim: &Simulation) -> Vec<Vector> {
    let poses = sim.crates().iter().map(|c| sim.crate_pose(c).translation);
    poses.collect()
}

fn centre(sim: &Simulation) -> Vector {
    let all = sim.liquid().positions();
    all.iter().copied().sum::<Vector>() / all.len().max(1) as f32
}

fn fastest(sim: &Simulation) -> f32 {
    let speeds = sim.liquid().velocities().iter().map(|v| v.length());
    speeds.fold(0.0, f32::max)
}

pub fn settle(session: &Session, moments: &[u32]) -> Outcome {
    for &tick in moments {
        let file = File::parse(&fs::read(session.file(tick, "b"))?)?;
        let (exact, waiting) = file.load(4)?;
        let (lasting, _) = file.load_lasting(4)?;
        println!("{} tick {tick}", session.name());
        compare(exact, lasting, |t| {
            if t == tick {
                waiting.clone()
            } else {
                session.actions(t)
            }
        });
    }
    Ok(())
}

/// Runs both for 60 ticks and prints how they differ.
fn compare(
    mut exact: Simulation,
    mut lasting: Simulation,
    actions: impl Fn(u32) -> Vec<sim::Action>,
) {
    let start = middles(&exact);
    let first = exact.tick();
    let on_foot: Vec<u32> = exact
        .walkers()
        .iter()
        .filter(|w| matches!(w.state, sim::State::Walk | sim::State::Stand))
        .map(|w| w.id)
        .collect();
    let (mut walker, mut shift, mut speed) = (0f32, 0f32, [0f32; 2]);
    let (mut resting, mut lost) = (vec![0f32; start.len()], [vec![], vec![]]);
    let (mut moved, mut apart) = (vec![0f32; start.len()], vec![0f32; start.len()]);
    for tick in first..first + TICKS {
        let actions = actions(tick);
        for (sim, lost) in [&mut exact, &mut lasting].into_iter().zip(&mut lost) {
            let report = sim.step(&actions);
            lost.extend(report.lost.iter().map(|loss| (loss.walker, loss.cause)));
        }
        let (a, b) = (middles(&exact), middles(&lasting));
        if a.len() == start.len() && b.len() == start.len() {
            for i in 0..start.len() {
                apart[i] = apart[i].max((a[i] - b[i]).length());
                moved[i] = moved[i].max((a[i] - start[i]).length());
                resting[i] = resting[i].max((b[i] - start[i]).length());
            }
        }
        for w in exact.walkers() {
            if let Some(other) = lasting.walkers().iter().find(|o| o.id == w.id) {
                walker = walker.max((w.feet - other.feet).length());
            }
        }
        shift = shift.max((centre(&exact) - centre(&lasting)).length());
        speed = [
            speed[0].max(fastest(&exact)),
            speed[1].max(fastest(&lasting)),
        ];
    }
    let at_rest = || (0..start.len()).filter(|i| moved[*i] < REST);
    let drift = at_rest().map(|i| resting[i]).fold(0.0, f32::max);
    let only = |a: &[(u32, sim::Cause)], b: &[(u32, sim::Cause)]| {
        let missing = a.iter().filter(|(id, _)| b.iter().all(|(o, _)| o != id));
        missing.copied().collect::<Vec<_>>()
    };
    let more = only(&lost[1], &lost[0]);
    let on_foot = more.iter().filter(|(id, _)| on_foot.contains(id)).count();
    println!(
        "  crates: {} at rest drift at most {drift:.3} cells; all {} differ by at most {:.2}, {} of them by more than 3",
        at_rest().count(),
        start.len(),
        apart.iter().copied().fold(0.0, f32::max),
        apart.iter().filter(|cells| **cells > 3.0).count(),
    );
    println!(
        "  walkers: feet differ by at most {walker:.2} cells. Lost: {} as it was, {} from the lasting part. Only there: {more:?}, {on_foot} of them on foot when saved. Only as it was: {:?}",
        lost[0].len(),
        lost[1].len(),
        only(&lost[0], &lost[1]),
    );
    println!(
        "  liquid: middle differs by at most {shift:.3} cells, fastest particle {:.0} and {:.0}, drained {} and {}",
        speed[0],
        speed[1],
        exact.liquid().drained(),
        lasting.liquid().drained(),
    );
    println!(
        "  after 60 ticks in the ground (crates, walkers, particles): {:?} and {:?}; deepest corner {} and {}; ground equal: {}; counts {:?} and {:?}",
        in_ground(&exact),
        in_ground(&lasting),
        deepest(&exact),
        deepest(&lasting),
        exact.terrain().cells() == lasting.terrain().cells(),
        counts(&exact),
        counts(&lasting),
    );
}

/// Walkers, rescued, lost, crates and particles.
pub fn counts(sim: &Simulation) -> [usize; 5] {
    [
        sim.walkers().len(),
        sim.rescued() as usize,
        sim.lost() as usize,
        sim.crates().len(),
        sim.liquid().positions().len(),
    ]
}

/// Goes on with a level that cannot be compared with anything, and says whether it holds.
pub fn watch(sim: &mut Simulation, what: &str) -> bool {
    let stand: Vec<u32> = sim
        .walkers()
        .iter()
        .filter(|w| matches!(w.state, sim::State::Walk | sim::State::Stand))
        .map(|w| w.id)
        .collect();
    let before = counts(sim);
    let mut lost = vec![];
    for _ in 0..TICKS {
        lost.extend(sim.step(&[]).lost);
    }
    let of_these = lost.iter().filter(|l| stand.contains(&l.walker)).count();
    let sunk = in_ground(sim);
    println!(
        "  {what}: counts {before:?} and after 60 ticks {:?}. Lost {}, {of_these} of the {} on foot. In the ground {sunk:?}",
        counts(sim),
        lost.len(),
        stand.len(),
    );
    of_these == 0 && sunk == [0; 3]
}
