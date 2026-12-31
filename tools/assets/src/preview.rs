//! Pictures for judging the art. Everything is drawn from the packed files, the
//! way that the game would draw it. Only the scene comes from `proof/`.

use crate::{
    draw::{self, Canvas, Grid, GroundArt, LiquidArt, Particle},
    image::{self, Image},
    model::{self, CycleEntry, Set},
    pack::{Atlas, Cycles, Entry, Frame, Runtime, VERSION, WALKERS, WalkerSet},
};
use palette::{Colour, Cycle, evaluate};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Extra cycle times for the crowd pictures, besides the still frame.
const TIMES_MS: [u64; 3] = [0, 700, 1500];
const VIEW: (usize, usize) = (1720, 720);
const STRIP: usize = 76;

const DARK: u8 = 13;
const PANEL: u8 = 14;
const DIM: u8 = 15;
const WARN: u8 = 20;
const TEXT: u8 = 16;
const LIGHT: u8 = 17;
const ACCENT: u8 = 18;

// ── Packed files ────────────────────────────────────────────────────────

/// One folder of the build.
pub struct Packed {
    dir: PathBuf,
    pub atlas: Atlas,
    pages: Vec<Image>,
}

pub struct Theme {
    pub packed: Packed,
    pub cycles: Cycles,
    ranges: Vec<Cycle>,
    pub runtime: Runtime,
    colourways: Vec<(String, Vec<Colour>)>,
}

pub struct WalkerArt {
    pub packed: Packed,
    pub set: WalkerSet,
    /// Colours for the walker entries, by light.
    lights: Vec<(String, Vec<Colour>)>,
}

impl WalkerArt {
    pub fn open(dir: &Path) -> Result<WalkerArt, String> {
        let set: WalkerSet = read_json(&dir.join("set.json"))?;
        let mut lights = Vec::new();
        for name in &set.lights {
            let file = image::read_indexed(&dir.join(format!("colours-{name}.png")))?;
            lights.push((name.clone(), file.palette));
        }
        Ok(WalkerArt {
            packed: Packed::open(dir)?,
            set,
            lights,
        })
    }

    /// Puts the set's colours for one light into a palette.
    fn fill(&self, colours: &mut [Colour], light: &str) -> Result<(), String> {
        let (_, own) = self
            .lights
            .iter()
            .find(|(n, _)| n == light)
            .ok_or_else(|| format!("{} has no colours for {light} light", self.set.title))?;
        let entries = usize::from(self.set.entries.first)..=usize::from(self.set.entries.last);
        colours[entries].copy_from_slice(own);
        Ok(())
    }
}

/// Reads metadata, and refuses versions that this tool does not know.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    #[derive(Deserialize)]
    struct Head {
        version: u32,
    }
    let fail = |e: String| format!("{}: {e}", path.display());
    let text = fs::read_to_string(path)
        .map_err(|e| fail(format!("{e}. Run `assets build` to make the packed files")))?;
    let head: Head = serde_json::from_str(&text).map_err(|e| fail(e.to_string()))?;
    if head.version != VERSION {
        return Err(fail(format!(
            "has version {}, this tool reads version {VERSION}",
            head.version
        )));
    }
    serde_json::from_str(&text).map_err(|e| fail(e.to_string()))
}

impl Packed {
    pub fn open(dir: &Path) -> Result<Packed, String> {
        let atlas: Atlas = read_json(&dir.join("atlas.json"))?;
        let mut pages = Vec::new();
        for page in &atlas.pages {
            pages.push(image::read_indexed(&dir.join(page))?.image);
        }
        Ok(Packed {
            dir: dir.into(),
            atlas,
            pages,
        })
    }

    pub fn find(&self, id: &str, frame: usize) -> Option<&Frame> {
        self.atlas.assets.get(id)?.frames.get(frame)
    }

    /// The pixels and the pivot of one frame.
    pub fn frame(&self, id: &str, frame: usize) -> Result<(Image, [i32; 2]), String> {
        let f = self
            .find(id, frame)
            .ok_or_else(|| format!("{}: {id} has no frame {frame}", self.dir.display()))?;
        let page = self
            .pages
            .get(f.page)
            .ok_or_else(|| format!("{}: no page {}", self.dir.display(), f.page))?;
        let [x, y, w, h] = f.rect;
        Ok((page.crop(x as i32, y as i32, w, h), f.pivot))
    }

    fn picture(&self, name: &str) -> Result<Image, String> {
        Ok(image::read_indexed(&self.dir.join(format!("{name}.png")))?.image)
    }

    fn amounts(&self, name: &str) -> Result<Image, String> {
        image::read_amounts(&self.dir.join(format!("{name}.png")))
    }

    /// Four strips, counted from `first`.
    fn strips(&self, name: &str, first: usize) -> Result<draw::Strips, String> {
        let one = |i: usize| self.picture(&format!("{name}-{}", first + i));
        Ok([one(0)?, one(1)?, one(2)?, one(3)?])
    }
}

impl Theme {
    pub fn open(dir: &Path) -> Result<Theme, String> {
        let packed = Packed::open(dir)?;
        let cycles: Cycles = read_json(&dir.join("cycles.json"))?;
        let runtime: Runtime = read_json(&dir.join("runtime.json"))?;
        let mut ranges = Vec::new();
        for c in &cycles.cycles {
            let entry = CycleEntry {
                name: c.name.clone(),
                first: c.first,
                last: c.last,
                step_ms: c.step_ms,
                direction: c.direction.clone(),
                interpolation: c.interpolation.clone(),
                clock: c.clock.clone(),
                value_steps: c.value_steps,
            };
            ranges.push(entry.cycle()?);
        }
        let mut colourways = Vec::new();
        for name in &cycles.colourways {
            let file = image::read_indexed(&dir.join(format!("palette-{name}.png")))?;
            colourways.push((name.clone(), file.palette));
        }
        Ok(Theme {
            packed,
            cycles,
            ranges,
            runtime,
            colourways,
        })
    }

    /// The palette at a cycle time.
    pub fn colours(&self, colourway: usize, ms: u64, tension: f32) -> Vec<Colour> {
        evaluate(
            &self.colourways[colourway].1,
            &self.ranges,
            ms * 1_000_000,
            |_| tension,
        )
    }

