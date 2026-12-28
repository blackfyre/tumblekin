//! Measures what stays clearest: walkers, then the edges on which they walk, then the rest.
//! Lightness is CIE L*, from 0 for black to 100 for white, as the mean of an area.

use crate::{
    check::{MAIN, OUTLINE, Report},
    draw::{self, Grid, GroundArt},
    image::Image,
    model::{Collection, Library},
};
use palette::{Colour, Cycle, luminance};

/// Front walkers are at least so much lighter than the walkable edge.
const WALKER_OVER_EDGE: f64 = 15.0;
/// The walkable edge is at least so much lighter than the ground below it.
const EDGE_OVER_GROUND: f64 = 15.0;
/// The walkable edge is at least so much lighter than any area of the background.
const EDGE_OVER_BACKGROUND: f64 = 4.0;
/// Walkers of the back row are at least so much lighter than any area of the background.
const BACK_ROW_OVER_BACKGROUND: f64 = 5.0;

/// Side of the areas in which the background is measured, and the distance between two of them,
/// in art pixels.
const AREA: usize = 32;
const STEP: usize = 16;

/// Rows of the walkable edge, and rows of the ground below it, in cells from the surface. The
/// edge's picture ends after 6 cells, and the ground gets darker after 24.
const EDGE: [i32; 2] = [0, 2];
const GROUND: [i32; 2] = [6, 24];

/// The darker parts that a walker of the back row shows: light becomes main, main becomes shade,
/// and face and white become the face's shade.
const BACK_ROW: [(u8, u8); 4] = [(2, 3), (4, 2), (5, 6), (10, 6)];

fn lightness(colour: Colour) -> f64 {
    let y = f64::from(luminance(colour));
    if y > 216.0 / 24389.0 {
        116.0 * y.cbrt() - 16.0
    } else {
        y * 24389.0 / 27.0
    }
}

/// How often each palette number occurs. Transparent pixels do not count.
struct Count([u32; 256]);

impl Count {
    fn of(numbers: impl Iterator<Item = u8>) -> Count {
        let mut count = [0; 256];
        numbers.for_each(|n| count[usize::from(n)] += 1);
        count[0] = 0;
        Count(count)
    }

    fn total(&self) -> u32 {
        self.0.iter().sum()
    }

    /// The least and the greatest mean, over every position of every range. The ranges move at
    /// different speeds, so any two positions can meet.
    fn mean(&self, light: &[f64], cycles: &[Cycle]) -> [f64; 2] {
        let mut ends = [0.0; 2];
        let still = |n: usize| {
            !cycles
                .iter()
                .any(|c| (c.first..=c.last).contains(&(n as u8)))
        };
        for (n, count) in self.0.iter().enumerate().filter(|(_, count)| **count > 0) {
            if still(n) {
                ends.iter_mut()
                    .for_each(|sum| *sum += f64::from(*count) * light[n]);
            }
        }
        for cycle in cycles {
            let used = |n: &u8| self.0[usize::from(*n)] > 0;
            let own: Vec<u8> = (cycle.first..=cycle.last).filter(used).collect();
            if own.is_empty() {
                continue;
            }
            let sums = (0..u64::from(cycle.len())).map(|k| {
                own.iter()
                    .map(|n| {
                        f64::from(self.0[usize::from(*n)]) * light[usize::from(cycle.source(*n, k))]
                    })
                    .sum::<f64>()
            });
            let (least, most) = sums.fold((f64::MAX, 0.0f64), |(a, b), s| (a.min(s), b.max(s)));
            ends[0] += least;
            ends[1] += most;
        }
        ends.map(|sum| sum / f64::from(self.total().max(1)))
    }
}

/// The parts of flat ground: its walkable edge and what lies below.
fn ground(art: &GroundArt, hollow: u16) -> [Count; 2] {
    const TOP: i32 = 8;
    let mut g = Grid::new(512, TOP + 40);
    for y in TOP..g.h {
        for x in 0..g.w {
            let i = (y * g.w + x) as usize;
            g.now[i] = draw::DIGGABLE;
            g.start[i] = draw::DIGGABLE;
        }
    }
    g.settle(hollow);
    [EDGE, GROUND].map(|[from, to]| {
        let rows = (TOP + from) * art.scale..(TOP + to) * art.scale;
        Count::of(rows.flat_map(|y| {
            let g = &g;
            (0..g.w * art.scale).map(move |x| art.pixel(g, x, y).0)
        }))
    })
}

/// An area with its left top corner.
type Area = ([usize; 2], Count);

