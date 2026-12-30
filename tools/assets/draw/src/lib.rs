//! How ground and liquid become palette numbers. The asset tool draws its previews
//! with this code and the game draws its picture with it, so both look the same.

mod image;

use std::collections::BTreeSet;
use std::ops::Range;

pub use image::Image;

/// How ground looks below its edges.
#[derive(Debug, Clone)]
pub struct Ground {
    /// Cells below the surface for each darker step.
    pub shade_every: f32,
    pub shade_steps: u8,
    /// Darker steps for the wall that shows where ground has been removed, beside those of the
    /// ground at the same depth.
    pub back_steps: u8,
    /// Cells between the two sides of the widest hollow that shows this wall at the start.
    pub hollow: u16,
    /// Rows of cells that the mist covers at the bottom of a deadly hole.
    pub mist: u16,
}

#[derive(Debug, Clone)]
pub struct Liquid {
    pub threshold: f32,
    /// Cells for each tick above which liquid is drawn as foam.
    pub foam_speed: f32,
    /// Cells of depth for each of the three body ranges.
    pub band: f32,
}

pub const AIR: u8 = 0;
pub const DIGGABLE: u8 = 1;
pub const SOLID: u8 = 2;
pub const BRIDGE: u8 = 3;

/// The darker numbers that a walker of the crowd's back row shows: light becomes main, main becomes
/// shade, and face becomes the face's shade. White stays, because bubbles and drops warn the player.
/// Every walker set has these numbers.
pub const BACK_ROW: [(u8, u8); 3] = [(2, 3), (4, 2), (5, 6)];

/// Cells of ground and of air that the strips cover on each side.
pub const TOP: [i32; 2] = [6, 6];
pub const UNDER: [i32; 2] = [4, 8];
pub const SIDE: [i32; 2] = [2, 4];
/// Hollows with fewer rows of cells are only dips in a surface.
const DIP: usize = 8;
/// Darker steps for the grass on the far rim of a hole, which nobody can stand on.
const RIM_STEPS: i32 = 3;
/// Cells by which the far rim rises above the near one at most.
const RIM_RISE: i32 = 2;
/// Rows by which the surface over a deadly hole can lie above its lower rim.
const SLANT: i32 = 6;
/// Steps of its ramp that the mist uses, above the darkest one.
pub const MIST_STEPS: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Top,
    Under,
    Left,
    Right,
}

/// The terrain grid now and at the start of the level.
#[derive(Clone)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    pub now: Vec<u8>,
    pub start: Vec<u8>,
    /// 1 where a hollow of the start shows the wall behind it, otherwise 0.
    hollow: Vec<u8>,
    /// Distance to open air at the start of the level, in cells, up to 255.
    depth: Vec<u8>,
    /// For each column, the first row from which a fall ends below the level. Holes that are in
    /// `holes`, or that a bridge spans, are left out.
    drops: Vec<i32>,
    /// Cells that a walker can fall without harm. The game takes them from the simulation. Without
    /// them, as in the previews, only a hole without a floor counts as deadly.
    pub safe_fall: f32,
    /// Width of the widest hollow.
    widest: usize,
    holes: Vec<Hole>,
}

/// A hole in which a walker that steps off its lower rim is lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hole {
    pub columns: Range<i32>,
    /// The highest row of ground on the lower rim.
    pub top: i32,
    /// For each column the row of its floor, or the height of the level if it has none.
    floors: Vec<i32>,
    /// The row of the lowest floor.
    pub base: i32,
    /// Liquid covers the floor, so there is no mist.
    pub wet: bool,
}

impl Hole {
    /// The row of the floor below a cell of the hole.
    fn floor(&self, x: i32, y: i32) -> Option<i32> {
        let inside = self.columns.contains(&x) && y >= self.top;
        let floor = inside.then(|| self.floors[(x - self.columns.start) as usize]);
        floor.filter(|floor| y < *floor)
    }

    fn holds(&self, other: &Hole) -> bool {
        self.columns.start <= other.columns.start
            && other.columns.end <= self.columns.end
            && self.top <= other.top
            && other.base <= self.base
    }
}

impl Grid {
    pub fn new(w: i32, h: i32) -> Grid {
        let cells = vec![AIR; (w * h) as usize];
        Grid {
            w,
            h,
            now: cells.clone(),
            start: cells.clone(),
            hollow: cells.clone(),
            depth: cells,
            drops: vec![h; w as usize],
            safe_fall: f32::INFINITY,
            widest: 0,
            holes: vec![],
        }
    }