    pub fn ground(&self) -> Result<GroundArt, String> {
        let p = &self.packed;
        let look = &self.runtime.ground;
        let mist = self.cycles.roles.get(&look.mist_role);
        let mist = mist.ok_or_else(|| format!("cycles.json has no role {}", look.mist_role))?;
        Ok(GroundArt {
            scale: p.atlas.scale as i32,
            diggable: p.picture("terrain-diggable")?,
            detail: p.picture("terrain-detail")?,
            solid: p.picture("terrain-solid")?,
            bridge: p.picture("terrain-bridge")?,
            grown: p.strips("terrain-edge-grown", 0)?,
            cut: p.strips("terrain-edge-cut", 0)?,
            hard: p.strips("terrain-edge-solid", 0)?,
            bare: p.strips("terrain-edge-solid", 4)?,
            shade: p.amounts("shade")?.px,
            mist: (mist.first as u8, (mist.last - mist.first + 1) as u8),
            look: look.look(),
        })
    }

    pub fn liquid(&self, shared: &Packed) -> Result<LiquidArt, String> {
        let span = |name: &str| {
            self.cycles
                .roles
                .get(name)
                .map(|s| (s.first as u8, (s.last - s.first + 1) as u8))
                .ok_or_else(|| format!("cycles.json has no role {name}"))
        };
        Ok(LiquidArt {
            scale: self.packed.atlas.scale as i32,
            kernel: shared.amounts("liquid-kernel")?,
            kernel_scale: shared
                .atlas
                .assets
                .get("liquid.kernel")
                .map_or(1.0, |e| e.scale as f32),
            phase: self.packed.amounts("liquid-phase")?,
            bodies: [
                span("liquid-shallow")?,
                span("liquid-middle")?,
                span("liquid-deep")?,
            ],
            foam: span("liquid-foam")?,
            surface: span("liquid-surface")?,
            look: self.runtime.liquid.look(),
        })
    }
}

// ── The scene ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Shape {
    /// `diggable`, `solid`, `bridge` or `air`.
    material: String,
    #[serde(default)]
    points: Vec<[f32; 2]>,
    /// Centre and radius, instead of points.
    disc: Option<[f32; 3]>,
    /// How far the outline strays, in cells.
    #[serde(default)]
    rough: f32,
    /// Made during play, after the level started.
    #[serde(default)]
    played: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Walkers {
    state: String,
    at: [f32; 2],
    #[serde(default = "one")]
    count: usize,
    #[serde(default)]
    step: f32,
    #[serde(default)]
    mirror: bool,
    /// Falls from `at` to the ground below.
    #[serde(default)]
    grounded: bool,
}

fn one() -> usize {
    1
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Thing {
    asset: String,
    at: [f32; 2],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pour {
    from: [f32; 2],
    speed: f32,
    /// Height of the surface that it hits.
    to: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    size: [i32; 2],
    /// Its file name. The dressing file of the same name places its scenery.
    #[serde(skip)]
    name: String,
    /// Left top corner of the screen picture.
    camera: [i32; 2],
    tension: f32,
    /// How far the catapult's arm is raised, from 0 to 1.
    angle: f32,
    counts: [u32; 3],
    /// Left, top, right and bottom of the pool.
    pool: Option<[f32; 4]>,
    pour: Option<Pour>,
    #[serde(rename = "shape")]
    shapes: Vec<Shape>,
    #[serde(rename = "behind", default)]
    behind: Vec<Thing>,
    #[serde(rename = "before", default)]
    before: Vec<Thing>,
    #[serde(rename = "walker", default)]
    walkers: Vec<Walkers>,
}

/// A repeatable value from 0 to 1.
fn hash(a: i32, b: i32) -> f32 {
    let mut n = (a as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((b as u32).wrapping_mul(0x85EB_CA77));
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) >> 8) as f32 / (1 << 24) as f32
}

fn noise(x: f32, seed: i32) -> f32 {
    let (i, f) = (x.floor(), x - x.floor());
    let t = f * f * (3.0 - 2.0 * f);
    hash(i as i32, seed) * (1.0 - t) + hash(i as i32 + 1, seed) * t - 0.5
}

fn inside(points: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut odd = false;
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            odd = !odd;
        }
    }
    odd
}

impl Scene {
    fn open(path: &Path) -> Result<Scene, String> {
        let mut scene: Scene = model::read_toml(path)?;
        let name = path.file_stem().and_then(|s| s.to_str());
        scene.name = name.unwrap_or_default().into();
        Ok(scene)
    }

    /// The ground, with hollows of up to so many cells.
    fn grid(&self, hollow: u16) -> Result<Grid, String> {
        let mut g = Grid::new(self.size[0], self.size[1]);
        for s in &self.shapes {
            let material = match s.material.as_str() {
                "air" => draw::AIR,
                "diggable" => draw::DIGGABLE,
                "solid" => draw::SOLID,
                "bridge" => draw::BRIDGE,
                other => return Err(format!("proof: unknown material {other}")),
            };
            for y in 0..g.h {
                for x in 0..g.w {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let stray = |along: f32, seed: i32| {
                        s.rough
                            * (noise(along / 27.0, seed) * 1.4 + noise(along / 7.0, seed + 1) * 0.6)
                    };
                    let (qx, qy) = (fx + stray(fy, 7), fy + stray(fx, 3));
                    let hit = match s.disc {
                        Some([cx, cy, r]) => (qx - cx).hypot(qy - cy) < r,
                        None => inside(&s.points, qx, qy),
                    };
                    if hit {
                        let i = (y * g.w + x) as usize;
                        // Play cannot remove solid ground.
                        if s.played && g.now[i] == draw::SOLID {
                            continue;
                        }
                        g.now[i] = material;
                        if !s.played {
                            g.start[i] = material;
                        }
                    }
                }
            }
        }
        g.settle(hollow);
        Ok(g)
    }

    /// A place inside a crate, or closer to it than `near` cells.
    fn in_body(&self, x: f32, y: f32, near: f32) -> bool {
        const HALF: f32 = 6.0;
        self.before
            .iter()
            .filter(|t| t.asset.starts_with("body."))
            .any(|t| (x - t.at[0]).abs().max((y - t.at[1]).abs()) < HALF + near)
    }