/// Areas of a layer that are not mostly transparent, with their left top corners.
fn areas(art: &Image) -> impl Iterator<Item = Area> {
    let corners = (0..=art.h.saturating_sub(AREA))
        .step_by(STEP)
        .flat_map(|y| {
            (0..=art.w.saturating_sub(AREA))
                .step_by(STEP)
                .map(move |x| [x, y])
        });
    corners.filter_map(|[x, y]| {
        let rows = y..(y + AREA).min(art.h);
        let row = |y: usize| &art.px[y * art.w + x..y * art.w + (x + AREA).min(art.w)];
        let count = Count::of(rows.flat_map(row).copied());
        (count.total() as usize * 2 >= AREA * AREA).then_some(([x, y], count))
    })
}

/// "Order of lightness" and "Background darker than play".
pub(crate) fn order(c: &Collection, lib: &Library, art: &GroundArt, r: &mut Report) {
    let Some(theme) = &c.theme else { return };
    let used = lib
        .walkers
        .iter()
        .find(|set| set.walkers.as_ref().is_some_and(|w| w.used_by_game));
    let Some((set, walk)) = used.and_then(|set| Some((set, set.source("walker.walk")?))) else {
        return;
    };
    let body = |change: &[(u8, u8)]| {
        let px = walk.frames.iter().flat_map(|f| &f.px);
        let shown = |n: u8| {
            change
                .iter()
                .find(|(from, _)| *from == n)
                .map_or(n, |(_, to)| *to)
        };
        Count::of(
            px.filter(|n| usize::from(**n) != OUTLINE)
                .map(|n| shown(*n)),
        )
    };
    let (front, back) = (body(&[]), body(&BACK_ROW));
    let [edge, below] = ground(art, theme.ground.hollow);
    let layers: Vec<(&str, Vec<Area>)> = theme
        .layers
        .iter()
        .filter_map(|l| {
            Some((
                l.id.as_str(),
                areas(c.source(&l.id)?.frames.first()?).collect(),
            ))
        })
        .collect();
    let cycles = c.cycles();
    for (name, colours) in &c.colourways {
        let light: Vec<f64> = colours.iter().map(|q| lightness(*q)).collect();
        let own = set
            .colourways
            .iter()
            .find(|(n, _)| theme.lights.get(name) == Some(n));
        let Some((_, own)) = own.filter(|(_, own)| own.len() > MAIN) else {
            continue;
        };
        let own: Vec<f64> = own.iter().map(|q| lightness(*q)).collect();
        let ([front, _], [back, _]) = (front.mean(&own, &[]), back.mean(&own, &[]));
        let ([dimmest, brightest], [_, below]) =
            (edge.mean(&light, &cycles), below.mean(&light, &cycles));
        let mut least = |what: &str, a: (&str, f64), b: (&str, f64), least: f64| {
            if a.1 - b.1 < least {
                r.problems.push(format!(
                    "{}: {what} in {name}: {} has a lightness of {:.1} and {} {:.1}, {least} more is required",
                    c.name, a.0, a.1, b.0, b.1
                ));
            }
        };
        let walkable = "the walkable edge";
        least(
            "walkers are not clear enough",
            ("the front row", front),
            (walkable, brightest),
            WALKER_OVER_EDGE,
        );
        least(
            "the edge is not clear enough",
            (walkable, dimmest),
            ("the ground below", below),
            EDGE_OVER_GROUND,
        );
        let mut lightest = (0.0, String::new());
        for (layer, areas) in &layers {
            for ([x, y], count) in areas {
                let [_, most] = count.mean(&light, &cycles);
                if most > lightest.0 {
                    lightest = (most, format!("{layer} at {x}, {y}"));
                }
            }
        }
        for role in ["liquid-shallow", "liquid-middle", "liquid-deep"] {
            let Some(role) = c.palette.role(role) else {
                continue;
            };
            let [_, most] =
                Count::of((role.first..=role.last).map(|n| n as u8)).mean(&light, &cycles);
            if most > lightest.0 {
                lightest = (most, format!("the range {}", role.name));
            }
        }
        let behind = (lightest.1.as_str(), lightest.0);
        least(
            "the background is too light",
            (walkable, dimmest),
            behind,
            EDGE_OVER_BACKGROUND,
        );
        least(
            "the background is too light",
            ("the back row", back),
            behind,
            BACK_ROW_OVER_BACKGROUND,
        );
        r.notes.push(format!(
            "{}: lightness in {name}: front row {front:.1}, back row {back:.1}, walkable edge {dimmest:.1}, ground {below:.1}, lightest background {:.1} ({})",
            c.name, lightest.0, lightest.1
        ));
    }
}