    /// Finds the hollows, which are at most `hollow` cells wide, and measures the depth of every
    /// cell. Call it once, when the start is known. Digging changes neither, so ground never
    /// changes its shade during play.
    pub fn settle(&mut self, hollow: u16) {
        self.widest = usize::from(hollow);
        self.find_hollows(self.widest);
        self.find_drops();
        // Two passes over the neighbours, with 5 for a side and 7 for a corner.
        const FAR: u32 = 5 * 255;
        let (w, h) = (self.w, self.h);
        let mut far: Vec<u32> = self
            .start
            .iter()
            .zip(&self.hollow)
            // The wall of a hollow is no open air, so the ground beside it is not lighter.
            .map(|(m, wall)| if *m == AIR && *wall == 0 { 0 } else { FAR })
            .collect();
        for back in [false, true] {
            for i in 0..w * h {
                let i = if back { w * h - 1 - i } else { i };
                let (x, y, way) = (i % w, i / w, if back { 1 } else { -1 });
                let mut best = far[i as usize];
                for (dx, dy, cost) in [(way, 0, 5), (-1, way, 7), (0, way, 5), (1, way, 7)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if ny < 0 {
                        // Above the level there is air.
                        best = best.min(cost);
                    } else if ny < h && (0..w).contains(&nx) {
                        best = best.min(far[(ny * w + nx) as usize] + cost);
                    }
                }
                far[i as usize] = best;
            }
        }
        self.depth = far.iter().map(|d| (d / 5).min(255) as u8).collect();
    }

    /// Finds the holes in which a fall is deadly, by the ground as it is now. Call it when `now`
    /// has changed. Returns the columns that look different, which have to be drawn again from
    /// top to bottom.
    pub fn find_drops(&mut self) -> Vec<i32> {
        let (mut holes, spanned) = self.find_holes();
        for hole in &mut holes {
            // Digging deeper does not dry it.
            let before = self.holes.iter().find(|old| old.columns == hole.columns);
            hole.wet = hole.base < self.h && before.is_some_and(|old| old.wet);
        }
        let mut changed: BTreeSet<i32> = BTreeSet::new();
        for hole in holes.iter().filter(|hole| !self.holes.contains(hole)) {
            changed.extend(hole.columns.clone());
        }
        for hole in self.holes.iter().filter(|hole| !holes.contains(hole)) {
            changed.extend(hole.columns.clone());
        }
        for x in 0..self.w {
            let known = |columns: &Range<i32>| columns.contains(&x);
            let first = if spanned
                .iter()
                .chain(holes.iter().map(|h| &h.columns))
                .any(known)
            {
                self.h
            } else {
                (0..self.h)
                    .rev()
                    .find(|y| self.ground(x, *y))
                    .map_or(0, |y| y + 1)
            };
            let old = &mut self.drops[x as usize];
            if *old != first {
                *old = first;
                changed.insert(x);
            }
        }
        self.holes = holes;
        changed.into_iter().collect()
    }

    pub fn holes(&self) -> &[Hole] {
        &self.holes
    }

    /// Notes which holes have liquid on their floor. Returns the columns that look different.
    pub fn flood(&mut self, wet: impl Fn(&Hole) -> bool) -> Vec<i32> {
        let mut changed = vec![];
        for hole in &mut self.holes {
            let now = hole.base < self.h && wet(hole);
            if hole.wet != now {
                hole.wet = now;
                changed.extend(hole.columns.clone());
            }
        }
        changed
    }

    /// Ground that carries for good. A bridge does not.
    fn ground(&self, x: i32, y: i32) -> bool {
        matches!(self.now(x, y), DIGGABLE | SOLID)
    }

    /// The deadly holes, and the columns of those that a bridge spans.
    fn find_holes(&self) -> (Vec<Hole>, Vec<Range<i32>>) {
        let (mut holes, mut spanned): (Vec<Hole>, Vec<Range<i32>>) = (vec![], vec![]);
        let w = self.w as usize;
        let solid = |cell: u8| matches!(cell, DIGGABLE | SOLID);
        for (y, row) in self.now.chunks(w).enumerate().skip(1) {
            let above = &self.now[(y - 1) * w..y * w];
            let mut left: Option<usize> = None;
            for x in (0..w).filter(|x| solid(row[*x])) {
                let side = left.replace(x);
                let Some(a) = side
                    .map(|x| x + 1)
                    .filter(|a| x > *a && x - a <= self.widest)
                else {
                    continue;
                };
                // Only from a surface can a walker step off.
                let steps = [!solid(above[a - 1]), !solid(above[x])];
                if steps == [false; 2] {
                    continue;
                }
                let columns = a as i32..x as i32;
                let Some(hole) = self.deadly(columns.clone(), y as i32, steps) else {
                    continue;
                };
                if holes.iter().any(|known| known.holds(&hole)) || spanned.contains(&columns) {
                    continue;
                }
                if self.spanned(&hole) {
                    spanned.push(columns);
                } else {
                    holes.push(hole);
                }
            }
        }
        (holes, spanned)
    }