    fn drops(&self, g: &Grid) -> Vec<Particle> {
        let mut out = Vec::new();
        let [left, top, right, bottom] = self.pool.unwrap_or_default();
        let mut y = bottom;
        while y > top {
            let mut x = left;
            while x < right {
                let crest = top + 1.4 * (x / 17.0).sin() + 0.8 * (x / 6.0).sin();
                if y > crest && g.now(x as i32, y as i32) == draw::AIR && !self.in_body(x, y, 0.0) {
                    out.push(Particle { x, y, speed: 0.02 });
                }
                x += 2.0;
            }
            y -= 2.0;
        }
        let Some(pour) = &self.pour else {
            return out;
        };
        // The stream leaves the spout sideways and falls.
        let (x0, y0) = (pour.from[0], pour.from[1]);
        let pull = 0.012;
        let end = ((pour.to - y0) * 2.0 / pull).sqrt();
        for i in 0..(end * 1.6) as i32 {
            let t = i as f32 / 1.6;
            let speed = pour.speed.hypot(pull * t);
            let wide = 1.4 - 0.5 * t / end;
            out.push(Particle {
                x: x0 + pour.speed * t + (hash(i, 1) - 0.5) * wide,
                y: y0 + pull * t * t / 2.0 + (hash(i, 2) - 0.5) * wide,
                speed: speed * (0.75 + 0.5 * hash(i, 3)),
            });
        }
        // It throws up foam where it lands.
        let hit = x0 + pour.speed * end;
        for i in 0..90 {
            let away = (hash(i, 4) - 0.5) * 26.0;
            let deep = hash(i, 5) * (9.0 - away.abs() * 0.5);
            out.push(Particle {
                x: hit + away,
                y: pour.to + deep,
                speed: 0.9 - away.abs() * 0.05,
            });
        }
        for i in 0..16 {
            let away = (hash(i, 6) - 0.5) * 30.0;
            out.push(Particle {
                x: hit + away,
                y: pour.to - 2.0 - hash(i, 7) * (12.0 - away.abs() * 0.5),
                speed: 0.8,
            });
        }
        out
    }
}

// ── Drawing ─────────────────────────────────────────────────────────────

fn put(
    to: &mut Image,
    p: &Packed,
    id: &str,
    frame: usize,
    at: [i32; 2],
    mirror: bool,
) -> Result<(), String> {
    let (art, pivot) = p.frame(id, frame)?;
    if mirror {
        // The pivot lies between two pixels, so a mirrored frame turns about it.
        let w = art.w as i32;
        to.draw(&art.mirrored(), at[0] - (w - pivot[0]), at[1] - pivot[1]);
    } else {
        to.draw(&art, at[0] - pivot[0], at[1] - pivot[1]);
    }
    Ok(())
}

/// Writes text in one colour, with its left top corner at `x`, `y`.
fn write(
    to: &mut Image,
    shared: &Packed,
    id: &str,
    text: &str,
    x: i32,
    y: i32,
    colour: u8,
) -> Result<i32, String> {
    let entry = shared.atlas.assets.get(id);
    let (Some(chars), Some([w, h])) = (
        entry.and_then(|e| e.characters.as_ref()),
        entry.and_then(|e| e.cell),
    ) else {
        return Err(format!("{id} is not lettering"));
    };
    let (sheet, _) = shared.frame(id, 0)?;
    let columns = sheet.w / w;
    let mut at = x;
    for c in text.chars() {
        let i = chars
            .chars()
            .position(|k| k == c)
            .ok_or_else(|| format!("{id} has no `{c}`"))?;
        let mut cell = sheet.crop((i % columns * w) as i32, (i / columns * h) as i32, w, h);
        for n in cell.px.iter_mut().filter(|n| **n != 0) {
            *n = colour;
        }
        to.draw(&cell, at, y);
        at += w as i32;
    }
    Ok(at)
}

/// The frame that a simulation value picks. Other assets show their first one.
fn driven(entry: &Entry, tension: f32, angle: f32) -> usize {
    let value = match entry.value.as_deref() {
        Some("catapult-tension") => tension,
        Some("catapult-angle") => angle,
        _ => return 0,
    };
    let last = entry.frames.len().saturating_sub(1);
    (value.clamp(0.0, 1.0) * last as f32).round() as usize
}

struct Kit<'a> {
    shared: &'a Packed,
    theme: &'a Theme,
    walkers: &'a WalkerArt,
    ground: GroundArt,
    liquid: LiquidArt,
}

