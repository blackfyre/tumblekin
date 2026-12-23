//! How ground and liquid become palette numbers. The asset tool draws its previews
//! with this code and the game draws its picture with it, so both look the same.

mod image;

pub use image::Image;

/// How ground looks below its edges.
#[derive(Debug, Clone)]
pub struct Ground {
    /// Cells below the surface for each darker step.
    pub shade_every: f32,
    pub shade_steps: u8,
    /// Darker steps for the wall that shows where ground has been removed.
    pub back_steps: u8,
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

/// Cells of ground and of air that the strips cover on each side.
pub const TOP: [i32; 2] = [6, 6];
pub const UNDER: [i32; 2] = [4, 8];
pub const SIDE: [i32; 2] = [2, 4];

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
    /// Distance to open air at the start of the level, in cells, up to 255.
    depth: Vec<u8>,
}

impl Grid {
    pub fn new(w: i32, h: i32) -> Grid {
        let cells = vec![AIR; (w * h) as usize];
        Grid {
            w,
            h,
            now: cells.clone(),
            start: cells.clone(),
            depth: cells,
        }
    }

    /// Measures the depth of every cell. Call it once, when the start is known.
    /// Digging does not change it, so ground never changes its shade during play.
    pub fn settle(&mut self) {
        // Two passes over the neighbours, with 5 for a side and 7 for a corner.
        const FAR: u32 = 5 * 255;
        let (w, h) = (self.w, self.h);
        let mut far: Vec<u32> = self
            .start
            .iter()
            .map(|m| if *m == AIR { 0 } else { FAR })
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
        let every = self.look.shade_every;
        let most = i32::from(self.look.shade_steps);
        let depth = g.at(&g.depth, cx, cy);
        let steps = (f32::from(depth) / every + dither(x, y) - 0.5).floor() as i32;
        (self.darker(n, steps.clamp(0, most)), None)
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
        // A dark wall where ground has been removed.
        if g.start(cx, cy) == DIGGABLE {
            let n = self.diggable.tile(x, y);
            return (self.darker(n, i32::from(self.look.back_steps)), None);
        }
        (0, None)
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
    /// inside a pool has no surface of its own.
    fn surfaces(&self, c: &mut Canvas, blocked: &impl Fn(i32, i32) -> bool) {
        let gap = GAP as usize * self.scale as usize;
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
                        (true, None) => open = Some(y),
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
                let covered = above.into_iter().any(|y| blocked(x as i32, y as i32));
                run.top = (!covered).then_some(run.first);
            }
        }
        c.columns.push(c.runs.len());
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
    /// true for ground and for solid bodies.
    pub fn paint(
        &self,
        c: &mut Canvas,
        drops: &[Particle],
        blocked: impl Fn(i32, i32) -> bool,
        mut put: impl FnMut(i32, i32, u8),
    ) {
        self.spread(c, drops);
        self.surfaces(c, &blocked);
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