    /// The hole between two sides, if a walker that steps off one of them is lost.
    fn deadly(&self, columns: Range<i32>, top: i32, steps: [bool; 2]) -> Option<Hole> {
        let floor = |x: i32| (top..self.h).find(|y| self.ground(x, *y)).unwrap_or(self.h);
        // It falls straight down beside the edge, until something carries one of its feet.
        let near = |x: [i32; 2]| {
            let near = x.into_iter().filter(|x| columns.contains(x));
            near.map(floor).min().unwrap_or(top)
        };
        let lands = [
            near([columns.start, columns.start + 1]),
            near([columns.end - 1, columns.end - 2]),
        ];
        let lost = |row: i32| row == self.h || (row - top) as f32 > self.safe_fall;
        if !(0..2).any(|i| steps[i] && lost(lands[i])) {
            return None;
        }
        let floors: Vec<i32> = columns.clone().map(floor).collect();
        let base = floors.iter().copied().max()?;
        Some(Hole {
            columns,
            top,
            floors,
            base,
            wet: false,
        })
    }

    /// A bridge covers every column of the hole. It rises by less than its length.
    fn spanned(&self, hole: &Hole) -> bool {
        let highest = (hole.top - hole.columns.len() as i32).max(0);
        hole.columns
            .clone()
            .zip(&hole.floors)
            .all(|(x, floor)| (highest..*floor).any(|y| self.now(x, y) == BRIDGE))
    }

    /// The row where a deadly fall from this cell ends, unless liquid covers it.
    fn mist_from(&self, x: i32, y: i32) -> Option<i32> {
        if let Some(hole) = self.holes.iter().find(|hole| hole.floor(x, y).is_some()) {
            return (!hole.wet).then_some(hole.base);
        }
        let open = (0..self.w).contains(&x) && y < self.h && y >= self.drops[x as usize];
        open.then_some(self.h)
    }

    /// The far rim whose highest cell is here belongs to a deadly hole. The surface can be a
    /// little higher there than on the lower rim.
    fn bare_rim(&self, x: i32, first: i32) -> bool {
        let below = |hole: &Hole| hole.floor(x, first.max(hole.top)).is_some();
        self.holes
            .iter()
            .any(|hole| hole.top <= first + SLANT && below(hole))
            || (0..self.w).contains(&x) && first >= self.drops[x as usize]
    }

    /// Marks the air of each row that has ground on both sides, close enough together.
    fn find_hollows(&mut self, most: usize) {
        self.hollow.fill(0);
        let w = self.w as usize;
        for (row, marks) in self.start.chunks(w).zip(self.hollow.chunks_mut(w)) {
            let mut left: Option<usize> = None;
            for x in (0..w).filter(|x| row[*x] != AIR) {
                if let Some(first) = left.map(|x| x + 1).filter(|first| x - first <= most) {
                    marks[first..x].fill(1);
                }
                left = Some(x);
            }
        }
        self.forget_dips();
    }

    /// Forgets hollows that are only dips in a surface. The grass in front hides their floor, so
    /// their wall would be a dark strip without a meaning.
    fn forget_dips(&mut self) {
        let (w, len) = (self.w as usize, self.hollow.len());
        let mut seen = vec![false; len];
        for first in 0..len {
            if self.hollow[first] == 0 || seen[first] {
                continue;
            }
            seen[first] = true;
            let (mut found, mut next) = (vec![first], 0);
            while let Some(&i) = found.get(next) {
                next += 1;
                let beside = [
                    (i % w > 0).then(|| i - 1),
                    (i % w + 1 < w).then_some(i + 1),
                    i.checked_sub(w),
                    Some(i + w).filter(|i| *i < len),
                ];
                for i in beside.into_iter().flatten() {
                    if self.hollow[i] != 0 && !seen[i] {
                        seen[i] = true;
                        found.push(i);
                    }
                }
            }
            // The search starts in the highest row.
            let lowest = found.iter().map(|i| i / w).max().unwrap_or(0);
            if lowest - first / w + 1 < DIP {
                found.into_iter().for_each(|i| self.hollow[i] = 0);
            }
        }
    }