impl Kit<'_> {
    fn scale(&self) -> i32 {
        self.ground.scale
    }

    fn px(&self, at: [f32; 2]) -> [i32; 2] {
        at.map(|v| (v * self.scale() as f32).round() as i32)
    }

    /// Art pixels for each cell in the finished picture. Walkers have the finest
    /// pixels, so a theme with coarser ones is enlarged to match.
    fn fine(&self) -> i32 {
        self.walkers.packed.atlas.scale as i32
    }

    fn up(&self, art: Image) -> Image {
        match (self.fine() / self.scale()) as usize {
            1 => art,
            n => art.enlarged(n),
        }
    }

    fn colours(&self, colourway: usize, ms: u64, tension: f32) -> Result<Vec<Colour>, String> {
        let mut colours = self.theme.colours(colourway, ms, tension);
        let name = &self.theme.colourways[colourway].0;
        let light = self
            .theme
            .runtime
            .lights
            .get(name)
            .ok_or_else(|| format!("runtime.json names no light for {name}"))?;
        self.walkers.fill(&mut colours, light)?;
        Ok(colours)
    }

    /// The background layers for one camera position, in pixels of the picture.
    fn layers(&self, out: &mut Image, camera: [i32; 2], follow: bool) -> Result<(), String> {
        for layer in &self.theme.runtime.layers {
            let art = self.up(self.theme.packed.picture(&layer.id.replace('.', "-"))?);
            let [x, y] = [0, 1].map(|i| {
                let share = if follow { layer.parallax[i] } else { 1.0 };
                (camera[i] as f32 * share).round() as i32
            });
            out.draw(&art, -x, -y);
        }
        Ok(())
    }

    /// Things of the level, with the frames that the catapult's values pick.
    fn things(
        &self,
        to: &mut Image,
        things: &[Thing],
        shift: [f32; 2],
        tension: f32,
        angle: f32,
    ) -> Result<(), String> {
        let packed = &self.theme.packed;
        for t in things {
            let entry = packed.atlas.assets.get(&t.asset);
            let frame = entry.map_or(0, |e| driven(e, tension, angle));
            let at = self.px([t.at[0] + shift[0], t.at[1] + shift[1]]);
            put(to, packed, &t.asset, frame, at, false)?;
        }
        Ok(())
    }

    /// A part of the level, with its layers placed for that camera position.
    fn level(
        &self,
        scene: &Scene,
        grid: &Grid,
        camera: [i32; 2],
        w: usize,
        h: usize,
    ) -> Result<Image, String> {
        let k = self.scale();
        let packed = &self.theme.packed;
        let mut level = Image::new((grid.w * k) as usize, (grid.h * k) as usize);
        let dressing = self.theme.runtime.dressing.get(&scene.name);
        let places = dressing.map(|d| d.places.as_slice()).unwrap_or_default();
        for p in places.iter().filter(|p| !p.front && !p.tied) {
            put(
                &mut level,
                packed,
                &p.asset,
                p.frame,
                self.px(p.at),
                p.mirror,
            )?;
        }
        let (tension, angle) = (scene.tension, scene.angle);
        self.things(&mut level, &scene.behind, [0.0; 2], tension, angle)?;
        for p in places.iter().filter(|p| p.tied) {
            put(
                &mut level,
                packed,
                &p.asset,
                p.frame,
                self.px(p.at),
                p.mirror,
            )?;
        }
        self.ground.paint(&mut level, grid, 0, 0);
        let drops = scene.drops(grid);
        let blocked = |x: i32, y: i32| {
            let at = [x, y].map(|v| (v as f32 + 0.5) / k as f32);
            grid.now(x.div_euclid(k), y.div_euclid(k)) != draw::AIR
                || scene.in_body(at[0], at[1], 0.0)
        };
        let mut canvas = Canvas::new(level.w, level.h);
        self.liquid.paint(
            &mut canvas,
            &drops,
            blocked,
            |_, _| false,
            |x, y, n| level.set(x, y, n),
        );
        self.things(&mut level, &scene.before, [0.0; 2], tension, angle)?;
        let mut level = self.up(level);
        let (fine, art) = (self.fine() as f32, &self.walkers.packed);
        for group in &scene.walkers {
            let id = format!("walker.{}", group.state);
            let frames = art.atlas.assets.get(&id).map_or(1, |e| e.frames.len());
            for i in 0..group.count {
                let x = group.at[0] + group.step * i as f32;
                let mut y = group.at[1];
                while group.grounded
                    && y < grid.h as f32
                    && grid.now(x as i32, y as i32) == draw::AIR
                {
                    y += 1.0;
                }
                let at = [x, y].map(|v| (v * fine).round() as i32);
                put(&mut level, art, &id, i % frames, at, group.mirror)?;
            }
        }
        let mut front = Image::new((grid.w * k) as usize, (grid.h * k) as usize);
        for p in places.iter().filter(|p| p.front) {
            put(
                &mut front,
                packed,
                &p.asset,
                p.frame,
                self.px(p.at),
                p.mirror,
            )?;
        }
        level.draw(&self.up(front), 0, 0);
        let mut out = Image::new(w, h);
        self.layers(&mut out, camera, true)?;
        out.draw(&level, -camera[0], -camera[1]);
        Ok(out)
    }

    /// The tool strip along the lower border, as `strip.rs` of the game places it in one row. Each
    /// kind of control shows its four states in turn.
    fn strip(&self, to: &mut Image, scene: &Scene) -> Result<(), String> {
        // The ground, the space between two, the upper border, the middle of the icon and where
        // the key stands. Then the icons with their keys.
        type Icons<'a> = &'a [(&'a str, &'a str)];
        const SKILLS: Icons = &[
            ("icon.skill-dig", "1"),
            ("icon.skill-bridge", "2"),
            ("icon.skill-block", "3"),
            ("icon.skill-swim", "9"),
            ("icon.skill-soft-landing", "0"),
            ("icon.skill-tunnel", "G"),
        ];
        const TOOLS: Icons = &[
            ("icon.tool-spawn", "4"),
            ("icon.tool-crate", "5"),
            ("icon.tool-pour", "6"),
            ("icon.tool-remove", "7"),
            ("icon.tool-fire", "8"),
            ("icon.tool-clear", "X"),
        ];
        const GAME: Icons = &[
            ("icon.time-pause", ""),
            ("icon.time-resume", ""),
            ("icon.time-step", ""),
            ("icon.time-reset", ""),
            ("icon.game-menu", ""),
        ];
        let (packed, shared) = (&self.theme.packed, self.shared);
        let top = (to.h - STRIP) as i32;
        let (strip, _) = packed.frame("hud.strip", 0)?;
        for i in 0..to.w.div_ceil(strip.w) {
            to.draw(&strip, (i * strip.w) as i32, top);
        }
        let (card, _) = packed.frame("hud.counter", 0)?;
        let paper = card.get(card.w as i32 / 2, card.h as i32 / 2);
        let [x, y] = [10, top + 19];
        to.draw(&card, x, y);
        let symbols = ["hud.count-active", "hud.count-rescued", "hud.count-lost"];
        for ((symbol, count), middle) in symbols.iter().zip(scene.counts).zip([25, 77, 134]) {
            put(to, shared, symbol, 0, [x + middle, y + 23], false)?;
            let number = format!("{count:>3}").replace(' ', "0");
            let at = [x + middle - 15, y + 34];
            write(to, shared, "hud.digits", &number, at[0], at[1], DARK)?;
        }
        write(to, shared, "hud.typeface", "Stopped", x + 113, y + 4, DARK)?;
        let mut x = 190;
        for (ground, icons, step, [y, middle, width, key]) in [
            ("hud.tag", SKILLS, 38, [23, 25, 36, 39]),
            ("hud.block", TOOLS, 38, [31, 18, 36, 31]),
            ("hud.plate", GAME, 31, [38, 14, 28, 0]),
        ] {
            for (i, (icon, letter)) in icons.iter().enumerate() {
                let state = i % 4;
                if *icon == "icon.tool-clear" {
                    x += 4; // it stands apart
                }
                let y = top + y - if state == 2 { 6 } else { 0 };
                put(
                    to,
                    packed,
                    ground,
                    state,
                    [x, y + if state == 2 { 6 } else { 0 }],
                    false,
                )?;
                put(to, shared, icon, 0, [x + width / 2, y + middle], false)?;
                if state == 3 {
                    // The bar lies over the icon.
                    let (mut bar, pivot) = packed.frame(ground, state)?;
                    bar.px
                        .iter_mut()
                        .filter(|n| **n != WARN)
                        .for_each(|n| *n = 0);
                    to.draw(&bar, x - pivot[0], y - pivot[1]);
                }
                if !letter.is_empty() {
                    if ground == "hud.block" {
                        to.fill(x + 3, y + key - 1, 9, 10, paper);
                    }
                    write(to, shared, "hud.typeface", letter, x + 5, y + key, DARK)?;
                }
                x += step;
            }
            x += 14;
        }
        let text = "Bridge: that walker is in the water.";
        let [w, h] = [text.len() as i32 * 6 + 28, 18];
        to.fill(10, top - h, w, h, DARK);
        to.fill(11, top - h + 1, w - 2, h - 2, paper);
        put(to, shared, "hud.refused", 0, [22, top - h + 9], false)?;
        write(to, shared, "hud.typeface", text, 32, top - h + 5, DARK)?;
        Ok(())
    }

    /// 100 walkers on three terraces, in every state.
    fn crowd(&self) -> Result<(Image, Vec<String>), String> {
        let k = self.fine();
        let packed = &self.walkers.packed;
        let (w, h) = (430, 180);
        let mut grid = Grid::new(w, h);
        let terrace = |x: i32| [52, 108, 164].map(|y| y + (noise(x as f32 / 40.0, y) * 6.0) as i32);
        for x in 0..w {
            for (i, y0) in terrace(x).into_iter().enumerate() {
                let deep = if i == 2 {
                    40
                } else {
                    14 + (noise(x as f32 / 9.0, 60 + i as i32) * 6.0) as i32
                };
                for y in y0..(y0 + deep).min(h) {
                    let at = (y * w + x) as usize;
                    grid.now[at] = draw::DIGGABLE;
                    grid.start[at] = draw::DIGGABLE;
                }
            }
        }
        grid.settle(self.ground.look.hollow);
        let mut out = Image::new((w * k) as usize, (h * k) as usize);
        self.layers(&mut out, [520, 170], false)?;
        let theme = self.scale();
        let mut ground = Image::new((w * theme) as usize, (h * theme) as usize);
        self.ground.paint(&mut ground, &grid, 0, 0);
        out.draw(&self.up(ground), 0, 0);
        let states: Vec<&String> = packed
            .atlas
            .assets
            .keys()
            .filter(|id| id.starts_with("walker."))
            .collect();
        let mut drawn = Vec::new();
        for i in 0..100 {
            // Every state comes once, then walking is the most frequent.
            let walk = states.iter().position(|s| *s == "walker.walk").unwrap_or(0);
            let state = match i {
                _ if i < states.len() as i32 => (i as usize * 5 + 2) % states.len(),
                _ if hash(i, 11) < 0.4 => walk,
                _ => (hash(i, 12) * states.len() as f32) as usize % states.len(),
            };
            let id = states[state];
            let (row, col) = (i % 3, i / 3);
            let x = 14 + col * 12 + (hash(i, 13) * 7.0) as i32;
            let floor = terrace(x)[row as usize];
            let entry = &packed.atlas.assets[id];
            let frame = (hash(i, 14) * entry.frames.len() as f32) as usize % entry.frames.len();
            // States of physics bodies turn about their centre, so they float above the ground.
            let body = [
                "walker.thrown",
                "walker.float",
                "walker.swim",
                "walker.tired",
                "walker.drown",
                "walker.lost-in-water",
                "walker.fall",
                "walker.soft-landing",
            ]
            .contains(&id.as_str());
            let lift = if body {
                6 + (hash(i, 15) * 16.0) as i32
            } else {
                0
            };
            put(
                &mut out,
                packed,
                id,
                frame,
                [x * k, (floor - lift) * k],
                hash(i, 16) < 0.5,
            )?;
            drawn.push(id.clone());
        }
        Ok((out, drawn))
    }

    /// Every frame of every state, in front of the theme or of three plain greys.
    fn states(&self, plain: bool) -> Result<Image, String> {
        let packed = &self.walkers.packed;
        let states: Vec<_> = packed
            .atlas
            .assets
            .iter()
            .filter(|(id, _)| id.starts_with("walker."))
            .collect();
        let (cell, label) = (52, 136);
        let half = states.len().div_ceil(2);
        let wide = label + cell * 8 + 12;
        let mut out = Image::new(wide * 2, half * cell + 12);
        if plain {
            for row in 0..half {
                let n = [DARK, DIM, LIGHT][row * 3 / half];
                let y = (row * cell) as i32;
                out.fill(0, y, wide as i32 * 2, cell as i32 + 12, n);
            }
        } else {
            self.layers(&mut out, [560, 150], false)?;
        }
        for (i, (id, entry)) in states.iter().enumerate() {
            let (x, y) = ((i / half * wide) as i32, (i % half * cell) as i32 + 6);
            out.fill(x + 4, y, label as i32 - 8, 30, DARK);
            write(
                &mut out,
                self.shared,
                "hud.typeface",
                id,
                x + 8,
                y + 4,
                TEXT,
            )?;
            let note = format!(
                "{} frame{}",
                entry.frames.len(),
                if entry.frames.len() == 1 { "" } else { "s" }
            );
            write(
                &mut out,
                self.shared,
                "hud.typeface",
                &note,
                x + 8,
                y + 16,
                ACCENT,
            )?;
            for f in 0..entry.frames.len() {
                let at = [x + label as i32 + (f * cell) as i32 + 26, y + 42];
                put(&mut out, packed, id, f, at, false)?;
            }
        }
        Ok(out)
    }

    /// Every sprite of both atlases, with its name.
    fn sheet(&self) -> Result<Image, String> {
        let mut out = Image::new(1400, 3000);
        out.px.fill(PANEL);
        let (mut x, mut y, mut row) = (6, 6, 0);
        for (packed, sets) in [
            (self.shared, vec![Set::Shared]),
            (&self.walkers.packed, vec![Set::Walker]),
            (&self.theme.packed, vec![Set::Core, Set::Scenery]),
        ] {
            for set in sets {
                for (id, entry) in packed.atlas.assets.iter().filter(|(_, e)| e.set == set) {
                    for (i, frame) in entry.frames.iter().enumerate() {
                        let (w, h) = (frame.rect[2] as i32, frame.rect[3] as i32);
                        let title = if i == 0 { id.as_str() } else { "" };
                        let wide = w.max(title.len() as i32 * 6) + 8;
                        if x + wide > 1400 {
                            (x, y, row) = (6, y + row + 8, 0);
                        }
                        write(&mut out, self.shared, "hud.typeface", title, x, y, TEXT)?;
                        if id.starts_with("icon.") || id.starts_with("hud.count-") {
                            // They are ink, which needs a light ground.
                            out.fill(x, y + 12, w, h, LIGHT);
                        }
                        out.draw(&packed.frame(id, i)?.0, x, y + 12);
                        x += wide;
                        row = row.max(h + 12);
                    }
                }
                (x, y, row) = (6, y + row + 16, 0);
            }
        }
        // Everything that repeats, in windows of the same size.
        let entries = self
            .theme
            .packed
            .atlas
            .assets
            .iter()
            .filter(|(id, e)| e.frames.is_empty() && !id.starts_with("liquid."));
        for (id, _) in entries {
            let name = id.replace('.', "-");
            let frames = match id.as_str() {
                // The second four have no moss.
                "terrain.edge-solid" => 8,
                _ if id.starts_with("terrain.edge-") => 4,
                _ => 1,
            };
            for i in 0..frames {
                let file = if frames > 1 {
                    format!("{name}-{i}")
                } else {
                    name.clone()
                };
                let art = self.theme.packed.picture(&file)?;
                let (w, h) = (art.w.min(260), art.h.min(150));
                let wide = (w as i32).max(file.len() as i32 * 6) + 8;
                if x + wide > 1400 {
                    (x, y, row) = (6, y + row + 8, 0);
                }
                write(&mut out, self.shared, "hud.typeface", &file, x, y, TEXT)?;
                // The left top corner of a layer is empty sky.
                let from = if name.starts_with("background") {
                    [art.w * 5 / 8, art.h / 5].map(|v| v as i32)
                } else {
                    [0, 0]
                };
                out.draw(&art.crop(from[0], from[1], w, h), x, y + 12);
                x += wide;
                row = row.max(h as i32 + 12);
            }
        }
        Ok(out.crop(0, 0, 1400, (y + row + 8) as usize))
    }

    fn palette(&self) -> Result<Image, String> {
        let roles = &self.theme.cycles.roles;
        let mut order: Vec<_> = roles.iter().collect();
        order.sort_by_key(|(_, s)| s.first);
        let rows = order.len().div_ceil(2) as i32;
        let mut out = Image::new(980, (rows * 18 + 10) as usize);
        out.px.fill(PANEL);
        for (i, (name, span)) in order.into_iter().enumerate() {
            let (x, y) = (i as i32 / rows * 490 + 6, i as i32 % rows * 18 + 6);
            let range = self
                .theme
                .cycles
                .cycles
                .iter()
                .find(|c| c.first == span.first);
            let mut at = write(
                &mut out,
                self.shared,
                "hud.typeface",
                &format!("{:>3} {name}", span.first),
                x,
                y + 2,
                TEXT,
            )?;
            at = at.max(x + 150);
            for n in span.first..=span.last {
                out.fill(at, y, 13, 12, DARK);
                out.fill(at + 1, y + 1, 11, 10, n as u8);
                at += 14;
            }
            if let Some(c) = range {
                // A line marks a range, and the text states its speed.
                out.fill(x + 150, y + 13, at - x - 151, 2, ACCENT);
                let speed = if c.clock == "display" {
                    format!("{} ms", c.step_ms)
                } else {
                    "tension".into()
                };
                write(
                    &mut out,
                    self.shared,
                    "hud.typeface",
                    &speed,
                    at + 4,
                    y + 2,
                    ACCENT,
                )?;
            }
        }
        Ok(out)
    }

    /// Fresh holes of irregular shape beside grown ground, and masonry.
    fn dug(&self) -> Result<Image, String> {
        let k = self.scale();
        let mut g = Grid::new(210, 118);
        for y in 0..g.h {
            for x in 0..g.w {
                let top = 26 + (noise(x as f32 / 30.0, 5) * 9.0) as i32;
                let i = (y * g.w + x) as usize;
                let stone = x > 164 && y > 48 + (x - 164) / 9 % 2 * 4;
                g.start[i] = if stone {
                    draw::SOLID
                } else if y >= top {
                    draw::DIGGABLE
                } else {
                    draw::AIR
                };
                g.now[i] = g.start[i];
                let shaft = (40..50).contains(&x) && y < 74;
                let holes = [
                    (48, 80, 15.0),
                    (66, 86, 11.0),
                    (104, 62, 17.0),
                    (120, 74, 12.0),
                    (92, 50, 8.0),
                    (150, 30, 13.0),
                    (162, 92, 12.0),
                ];
                let wave = noise((x + y) as f32 / 5.0, 8) * 5.0;
                let hole = holes
                    .iter()
                    .any(|&(cx, cy, r)| ((x - cx) as f32).hypot((y - cy) as f32) < r + wave);
                if (shaft || hole) && g.now[i] == draw::DIGGABLE {
                    g.now[i] = draw::AIR;
                }
            }
        }
        g.settle(self.ground.look.hollow);
        let fine = self.fine();
        let mut out = Image::new((g.w * fine) as usize, (g.h * fine) as usize);
        self.layers(&mut out, [700, 330], false)?;
        let mut ground = Image::new((g.w * k) as usize, (g.h * k) as usize);
        self.ground.paint(&mut ground, &g, 0, 0);
        out.draw(&self.up(ground), 0, 0);
        let floor = (40..g.h).find(|y| g.now(45, *y) != draw::AIR).unwrap_or(0);
        put(
            &mut out,
            &self.walkers.packed,
            "walker.dig",
            3,
            [45 * fine, floor * fine],
            false,
        )?;
        Ok(out)
    }

    /// The catapult at rest, half wound, loaded and released. Each pose has its
    /// own tension, so its lamps take the entries that show those colours at
    /// tension 0.
    fn catapult(&self, scene: &Scene, colourway: usize) -> Result<Image, String> {
        const POSES: [(&str, f32, f32); 4] = [
            ("At rest", 0.0, 0.0),
            ("Winding", 0.5, 0.0),
            ("Loaded", 1.0, 0.0),
            ("Released", 0.0, 1.0),
        ];
        const SIZE: [i32; 2] = [152, 112];
        const HINGE: [f32; 2] = [96.0, 94.0];
        let (k, fine) = (self.scale(), self.fine());
        let part = |t: &&Thing| t.asset.starts_with("catapult.") || t.asset == "scenery.ribbon";
        let behind: Vec<Thing> = scene.behind.iter().filter(part).cloned().collect();
        let before: Vec<Thing> = scene.before.iter().filter(part).cloned().collect();
        let hinge = before
            .iter()
            .find(|t| t.asset == "catapult.arm")
            .ok_or("proof: no catapult.arm")?
            .at;
        let shift = [HINGE[0] - hinge[0], HINGE[1] - hinge[1]];
        let mut grid = Grid::new(SIZE[0], SIZE[1]);
        let floor = HINGE[1] as i32 + 8;
        for i in (floor * SIZE[0]) as usize..grid.now.len() {
            grid.now[i] = draw::DIGGABLE;
            grid.start[i] = draw::DIGGABLE;
        }
        grid.settle(self.ground.look.hollow);
        let base = &self.theme.colourways[colourway].1;
        let [w, h] = SIZE.map(|v| (v * fine) as usize);
        let mut out = Image::new(w * 2, h * 2);
        for (i, (name, tension, angle)) in POSES.into_iter().enumerate() {
            let mut art = Image::new((SIZE[0] * k) as usize, (SIZE[1] * k) as usize);
            self.things(&mut art, &behind, shift, tension, angle)?;
            self.ground.paint(&mut art, &grid, 0, 0);
            self.things(&mut art, &before, shift, tension, angle)?;
            let now = self.theme.colours(colourway, 0, tension);
            for c in &self.theme.cycles.cycles {
                if c.clock == "display" {
                    continue;
                }
                let own = c.first as usize..=c.last as usize;
                for n in art
                    .px
                    .iter_mut()
                    .filter(|n| own.contains(&usize::from(**n)))
                {
                    let shown = now[usize::from(*n)];
                    *n = own
                        .clone()
                        .find(|m| base[*m] == shown)
                        .ok_or("a driven range shows a colour that it does not have")?
                        as u8;
                }
            }
            let mut pose = Image::new(w, h);
            self.layers(&mut pose, [640, 300], false)?;
            pose.draw(&self.up(art), 0, 0);
            if name == "Loaded" {
                for q in 0..5 {
                    let at = [HINGE[0] - 56.0 + q as f32 * 3.8, HINGE[1] - 2.0]
                        .map(|v| (v * fine as f32).round() as i32);
                    put(
                        &mut pose,
                        &self.walkers.packed,
                        "walker.stand",
                        0,
                        at,
                        false,
                    )?;
                }
            }
            pose.fill(4, 4, name.len() as i32 * 6 + 8, 16, DARK);
            write(&mut pose, self.shared, "hud.typeface", name, 8, 7, TEXT)?;
            out.draw(&pose, (i % 2 * w) as i32, (i / 2 * h) as i32);
        }
        Ok(out)
    }
}

// ── The page ────────────────────────────────────────────────────────────

fn base64(bytes: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let n = part.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - part.len()));
        for i in 0..4 {
            out.push(if i <= part.len() {
                char::from(SET[(n >> (18 - 6 * i) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

/// One file without outside parts. The numbers travel as a greyscale PNG.
fn page(kit: &Kit, screen: &Image, tension: f32, at: &Path) -> Result<(), String> {
    let theme = kit.theme;
    let raw = at.with_extension("tmp");
    image::write(&raw, screen, None)?;
    let bytes = fs::read(&raw).map_err(|e| format!("{}: {e}", raw.display()))?;
    fs::remove_file(&raw).map_err(|e| format!("{}: {e}", raw.display()))?;
    let mut palettes = Vec::new();
    for (name, c) in &theme.colourways {
        let mut c = c.clone();
        let light = theme.runtime.lights.get(name).map_or("", String::as_str);
        kit.walkers.fill(&mut c, light)?;
        palettes.push((name, c));
    }
    let data = serde_json::json!({
        "title": theme.runtime.title,
        "size": [screen.w, screen.h],
        "still": theme.cycles.still_ms,
        "fastest": theme.cycles.max_speed,
        "tension": tension,
        "cycles": theme.cycles.cycles,
        "palettes": palettes,
        "image": base64(&bytes),
    });
    let text = include_str!("page.html").replace("/*DATA*/null", &data.to_string());
    fs::write(at, text).map_err(|e| format!("{}: {e}", at.display()))
}

// ── All previews ────────────────────────────────────────────────────────

/// What the crowd picture holds, for tests.
pub fn crowd_states(build: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let shared = Packed::open(&build.join("shared"))?;
    let sets = walker_sets(build)?;
    for name in theme_names(build)? {
        let theme = Theme::open(&build.join(name))?;
        out = kit(&shared, &theme, used(&sets)?)?.crowd()?.1;
    }
    Ok(out)
}

fn kit<'a>(
    shared: &'a Packed,
    theme: &'a Theme,
    walkers: &'a WalkerArt,
) -> Result<Kit<'a>, String> {
    Ok(Kit {
        shared,
        theme,
        walkers,
        ground: theme.ground()?,
        liquid: theme.liquid(shared)?,
    })
}

/// Folders inside `dir` in name order.
fn folders(dir: &Path) -> Result<Vec<String>, String> {
    let list = fs::read_dir(dir).map_err(|e| {
        format!(
            "{}: {e}. Run `assets build` to make the packed files",
            dir.display()
        )
    })?;
    let mut names: Vec<String> = list
        .filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    names.sort();
    Ok(names)
}

fn theme_names(build: &Path) -> Result<Vec<String>, String> {
    let mut names = folders(build)?;
    names.retain(|n| n != "shared" && n != WALKERS);
    Ok(names)
}

fn walker_sets(build: &Path) -> Result<Vec<(String, WalkerArt)>, String> {
    let dir = build.join(WALKERS);
    folders(&dir)?
        .into_iter()
        .map(|n| Ok((n.clone(), WalkerArt::open(&dir.join(n))?)))
        .collect()
}

/// The set that the game loads.
fn used(sets: &[(String, WalkerArt)]) -> Result<&WalkerArt, String> {
    sets.iter()
        .find(|(_, w)| w.set.used_by_game)
        .map(|(_, w)| w)
        .ok_or_else(|| "no walker set is used by the game".into())
}

pub fn write_all(root: &Path) -> Result<PathBuf, String> {
    let (build, out) = (root.join("build"), root.join("preview"));
    let names = theme_names(&build)?;
    let shared = Packed::open(&build.join("shared"))?;
    let sets = walker_sets(&build)?;
    let scene = Scene::open(&root.join("proof/sandbox.toml"))?;
    for name in names {
        let theme = Theme::open(&build.join(&name))?;
        let kit = kit(&shared, &theme, used(&sets)?)?;
        let grid = scene.grid(kit.ground.look.hollow)?;
        let dir = out.join(&name);
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let k = kit.fine();
        let level = kit.level(
            &scene,
            &grid,
            [0, 0],
            (grid.w * k) as usize,
            (grid.h * k) as usize,
        )?;
        let mut screen = kit.level(
            &scene,
            &grid,
            scene.camera.map(|c| c * k),
            VIEW.0,
            VIEW.1 - STRIP,
        )?;
        screen = screen.crop(0, 0, VIEW.0, VIEW.1);
        kit.strip(&mut screen, &scene)?;
        let still = u64::from(theme.cycles.still_ms);
        let (crowd, _) = kit.crowd()?;
        let pictures = [
            ("level", level, 1),
            ("screen", screen.clone(), 2),
            ("states", kit.states(false)?, 2),
            ("dug", kit.dug()?, 4),
            ("sheet", kit.sheet()?, 1),
            ("palette", kit.palette()?, 2),
        ];
        for (c, (colourway, _)) in theme.colourways.iter().enumerate() {
            let colours = kit.colours(c, still, scene.tension)?;
            let save = |what: &str, art: &Image, zoom: usize, colours: &[Colour]| {
                image::write_colours(
                    &dir.join(format!("{what}-{colourway}.png")),
                    &art.enlarged(zoom),
                    colours,
                )
            };
            for (what, art, zoom) in &pictures {
                save(what, art, *zoom, &colours)?;
            }
            let poses = kit.catapult(&scene, c)?;
            save("catapult", &poses, 2, &kit.colours(c, still, 0.0)?)?;
            let crowd = crowd.enlarged(2);
            image::write_colours(
                &dir.join(format!("crowd-{colourway}-still.png")),
                &crowd,
                &colours,
            )?;
            for ms in TIMES_MS {
                let colours = kit.colours(c, ms, scene.tension)?;
                image::write_colours(
                    &dir.join(format!("crowd-{colourway}-{ms}ms.png")),
                    &crowd,
                    &colours,
                )?;
            }
        }
        props(&kit, &root.join(format!("proof/{name}.toml")), still, &dir)?;
        page(&kit, &screen, scene.tension, &dir.join("cycling.html"))?;
        for (set, walkers) in &sets {
            set_pictures(
                &shared,
                (&name, &theme),
                walkers,
                &out.join(WALKERS).join(set),
            )?;
        }
    }
    Ok(out)
}

/// The scene of a theme's own props, if it has one: at rest, as it cycles, and
/// with the catapult in its four poses.
fn props(kit: &Kit, scene: &Path, still: u64, dir: &Path) -> Result<(), String> {
    if !scene.exists() {
        return Ok(());
    }
    let scene = Scene::open(scene)?;
    let grid = scene.grid(kit.ground.look.hollow)?;
    let k = kit.fine();
    let [w, h] = scene.size.map(|v| (v * k) as usize);
    let art = kit.level(&scene, &grid, scene.camera.map(|c| c * k), w, h)?;
    let art = art.enlarged(2);
    for (c, (colourway, _)) in kit.theme.colourways.iter().enumerate() {
        let save = |what: &str, art: &Image, ms: u64, tension: f32| {
            let colours = kit.colours(c, ms, tension)?;
            image::write_colours(&dir.join(format!("{what}.png")), art, &colours)
        };
        save(
            &format!("props-{colourway}-still"),
            &art,
            still,
            scene.tension,
        )?;
        for ms in TIMES_MS {
            save(
                &format!("props-{colourway}-{ms}ms"),
                &art,
                ms,
                scene.tension,
            )?;
        }
        if scene.before.iter().any(|t| t.asset == "catapult.arm") {
            let poses = kit.catapult(&scene, c)?.enlarged(2);
            save(&format!("props-catapult-{colourway}"), &poses, still, 0.0)?;
        }
    }
    Ok(())
}

/// One walker set in one theme, and on plain ground.
fn set_pictures(
    shared: &Packed,
    (name, theme): (&str, &Theme),
    walkers: &WalkerArt,
    dir: &Path,
) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let kit = kit(shared, theme, walkers)?;
    let still = u64::from(theme.cycles.still_ms);
    let pictures = [
        ("states", kit.states(false)?),
        ("crowd", kit.crowd()?.0),
        ("plain", kit.states(true)?),
    ];
    for (c, (colourway, _)) in theme.colourways.iter().enumerate() {
        let colours = kit.colours(c, still, 0.0)?;
        for (what, art) in &pictures {
            let file = dir.join(format!("{what}-{name}-{colourway}.png"));
            image::write_colours(&file, &art.enlarged(2), &colours)?;
        }
    }
    Ok(())
}