    /// Air here shows the wall behind the ground.
    fn has_wall(&self, x: i32, y: i32) -> bool {
        self.start(x, y) == DIGGABLE || self.at(&self.hollow, x, y) != 0
    }

    fn at(&self, cells: &[u8], x: i32, y: i32) -> u8 {
        // Ground continues past the left, right and lower border, so it has no edge there.
        if y < 0 {
            return AIR;
        }
        let (x, y) = (x.clamp(0, self.w - 1), y.min(self.h - 1));
        cells[(y * self.w + x) as usize]
    }

    pub fn now(&self, x: i32, y: i32) -> u8 {
        self.at(&self.now, x, y)
    }

    pub fn start(&self, x: i32, y: i32) -> u8 {
        self.at(&self.start, x, y)
    }

    /// The border between two cells is as it was at the start.
    fn grown(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        [a, b]
            .iter()
            .all(|&(x, y)| self.now(x, y) == self.start(x, y))
    }
}

/// Four strips: top, underside, left and right.
pub type Strips = [Image; 4];

/// Everything that a theme supplies for ground.
pub struct GroundArt {
    pub scale: i32,
    pub diggable: Image,
    pub detail: Image,
    pub solid: Image,
    pub bridge: Image,
    pub grown: Strips,
    pub cut: Strips,
    /// Edges of masonry from the start of the level, and those that play uncovers.
    pub hard: Strips,
    pub bare: Strips,
    /// For each number, the next darker number of its ramp.
    pub shade: Vec<u8>,
    /// The ramp of the mist, which does not cycle.
    pub mist: Span,
    pub look: Ground,
}

/// Ordered 4 × 4 dither, from 0 to 1.
pub fn dither(x: i32, y: i32) -> f32 {
    const ORDER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (f32::from(ORDER[((y & 3) * 4 + (x & 3)) as usize]) + 0.5) / 16.0
}

impl GroundArt {
    fn darker(&self, mut n: u8, steps: i32) -> u8 {
        for _ in 0..steps {
            n = self.shade[usize::from(n)];
        }
        n
    }

    fn pattern(&self, material: u8, x: i32, y: i32) -> u8 {
        match material {
            DIGGABLE => match self.detail.tile(x, y) {
                0 => self.diggable.tile(x, y),
                n => n,
            },
            SOLID => self.solid.tile(x, y),
            _ => self.bridge.tile(x, y),
        }
    }

    fn strips(&self, material: u8, grown: bool) -> Option<&Strips> {
        match (material, grown) {
            (DIGGABLE, true) => Some(&self.grown),
            (DIGGABLE, false) => Some(&self.cut),
            (SOLID, true) => Some(&self.hard),
            (SOLID, false) => Some(&self.bare),
            _ => None,
        }
    }

    /// The palette number of one art pixel, and the edge that it belongs to.
    /// Number 0 leaves the picture behind it visible.
    pub fn pixel(&self, g: &Grid, x: i32, y: i32) -> (u8, Option<Side>) {
        let k = self.scale;
        let (cx, cy) = (x.div_euclid(k), y.div_euclid(k));
        let (ix, iy) = (x.rem_euclid(k), y.rem_euclid(k));
        let material = g.now(cx, cy);
        if material == AIR {
            self.air(g, x, y, (cx, cy), (ix, iy))
        } else {
            self.solid_pixel(g, x, y, (cx, cy), (ix, iy), material)
        }
    }

    fn solid_pixel(
        &self,
        g: &Grid,
        x: i32,
        y: i32,
        (cx, cy): (i32, i32),
        (ix, iy): (i32, i32),
        material: u8,
    ) -> (u8, Option<Side>) {
        let k = self.scale;
        // Top.
        if let Some(d) = (1..=TOP[1]).find(|d| g.now(cx, cy - d) == AIR) {
            let ground = (cx, cy - d + 1);
            let kind = g.now(ground.0, ground.1);
            if let Some(s) = self.strips(kind, g.grown(ground, (cx, cy - d))) {
                let n = s[0].tile(x, (TOP[0] + d - 1) * k + iy);
                if n != 0 {
                    return (n, Some(Side::Top));
                }
            }
        }
        // Sides. A step of one cell belongs to the surface above it and has none.
        for (dir, side) in [(-1, Side::Left), (1, Side::Right)] {
            let wall = |x: i32, y: i32| g.now(x, y) != AIR && g.now(x + dir, y) == AIR;
            for d in 1..=SIDE[1] {
                let edge = cx + dir * (d - 1);
                if g.now(cx + dir * d, cy) != AIR {
                    continue;
                }
                if wall(edge, cy - 1) || wall(edge, cy + 1) {
                    let kind = g.now(edge, cy);
                    if let Some(s) = self.strips(kind, g.grown((edge, cy), (edge + dir, cy))) {
                        let n = if dir < 0 {
                            s[2].tile((SIDE[0] + d - 1) * k + ix, y)
                        } else {
                            s[3].tile((SIDE[1] - d) * k + ix, y)
                        };
                        if n != 0 {
                            return (n, Some(side));
                        }
                    }
                }
                break;
            }
        }
        // Underside.
        if let Some(d) = (1..=UNDER[0]).find(|d| g.now(cx, cy + d) == AIR) {
            let ground = (cx, cy + d - 1);
            let kind = g.now(ground.0, ground.1);
            if let Some(s) = self.strips(kind, g.grown(ground, (cx, cy + d))) {
                let n = s[1].tile(x, (UNDER[0] - d) * k + iy);
                if n != 0 {
                    return (n, Some(Side::Under));
                }
            }
        }
        let n = self.pattern(material, x, y);
        if material == BRIDGE {
            return (n, None);
        }
        let mut steps = self.shade_steps(g, x, y);
        if material == SOLID {
            // Masonry is dark already. One step more, and its stones cannot be told apart.
            steps = steps.min(1);
        }
        (self.darker(n, steps), None)
    }

    /// Darker steps of ground so far below the surface.
    fn shade_steps(&self, g: &Grid, x: i32, y: i32) -> i32 {
        let k = self.scale;
        let depth = g.at(&g.depth, x.div_euclid(k), y.div_euclid(k));
        let steps = f32::from(depth) / self.look.shade_every + dither(x, y) - 0.5;
        (steps.floor() as i32).clamp(0, i32::from(self.look.shade_steps))
    }

    fn air(
        &self,
        g: &Grid,
        x: i32,
        y: i32,
        (cx, cy): (i32, i32),
        (ix, iy): (i32, i32),
    ) -> (u8, Option<Side>) {
        let k = self.scale;
        // Grass and crumbs above ground.
        if let Some(d) = (1..=TOP[0]).find(|d| g.now(cx, cy + d) != AIR) {
            let ground = (cx, cy + d);
            let kind = g.now(ground.0, ground.1);
            if let Some(s) = self.strips(kind, g.grown(ground, (cx, cy + d - 1))) {
                let n = s[0].tile(x, (TOP[0] - d) * k + iy);
                if n != 0 {
                    return (n, Some(Side::Top));
                }
            }
        }
        for (dir, side) in [(1, Side::Left), (-1, Side::Right)] {
            if let Some(d) = (1..=SIDE[0]).find(|d| g.now(cx + dir * d, cy) != AIR) {
                let ground = (cx + dir * d, cy);
                let kind = g.now(ground.0, ground.1);
                if let Some(s) = self.strips(kind, g.grown(ground, (ground.0 - dir, cy))) {
                    let n = if dir > 0 {
                        s[2].tile((SIDE[0] - d) * k + ix, y)
                    } else {
                        s[3].tile((SIDE[1] + d - 1) * k + ix, y)
                    };
                    if n != 0 {
                        return (n, Some(side));
                    }
                }
            }
        }
        // Roots and drips below ground.
        if let Some(d) = (1..=UNDER[1]).find(|d| g.now(cx, cy - d) != AIR) {
            let ground = (cx, cy - d);
            let kind = g.now(ground.0, ground.1);
            if let Some(s) = self.strips(kind, g.grown(ground, (cx, cy - d + 1))) {
                let n = s[1].tile(x, (UNDER[0] + d - 1) * k + iy);
                if n != 0 {
                    return (n, Some(Side::Under));
                }
            }
        }
        if let Some(n) = self.mist(g, x, y) {
            return (n, None);
        }
        if let Some(n) = self.far_rim(g, x, y) {
            return (n, None);
        }
        // A dark wall where ground has been removed, and behind a hollow of the start.
        if g.has_wall(cx, cy) {
            let n = self.diggable.tile(x, y);
            let steps = i32::from(self.look.back_steps) + self.shade_steps(g, x, y);
            return (self.darker(n, steps), None);
        }
        (0, None)
    }

    /// Faint mist at the bottom of a deadly hole. It thins out upwards in uneven wisps
    /// and never has a line, so that it looks neither like water nor like ground.
    fn mist(&self, g: &Grid, x: i32, y: i32) -> Option<u8> {
        let k = self.scale;
        let bottom = g.mist_from(x.div_euclid(k), y.div_euclid(k))?;
        if self.look.mist == 0 {
            return None;
        }
        // 0 at its upper end, 1 at the lowest floor.
        let rows = f32::from(self.look.mist) * k as f32;
        let thick = 1.0 - ((bottom * k - y) as f32 - 0.5) / rows;
        let (fx, fy) = (x as f32, y as f32);
        let wisps = (fx / 9.7 + fy / 5.3).sin() + (fx / 17.0 - fy / 7.9).sin();
        let most = f32::from(MIST_STEPS);
        let steps = (thick + 0.13 * wisps) * most + dither(x, y) - 0.5;
        let step = steps.floor().clamp(0.0, most) as u8;
        (step > 0).then(|| self.mist.0 + step.min(self.mist.1 - 1))
    }

    /// The upper end of the wall, as the far side of the hole: uneven, with dark grass.
    fn far_rim(&self, g: &Grid, x: i32, y: i32) -> Option<u8> {
        let k = self.scale;
        let (cx, cy) = (x.div_euclid(k), y.div_euclid(k));
        // The highest cell of the wall, if it is near and open.
        let first = (cy - TOP[1]..=cy + TOP[0] + RIM_RISE).find(|&row| {
            g.has_wall(cx, row) && !g.has_wall(cx, row - 1) && g.start(cx, row - 1) == AIR
        })?;
        if (first.min(cy)..=first.max(cy)).any(|row| g.now(cx, row) != AIR) {
            return None;
        }
        let deadly = g.bare_rim(cx, first);
        // Slow waves of different length, so that the rim does not look built.
        let wave = |every: f32| (x as f32 / every).sin();
        let rise = (wave(7.3) + wave(11.9) + wave(23.0) + 3.0) / 6.0 * (RIM_RISE * k) as f32;
        let row = y - first * k + rise.round() as i32;
        // Moved, so that the grass does not repeat that of the near side.
        let n = match deadly {
            // Nobody survives the step, so no grass invites it.
            true => 0,
            false => self.grown[0].get_across(x + 53, TOP[0] * k + row),
        };
        // Flowers have no darker step, and would shine in front of the dark.
        let flower = row < 0 && self.darker(n, 1) == n;
        match if flower { 0 } else { n } {
            0 if row >= 0 && !g.has_wall(cx, cy) => {
                let n = self.diggable.tile(x, y);
                Some(self.darker(n, i32::from(self.look.back_steps)))
            }
            0 => None,
            n => Some(self.darker(n, RIM_STEPS)),
        }
    }

    pub fn paint(&self, to: &mut Image, g: &Grid, x0: i32, y0: i32) {
        for y in 0..to.h as i32 {
            for x in 0..to.w as i32 {
                let (n, _) = self.pixel(g, x + x0, y + y0);
                if n != 0 {
                    to.set(x, y, n);
                }
            }
        }
    }
}

/// A drop of liquid. Position and speed are in cells and cells for each tick.
#[derive(Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub speed: f32,
}

/// Particles do not fill the last cells below an overhang.
pub const GAP: i32 = 2;

/// First entry and length of a palette role.
pub type Span = (u8, u8);

pub struct LiquidArt {
    pub scale: i32,
    pub kernel: Image,
    /// Pixels of the disc for each cell.
    pub kernel_scale: f32,
    /// Phase for each level position. 256 stands for one whole turn of a range.
    pub phase: Image,
    /// Shallow, middle and deep.
    pub bodies: [Span; 3],
    pub foam: Span,
    pub surface: Span,
    pub look: Liquid,
}

/// Working memory for drawing liquid. A caller that draws many pictures of one size
/// keeps it, because only the blocks that liquid touched are cleared and read again.
pub struct Canvas {
    w: usize,
    h: usize,
    sum: Vec<f32>,
    speed: Vec<f32>,
    /// Blocks of `BLOCK` × `BLOCK` pixels that hold liquid.
    touched: Vec<bool>,
    /// Runs of liquid from top to bottom, column by column.
    runs: Vec<Run>,
    /// Where the runs of each column start in `runs`.
    columns: Vec<usize>,
}

const BLOCK: usize = 32;

/// Liquid pixels of one column without a gap.
#[derive(Clone, Copy)]
struct Run {
    first: usize,
    end: usize,
    /// The row of the surface above it, once it is known.
    top: Option<usize>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas {
            w,
            h,
            sum: vec![0.0; w * h],
            speed: vec![0.0; w * h],
            touched: vec![false; w.div_ceil(BLOCK) * h.div_ceil(BLOCK)],
            runs: vec![],
            columns: vec![],
        }
    }

    fn clear(&mut self) {
        let across = self.w.div_ceil(BLOCK);
        for (i, touched) in self.touched.iter_mut().enumerate().filter(|(_, t)| **t) {
            *touched = false;
            let (x, y) = (i % across * BLOCK, i / across * BLOCK);
            let end = (x + BLOCK).min(self.w);
            for row in y..(y + BLOCK).min(self.h) {
                self.sum[row * self.w + x..row * self.w + end].fill(0.0);
                self.speed[row * self.w + x..row * self.w + end].fill(0.0);
            }
        }
    }
}

/// The first row of the liquid that starts at `y`. Where the liquid above it ends at most
/// `small` rows higher, with nothing solid between them, both are one run, and the upper one is
/// taken off the list.
fn join(
    c: &mut Canvas,
    x: usize,
    y: usize,
    small: usize,
    blocked: &impl Fn(i32, i32) -> bool,
) -> usize {
    let above = c.runs[c.columns[x]..].last().copied();
    let near = above.filter(|run| {
        y - run.end <= small && !(run.end..y).any(|row| blocked(x as i32, row as i32))
    });
    if near.is_some() {
        c.runs.pop();
    }
    near.map_or(y, |run| run.first)
}

/// Fills dents of one pixel in a surface, at most two cells wide. Without this the surface line
/// of drops in even rows is dotted.
fn level_notches(c: &mut Canvas, small: usize, blocked: &impl Fn(i32, i32) -> bool) {
    let mut dents = vec![];
    for x in 0..c.w {
        let higher = |columns: std::ops::Range<usize>, row: usize| {
            let runs = &c.runs[c.columns[columns.start]..c.columns[columns.end]];
            runs.iter().any(|run| run.top == Some(row))
        };
        for i in c.columns[x]..c.columns[x + 1] {
            let Some(row) = c.runs[i].top.and_then(|top| top.checked_sub(1)) else {
                continue;
            };
            let left = higher(x.saturating_sub(small)..x, row);
            let right = higher(x + 1..(x + 1 + small).min(c.w), row);
            if left && right && !blocked(x as i32, row as i32) {
                dents.push(i);
            }
        }
    }
    for i in dents {
        let run = &mut c.runs[i];
        run.first -= 1;
        run.top = Some(run.first);
    }
}

impl LiquidArt {
    /// Adds the disc of each drop: its density, and its density times its speed.
    fn spread(&self, c: &mut Canvas, drops: &[Particle]) {
        c.clear();
        let (w, h) = (c.w as i32, c.h as i32);
        let across = c.w.div_ceil(BLOCK);
        let k = self.scale as f32;
        let half = self.kernel.w as f32 / 2.0;
        // The disc can be finer than the theme, which then samples it.
        let step = self.kernel_scale / k;
        let reach = (half / step).ceil() as i32;
        for p in drops {
            let (px, py) = (p.x * k, p.y * k);
            let columns = (px.floor() as i32 - reach).max(0)..(px.ceil() as i32 + reach + 1).min(w);
            let rows = (py.floor() as i32 - reach).max(0)..(py.ceil() as i32 + reach + 1).min(h);
            if columns.is_empty() || rows.is_empty() {
                continue;
            }
            for by in rows.start as usize / BLOCK..=(rows.end - 1) as usize / BLOCK {
                for bx in columns.start as usize / BLOCK..=(columns.end - 1) as usize / BLOCK {
                    c.touched[by * across + bx] = true;
                }
            }
            for y in rows {
                let v = ((y as f32 + 0.5 - py) * step + half).floor() as i32;
                for x in columns.clone() {
                    let u = ((x as f32 + 0.5 - px) * step + half).floor() as i32;
                    let q = f32::from(self.kernel.get(u, v)) / 255.0;
                    let i = y as usize * c.w + x as usize;
                    c.sum[i] += q;
                    c.speed[i] += q * p.speed;
                }
            }
        }
    }

    /// Density for each art pixel of an area.
    pub fn density(&self, drops: &[Particle], w: usize, h: usize) -> Vec<f32> {
        let mut canvas = Canvas::new(w, h);
        self.spread(&mut canvas, drops);
        canvas.sum
    }

    /// Finds the liquid of each column and the row of the surface above it. Only air above
    /// liquid makes a surface, and a gap of up to `GAP` cells below ground is not air. Liquid
    /// under ground or under a body takes the surface of the liquid beside it, so an overhang
    /// inside a pool has no surface of its own. A gap of one cell between drops is not air
    /// either: resting drops touch there, and each would get a surface line of its own.
    fn surfaces(
        &self,
        c: &mut Canvas,
        blocked: &impl Fn(i32, i32) -> bool,
        body: &impl Fn(i32, i32) -> bool,
    ) {
        let gap = GAP as usize * self.scale as usize;
        let small = self.scale as usize;
        let across = c.w.div_ceil(BLOCK);
        c.runs.clear();
        c.columns.clear();
        for x in 0..c.w {
            c.columns.push(c.runs.len());
            let mut open: Option<usize> = None;
            for by in 0..c.h.div_ceil(BLOCK) {
                let rows = by * BLOCK..((by + 1) * BLOCK).min(c.h);
                let touched = c.touched[by * across + x / BLOCK];
                if !touched && open.is_none() {
                    continue;
                }
                for y in rows {
                    let wet = touched
                        && c.sum[y * c.w + x] >= self.look.threshold
                        && !blocked(x as i32, y as i32);
                    match (wet, open) {
                        (true, None) => open = Some(join(c, x, y, small, blocked)),
                        (false, Some(first)) => {
                            c.runs.push(Run {
                                first,
                                end: y,
                                top: None,
                            });
                            open = None;
                        }
                        _ => {}
                    }
                }
            }
            if let Some(first) = open {
                let end = c.h;
                c.runs.push(Run {
                    first,
                    end,
                    top: None,
                });
            }
            for run in &mut c.runs[c.columns[x]..] {
                let above = run.first.saturating_sub(gap + 1)..run.first;
                let covered = above
                    .map(|y| (x as i32, y as i32))
                    .any(|(x, y)| blocked(x, y) || body(x, y));
                run.top = (!covered).then_some(run.first);
            }
        }
        c.columns.push(c.runs.len());
        level_notches(c, small, blocked);
        for back in [false, true, false] {
            for x in 0..c.w {
                let x = if back { c.w - 1 - x } else { x };
                let beside = if back { x + 1 } else { x.wrapping_sub(1) };
                if beside >= c.w {
                    continue;
                }
                for i in c.columns[x]..c.columns[x + 1] {
                    let run = c.runs[i];
                    if run.top.is_some() {
                        continue;
                    }
                    let near = c.runs[c.columns[beside]..c.columns[beside + 1]]
                        .iter()
                        .filter(|other| other.first < run.end && run.first < other.end)
                        .filter_map(|other| other.top)
                        .min();
                    c.runs[i].top = near.map(|top| top.min(run.first));
                }
            }
        }
    }

    /// Calls `put` with the place and the palette number of every liquid pixel. `blocked` is
    /// true for ground and for solid bodies, where no liquid is drawn. `body` is true for the
    /// other bodies that push liquid aside: the hole around them is not air.
    pub fn paint(
        &self,
        c: &mut Canvas,
        drops: &[Particle],
        blocked: impl Fn(i32, i32) -> bool,
        body: impl Fn(i32, i32) -> bool,
        mut put: impl FnMut(i32, i32, u8),
    ) {
        self.spread(c, drops);
        self.surfaces(c, &blocked, &body);
        let surface_rows = usize::from(self.surface.1);
        for x in 0..c.w {
            for run in &c.runs[c.columns[x]..c.columns[x + 1]] {
                // A closed pocket below ground is as deep as itself.
                let top = run.top.unwrap_or(run.first);
                for y in run.first..run.end {
                    let i = y * c.w + x;
                    // The topmost liquid pixel has depth 0.
                    let depth = y - top;
                    let phase = u32::from(self.phase.tile(x as i32, y as i32));
                    let within = |(first, len): Span| first + (phase * u32::from(len) / 256) as u8;
                    let n = if c.speed[i] / c.sum[i] > self.look.foam_speed {
                        within(self.foam)
                    } else if depth < surface_rows {
                        self.surface.0 + depth as u8
                    } else {
                        let cells = (depth + 1) as f32 / self.scale as f32;
                        let band =
                            cells / self.look.band + (dither(x as i32, y as i32) - 0.5) * 0.5 - 0.1;
                        within(self.bodies[(band.max(0.0) as usize).min(2)])
                    };
                    put(x as i32, y as i32, n);
                }
            }
        }
    }
}
