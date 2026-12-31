//! Reads the packed asset library.
//!
//! The files can be damaged or come from somebody else, so nothing in them is trusted: every size
//! is limited before it is read, and every number that the drawing uses as a place is checked.

use draw::{Ground, GroundArt, Image, Liquid, LiquidArt, Span, Strips};
use palette::{Clock, Colour, Cycle, Direction, Interpolation, evaluate};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufReader, Cursor, Read};
use std::path::{Path, PathBuf};

/// Art pixels for each cell. The packed files state it, and the game supports only this one.
pub const SCALE: i32 = 2;
/// Run it in the repository's main folder.
pub const BUILD_COMMAND: &str =
    "cargo run --locked --release --manifest-path tools/assets/Cargo.toml -- build";

const VERSION: u32 = 1;
pub(crate) const THEME: &str = "lantern-falls";
pub(crate) const MAX_JSON: u64 = 1 << 20;
const MAX_PNG: u64 = 16 << 20;
/// Longest side of a picture, in pixels.
const MAX_SIDE: usize = 4096;
/// All pixels of one collection's sprites together.
const MAX_SPRITES: usize = 32 << 20;
/// Longest distance of a pivot from its sprite's corner, and of a place from the level's.
const MAX_AWAY: i32 = 4096;
/// Largest disc of a liquid particle, in pixels.
const MAX_KERNEL: usize = 64;
const MAX_LAYERS: usize = 8;
const MAX_PLACES: usize = 1000;
const MAX_WALKER_SETS: usize = 64;

// ── What the files contain ──────────────────────────────────────────────

#[derive(Deserialize)]
struct Head {
    version: u32,
}

#[derive(Deserialize)]
struct Atlas {
    scale: i32,
    interface_scale: i32,
    pages: Vec<String>,
    assets: BTreeMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    scale: i32,
    value: Option<String>,
    ticks: Option<u32>,
    characters: Option<String>,
    cell: Option<[usize; 2]>,
    frames: Vec<Frame>,
}

#[derive(Deserialize)]
struct Frame {
    page: usize,
    rect: [usize; 4],
    pivot: [i32; 2],
}

#[derive(Deserialize)]
struct Entries {
    first: u8,
    last: u8,
}

impl Entries {
    fn span(&self) -> Option<Span> {
        let len = self.last.checked_sub(self.first)?.checked_add(1)?;
        Some((self.first, len))
    }
}

#[derive(Deserialize)]
struct Cycles {
    still_ms: u32,
    cycles: Vec<CycleEntry>,
    roles: BTreeMap<String, Entries>,
    colourways: Vec<String>,
}

#[derive(Deserialize)]
struct CycleEntry {
    first: u8,
    last: u8,
    step_ms: u32,
    direction: String,
    interpolation: String,
    clock: String,
    value_steps: Option<u8>,
}

#[derive(Deserialize)]
struct Runtime {
    lights: BTreeMap<String, String>,
    ground: GroundLook,
    liquid: LiquidLook,
    layers: Vec<LayerEntry>,
    dressing: BTreeMap<String, Dressing>,
}

#[derive(Deserialize)]
struct GroundLook {
    shade_every: f32,
    shade_steps: u8,
    back_steps: u8,
    hollow: u16,
    mist: u16,
    mist_role: String,
}

#[derive(Deserialize)]
struct LiquidLook {
    threshold: f32,
    foam_speed: f32,
    band: f32,
}

#[derive(Deserialize)]
struct LayerEntry {
    id: String,
    parallax: [f32; 2],
}

#[derive(Deserialize)]
struct Dressing {
    place: Vec<Place>,
}

/// Where the theme puts a piece of scenery. Cells, with y growing downwards.
#[derive(Clone, Debug, Deserialize)]
pub struct Place {
    pub asset: String,
    pub frame: usize,
    pub at: [f32; 2],
    pub mirror: bool,
    pub front: bool,
    /// Drawn over the devices, because it is tied to one.
    pub tied: bool,
}

#[derive(Deserialize)]
struct WalkerSet {
    used_by_game: bool,
    entries: Entries,
    lights: Vec<String>,
}

// ── What the game draws with ────────────────────────────────────────────

pub struct Sprite {
    pub art: Image,
    pub pivot: [i32; 2],
}

/// All frames of one asset.
pub struct Asset {
    pub frames: Vec<Sprite>,
    /// Ticks that each frame lasts.
    pub ticks: u32,
    /// The value of the simulation that picks the frame.
    pub value: Option<String>,
    lettering: Option<(String, [usize; 2])>,
}

impl Asset {
    /// The frame that a value from 0 to 1 picks.
    pub fn at_value(&self, value: f32) -> usize {
        let last = self.frames.len() - 1;
        (value.clamp(0.0, 1.0) * last as f32).round() as usize
    }

    /// The part of the sheet that shows a character.
    pub fn letter(&self, letter: char) -> Option<Image> {
        let (letters, [w, h]) = self.lettering.as_ref()?;
        let i = letters.chars().position(|c| c == letter)?;
        let sheet = &self.frames[0].art;
        let columns = sheet.w / w;
        Some(sheet.crop((i % columns * w) as i32, (i / columns * h) as i32, *w, *h))
    }

    /// Width and height of a character.
    pub fn cell(&self) -> [i32; 2] {
        let cell = self.lettering.as_ref().map_or([0, 0], |(_, cell)| *cell);
        cell.map(|v| v as i32)
    }
}

pub struct Layer {
    pub art: Image,
    /// How far it moves for each pixel that the camera moves.
    pub parallax: [f32; 2],
}

struct Colourway {
    name: String,
    /// All 256 entries, with those of the walkers filled in.
    colours: Vec<Colour>,
}

pub struct Library {
    sprites: BTreeMap<String, Asset>,
    pub ground: GroundArt,
    pub liquid: LiquidArt,
    pub layers: Vec<Layer>,
    dressing: BTreeMap<String, Vec<Place>>,
    colourways: Vec<Colourway>,
    ranges: Vec<Cycle>,
    /// Time of the cycle clock that shows the still picture.
    pub still_ms: u32,
}

impl Library {
    /// Finds the packed files of a game that runs from the repository.
    pub fn find() -> Result<Library, String> {
        Library::open(&Library::folder()?, None)
    }

    /// The folder with the packed files.
    pub fn folder() -> Result<PathBuf, String> {
        let program = std::env::current_exe().unwrap_or_default();
        let above = program.ancestors().skip(1);
        let folders = [Path::new(".")].into_iter().chain(above);
        let packed = |folder: &Path| folder.join("assets/build");
        let found = folders.map(packed).find(|folder| folder.is_dir());
        found.ok_or_else(|| {
            format!(
                "The packed art is missing. Run this in the repository's main folder:\n{BUILD_COMMAND}"
            )
        })
    }

    /// Reads the packed files. Without a name, the walkers are the set that is marked as used by
    /// the game.
    pub fn open(folder: &Path, walkers: Option<&str>) -> Result<Library, String> {
        read(folder, walkers).map_err(|reason| unusable(&reason))
    }

    /// An asset by its name in the contract. `REQUIRED` lists the names that always exist.
    pub fn sprite(&self, name: &str) -> &Asset {
        self.sprites
            .get(name)
            .or_else(|| self.sprites.get(MISSING))
            .expect("checked while loading")
    }

    /// An asset that the contract allows to be missing.
    pub fn optional(&self, name: &str) -> Option<&Asset> {
        self.sprites.get(name)
    }

    /// The scenery that the theme places in a level.
    pub fn scenery(&self, level: &str) -> &[Place] {
        self.dressing.get(level).map_or(&[], Vec::as_slice)
    }

    pub fn colourways(&self) -> usize {
        self.colourways.len()
    }

    pub fn colourway_name(&self, colourway: usize) -> &str {
        &self.colourways[colourway].name
    }

    /// The colours at a time of the cycle clock.
    pub fn colours(&self, colourway: usize, clock_ns: u64, tension: f32) -> Vec<Colour> {
        let original = &self.colourways[colourway].colours;
        evaluate(original, &self.ranges, clock_ns, |_| tension)
    }
}

/// Shown in the place of an asset that the level names and the theme lacks.
const MISSING: &str = "debug.missing";

/// The assets that the game names itself.
const REQUIRED: [&str; 66] = [
    MISSING,
    "body.crate-heavy",
    "body.crate-light",
    "catapult.arm",
    "catapult.base",
    "catapult.hinge",
    "catapult.sling",
    "catapult.winding",
    "cursor.assign",
    "cursor.place",
    "cursor.pointer",
    "hud.block",
    "hud.count-active",
    "hud.count-lost",
    "hud.count-rescued",
    "hud.counter",
    "hud.digits",
    "hud.limit",
    "hud.plate",
    "hud.refused",
    "hud.strip",
    "hud.supply-digits",
    "hud.tag",
    "hud.typeface",
    "icon.game-menu",
    "icon.replay-open",
    "icon.replay-save",
    "icon.skill-block",
    "icon.skill-bridge",
    "icon.skill-dig",
    "icon.skill-soft-landing",
    "icon.skill-swim",
    "icon.skill-tunnel",
    "icon.time-pause",
    "icon.time-reset",
    "icon.time-resume",
    "icon.time-step",
    "icon.tool-clear",
    "icon.tool-crate",
    "icon.tool-fire",
    "icon.tool-pour",
    "icon.tool-remove",
    "icon.tool-spawn",
    "marker.soft-landing",
    "marker.swim",
    "marker.tunnel",
    "marker.walker",
    "portal.exit",
    "portal.hatch",
    "walker.block",
    "walker.bridge",
    "walker.climb",
    "walker.dig",
    "walker.drown",
    "walker.fall",
    "walker.float",
    "walker.impact",
    "walker.lost-in-water",
    "walker.recover",
    "walker.rescued",
    "walker.soft-landing",
    "walker.stand",
    "walker.swim",
    "walker.thrown",
    "walker.tired",
    "walker.walk",
];

// ── Reading ─────────────────────────────────────────────────────────────

/// What the terminal says about packed art that cannot be used.
pub(crate) fn unusable(reason: &str) -> String {
    format!(
        "The packed art cannot be used: {reason}\n\
         Run this in the repository's main folder:\n{BUILD_COMMAND}"
    )
}

/// The error names the file or its folder, and the reason.
pub(crate) fn read(folder: &Path, walkers: Option<&str>) -> Result<Library, String> {
    let theme = folder.join(THEME);
    let shared = folder.join("shared");
    let (walkers, set) = walker_set(&folder.join("walkers"), walkers)?;
    let mut sprites = BTreeMap::new();
    let mut kernel_scale = SCALE;
    for folder in [&theme, &shared, &walkers] {
        let atlas: Atlas = json(&folder.join("atlas.json"))?;
        if let Some(entry) = atlas.assets.get("liquid.kernel") {
            kernel_scale = entry.scale;
        }
        sprites.extend(collection(folder, atlas)?);
    }
    for name in REQUIRED {
        if !sprites.contains_key(name) {
            return Err(failed(folder, format!("It has no `{name}`.")));
        }
    }
    if !(1..=64).contains(&kernel_scale) {
        let reason = "The scale of the liquid's disc is not valid.";
        return Err(failed(&shared.join("atlas.json"), reason));
    }

    let (moving, look) = (theme.join("cycles.json"), theme.join("runtime.json"));
    let cycles: Cycles = json(&moving)?;
    let runtime: Runtime = json(&look)?;
    let mut colourways = vec![];
    for name in &cycles.colourways {
        let own = file("palette", name).map_err(|e| failed(&moving, e))?;
        let mut colours = colours(&theme.join(own))?;
        let light = runtime.lights.get(name);
        let light = light.filter(|light| set.lights.contains(light));
        let light = light.ok_or_else(|| {
            let reason = format!("No colours fit the light of `{name}`.");
            failed(&look, reason)
        })?;
        let own = file("colours", light).map_err(|e| failed(&look, e))?;
        let own = self::colours(&walkers.join(own))?;
        let (first, len) = set
            .entries
            .span()
            .ok_or_else(|| failed(&walkers.join("set.json"), "The entries are wrong."))?;
        let own = own.get(..usize::from(len));
        let own = own.ok_or_else(|| failed(&walkers, "Colours are missing."))?;
        colours[usize::from(first)..][..usize::from(len)].copy_from_slice(own);
        colourways.push(Colourway {
            name: name.clone(),
            colours,
        });
    }
    if colourways.is_empty() {
        return Err(failed(&moving, "It has no colourway."));
    }
    let ranges = cycles.cycles.iter().map(range).collect::<Result<_, _>>();
    let ranges = ranges.map_err(|e| failed(&moving, e))?;
    let mut layers = vec![];
    if runtime.layers.len() > MAX_LAYERS {
        return Err(failed(&look, "It has too many background layers."));
    }
    for layer in &runtime.layers {
        let name = layer.id.replace('.', "-");
        if !layer.parallax.iter().all(|v| (0.0..=1.0).contains(v)) {
            return Err(failed(
                &look,
                format!("The layer `{name}` moves in a wrong way."),
            ));
        }
        let art = picture(&name).map_err(|e| failed(&look, e))?;
        layers.push(Layer {
            art: numbers(&theme.join(art))?,
            parallax: layer.parallax,
        });
    }
    let mut dressing = BTreeMap::new();
    for (level, Dressing { place }) in runtime.dressing {
        let fits = |p: &Place| {
            let frames = sprites.get(&p.asset).map_or(0, |a: &Asset| a.frames.len());
            p.frame < frames && p.at.iter().all(|v| v.abs() <= MAX_AWAY as f32)
        };
        if place.len() > MAX_PLACES || !place.iter().all(fits) {
            let reason = format!("The scenery of the level `{level}` is wrong.");
            return Err(failed(&look, reason));
        }
        dressing.insert(level, place);
    }
    Ok(Library {
        ground: ground(&theme, &runtime.ground, &cycles)?,
        liquid: liquid(&theme, &shared, &runtime.liquid, &cycles, kernel_scale)?,
        sprites,
        layers,
        dressing,
        colourways,
        ranges,
        still_ms: cycles.still_ms,
    })
}

/// The folder of the walkers to use, and what it says about them.
fn walker_set(folder: &Path, wanted: Option<&str>) -> Result<(PathBuf, WalkerSet), String> {
    let list = fs::read_dir(folder).map_err(|e| failed(folder, e))?;
    let mut folders: Vec<PathBuf> = list
        .take(MAX_WALKER_SETS)
        .map(|entry| entry.map(|e| e.path()).map_err(|e| failed(folder, e)))
        .collect::<Result<_, _>>()?;
    folders.sort();
    for folder in folders {
        let set: WalkerSet = json(&folder.join("set.json"))?;
        let used = match wanted {
            Some(name) => folder.file_name().is_some_and(|n| n == name),
            None => set.used_by_game,
        };
        if used {
            return Ok((folder, set));
        }
    }
    Err(failed(folder, "No walkers are marked as used by the game."))
}

/// Cuts the sprites of one folder out of its pages.
fn collection(folder: &Path, atlas: Atlas) -> Result<BTreeMap<String, Asset>, String> {
    let list = folder.join("atlas.json");
    if atlas.scale != SCALE || atlas.interface_scale != SCALE {
        return Err(failed(&list, "It has another art scale."));
    }
    if atlas.pages.len() > MAX_LAYERS {
        return Err(failed(&list, "It has too many pages."));
    }
    let mut pages = vec![];
    for page in &atlas.pages {
        let name = page.strip_suffix(".png").unwrap_or(page);
        let name = picture(name).map_err(|e| failed(&list, e))?;
        pages.push(numbers(&folder.join(name))?);
    }
    let mut left = MAX_SPRITES;
    let mut assets = BTreeMap::new();
    for (name, entry) in atlas.assets {
        if entry.frames.is_empty() {
            continue; // Patterns and layers have files of their own.
        }
        let wrong = || failed(&list, format!("`{name}` does not fit its page."));
        let mut frames = vec![];
        for frame in &entry.frames {
            let page = pages.get(frame.page).ok_or_else(wrong)?;
            let [x, y, w, h] = frame.rect;
            let inside = |from: usize, len: usize, most: usize| {
                len > 0 && from.checked_add(len).is_some_and(|end| end <= most)
            };
            let near = frame
                .pivot
                .iter()
                .all(|v| (-MAX_AWAY..=MAX_AWAY).contains(v));
            if !inside(x, w, page.w) || !inside(y, h, page.h) || !near {
                return Err(wrong());
            }
            left = left.checked_sub(w * h).ok_or_else(wrong)?;
            frames.push(Sprite {
                art: page.crop(x as i32, y as i32, w, h),
                pivot: frame.pivot,
            });
        }
        let lettering = match (entry.characters, entry.cell) {
            (Some(letters), Some([w, h])) => {
                let sheet = &frames[0].art;
                let room = sheet.w.checked_div(w).zip(sheet.h.checked_div(h));
                let room = room.map_or(0, |(columns, rows)| columns * rows);
                if letters.chars().count() > room {
                    return Err(wrong());
                }
                Some((letters, [w, h]))
            }
            _ => None,
        };
        let asset = Asset {
            frames,
            ticks: entry.ticks.unwrap_or(1).max(1),
            value: entry.value,
            lettering,
        };
        assets.insert(name, asset);
    }
    Ok(assets)
}

fn range(entry: &CycleEntry) -> Result<Cycle, String> {
    let wrong = |what: &str| format!("A colour range has the unknown {what}.");
    Ok(Cycle {
        first: entry.first,
        last: entry.last,
        step_ms: entry.step_ms,
        direction: match entry.direction.as_str() {
            "forward" => Direction::Forward,
            "reverse" => Direction::Reverse,
            other => return Err(wrong(&format!("direction `{other}`"))),
        },
        interpolation: match entry.interpolation.as_str() {
            "step" => Interpolation::Step,
            "smooth" => Interpolation::Smooth,
            other => return Err(wrong(&format!("interpolation `{other}`"))),
        },
        clock: match (entry.clock.as_str(), entry.value_steps) {
            ("display", _) => Clock::Display,
            ("value:catapult-tension", Some(steps)) => Clock::Value {
                name: "catapult-tension".into(),
                steps,
            },
            (other, _) => return Err(wrong(&format!("clock `{other}`"))),
        },
    })
}

fn ground(folder: &Path, look: &GroundLook, cycles: &Cycles) -> Result<GroundArt, String> {
    let pattern = |name: &str| numbers(&folder.join(picture(name)?));
    let strips = |name: &str, first: usize| -> Result<Strips, String> {
        let one = |i: usize| pattern(&format!("{name}-{}", first + i));
        Ok([one(0)?, one(1)?, one(2)?, one(3)?])
    };
    let shade = amounts(&folder.join("shade.png"))?.px;
    if shade.len() < 256 || !(look.shade_every >= 1.0 && look.shade_every.is_finite()) {
        return Err(failed(
            &folder.join("runtime.json"),
            "The shading of the ground is wrong.",
        ));
    }
    let mist = cycles.roles.get(&look.mist_role).and_then(Entries::span);
    let mist = mist.filter(|(_, len)| *len > draw::MIST_STEPS);
    let wrong = || {
        failed(
            &folder.join("cycles.json"),
            "The colours of the mist are missing.",
        )
    };
    Ok(GroundArt {
        scale: SCALE,
        diggable: pattern("terrain-diggable")?,
        detail: pattern("terrain-detail")?,
        solid: pattern("terrain-solid")?,
        bridge: pattern("terrain-bridge")?,
        grown: strips("terrain-edge-grown", 0)?,
        cut: strips("terrain-edge-cut", 0)?,
        hard: strips("terrain-edge-solid", 0)?,
        bare: strips("terrain-edge-solid", 4)?,
        shade,
        mist: mist.ok_or_else(wrong)?,
        look: Ground {
            shade_every: look.shade_every,
            shade_steps: look.shade_steps,
            back_steps: look.back_steps,
            hollow: look.hollow,
            mist: look.mist,
        },
    })
}

fn liquid(
    theme: &Path,
    shared: &Path,
    look: &LiquidLook,
    cycles: &Cycles,
    kernel_scale: i32,
) -> Result<LiquidArt, String> {
    let span = |name: &str| {
        let span = cycles.roles.get(name).and_then(Entries::span);
        let reason = || format!("The colours of `{name}` are missing.");
        span.ok_or_else(|| failed(&theme.join("cycles.json"), reason()))
    };
    let disc = shared.join("liquid-kernel.png");
    let kernel = amounts(&disc)?;
    if kernel.w > MAX_KERNEL || kernel.h != kernel.w {
        return Err(failed(&disc, "The liquid's disc has a wrong size."));
    }
    let positive = [look.threshold, look.foam_speed, look.band];
    if !positive.iter().all(|v| (0.01..1000.0).contains(v)) {
        return Err(failed(
            &theme.join("runtime.json"),
            "The look of the liquid is wrong.",
        ));
    }
    Ok(LiquidArt {
        scale: SCALE,
        kernel,
        kernel_scale: kernel_scale as f32,
        phase: amounts(&theme.join("liquid-phase.png"))?,
        bodies: [
            span("liquid-shallow")?,
            span("liquid-middle")?,
            span("liquid-deep")?,
        ],
        foam: span("liquid-foam")?,
        surface: span("liquid-surface")?,
        look: Liquid {
            threshold: look.threshold,
            foam_speed: look.foam_speed,
            band: look.band,
        },
    })
}

pub(crate) fn failed(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

/// File name of a picture. The library's names have no path in them.
fn picture(name: &str) -> Result<String, String> {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if name.is_empty() || name.len() > 64 || !name.chars().all(plain) {
        return Err("A name of a picture is not valid.".into());
    }
    Ok(format!("{name}.png"))
}

fn file(kind: &str, name: &str) -> Result<String, String> {
    picture(&format!("{kind}-{name}"))
}

/// Reads a file, but never more than a limit.
pub(crate) fn bytes(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let mut bytes = vec![];
    let file = File::open(path).map_err(|e| failed(path, e))?;
    let read = file.take(limit + 1).read_to_end(&mut bytes);
    read.map_err(|e| failed(path, e))?;
    if bytes.len() as u64 > limit {
        return Err(failed(path, "The file is too large."));
    }
    Ok(bytes)
}

fn json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = bytes(path, MAX_JSON)?;
    let head: Head = serde_json::from_slice(&bytes).map_err(|e| failed(path, e))?;
    if head.version != VERSION {
        let reason = format!("It has version {}, not {VERSION}.", head.version);
        return Err(failed(path, reason));
    }
    serde_json::from_slice(&bytes).map_err(|e| failed(path, e))
}

/// The numbers and the colours of a picture whose pixels have 8 bits.
fn decode(path: &Path, kind: png::ColorType) -> Result<(Image, Vec<Colour>), String> {
    let source = BufReader::new(Cursor::new(bytes(path, MAX_PNG)?));
    let limits = png::Limits {
        bytes: 2 * MAX_SIDE * MAX_SIDE,
    };
    let mut decoder = png::Decoder::new_with_limits(source, limits);
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().map_err(|e| failed(path, e))?;
    let info = reader.info();
    let (w, h) = (info.width as usize, info.height as usize);
    if info.color_type != kind || info.bit_depth != png::BitDepth::Eight {
        return Err(failed(path, "The picture has another format."));
    }
    if w > MAX_SIDE || h > MAX_SIDE {
        return Err(failed(path, "The picture is too large."));
    }
    let palette = info.palette.as_deref().unwrap_or_default();
    let palette = palette.as_chunks::<3>().0.to_vec();
    let mut image = Image::new(w, h);
    reader
        .next_frame(&mut image.px)
        .map_err(|e| failed(path, e))?;
    Ok((image, palette))
}

/// A picture of palette numbers.
fn numbers(path: &Path) -> Result<Image, String> {
    Ok(decode(path, png::ColorType::Indexed)?.0)
}

/// A picture of amounts.
fn amounts(path: &Path) -> Result<Image, String> {
    Ok(decode(path, png::ColorType::Grayscale)?.0)
}

/// The colours of a picture, filled up to 256.
fn colours(path: &Path) -> Result<Vec<Colour>, String> {
    let (_, mut colours) = decode(path, png::ColorType::Indexed)?;
    colours.resize(256, [0; 3]);
    Ok(colours)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A copy of the packed library, in which a test replaces single files.
    struct Copy(PathBuf);

    impl Copy {
        fn new(name: &str) -> Self {
            let name = format!("tumblekin-library-{name}-{}", std::process::id());
            let copy = Self(std::env::temp_dir().join(name));
            link(&packed(), &copy.0);
            copy
        }

        fn replace(&self, file: &str, bytes: &[u8]) {
            let path = self.0.join(file);
            fs::remove_file(&path).unwrap();
            fs::write(path, bytes).unwrap();
        }

        fn error(&self) -> String {
            let error = Library::open(&self.0, None).err().expect("it is refused");
            assert!(error.contains(BUILD_COMMAND), "{error}");
            error
        }
    }

    impl Drop for Copy {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn packed() -> PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/build");
        folder
            .canonicalize()
            .unwrap_or_else(|_| panic!("Build the art first: {BUILD_COMMAND}"))
    }

    fn link(from: &Path, to: &Path) {
        fs::create_dir(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let to = to.join(entry.file_name());
            if entry.path().is_dir() {
                link(&entry.path(), &to);
            } else {
                symlink(entry.path(), to).unwrap();
            }
        }
    }

    /// "Library not built", and each way in which a file can be unusable.
    #[test]
    fn unusable_libraries_are_refused() {
        let copy = Copy::new("refused");
        assert!(Library::open(&copy.0, None).is_ok());
        let atlas = "lantern-falls/atlas.json";
        let text = fs::read_to_string(packed().join(atlas)).unwrap();

        let newer = text.replacen(&format!("\"version\": {VERSION}"), "\"version\": 99", 1);
        assert_ne!(newer, text);
        copy.replace(atlas, newer.as_bytes());
        assert!(copy.error().contains("It has version 99, not 1."));
        copy.replace(atlas, &text.as_bytes()[..text.len() / 2]);
        copy.error();
        copy.replace(atlas, b"");
        copy.error();
        // Larger than any limit, and without space on the disk.
        let huge = File::create(copy.0.join(atlas)).unwrap();
        huge.set_len(1 << 40).unwrap();
        assert!(copy.error().contains("The file is too large."));
        copy.replace(atlas, text.as_bytes());
        assert!(Library::open(&copy.0, None).is_ok());

        // A picture that claims to have 60,000 × 60,000 pixels.
        let layer = "lantern-falls/background-distant.png";
        let mut huge = vec![];
        let mut encoder = png::Encoder::new(&mut huge, 60_000, 60_000);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(vec![0; 768]);
        drop(encoder.write_header().unwrap());
        copy.replace(layer, &huge);
        copy.error();
        let picture = fs::read(packed().join(layer)).unwrap();
        copy.replace(layer, &picture[..picture.len() / 2]);
        copy.error();
        copy.replace(
            layer,
            &fs::read(packed().join("shared/liquid-kernel.png")).unwrap(),
        );
        assert!(copy.error().contains("another format"));
        fs::remove_file(copy.0.join(layer)).unwrap();
        copy.error();
    }

    /// Damaged numbers and bytes: each file is refused or can be used, and nothing crashes.
    #[test]
    fn damaged_libraries_do_not_crash() {
        let copy = Copy::new("damaged");
        let mut random = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |below: usize| {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            (random % below as u64) as usize
        };
        let (mut refused, mut used) = (0, 0);
        for file in [
            "lantern-falls/atlas.json",
            "lantern-falls/cycles.json",
            "lantern-falls/runtime.json",
            "lantern-falls/atlas-0.png",
            "lantern-falls/palette-dusk.png",
            "shared/atlas.json",
            "shared/liquid-kernel.png",
            "walkers/shiba/atlas.json",
            "walkers/shiba/set.json",
        ] {
            let whole = fs::read(packed().join(file)).unwrap();
            for _ in 0..12 {
                let mut bytes = whole.clone();
                if file.ends_with("json") {
                    // Another digit keeps the file readable and changes a number.
                    let digits: Vec<usize> = (0..bytes.len())
                        .filter(|i| bytes[*i].is_ascii_digit())
                        .collect();
                    for _ in 0..3 {
                        bytes[digits[next(digits.len())]] = b'0' + next(10) as u8;
                    }
                } else {
                    let i = next(bytes.len());
                    bytes[i] ^= 1 << next(8);
                }
                copy.replace(file, &bytes);
                match Library::open(&copy.0, None) {
                    Ok(library) => {
                        used += 1;
                        draw_all(library);
                    }
                    Err(_) => refused += 1,
                }
            }
            copy.replace(file, &whole);
        }
        assert!(refused > 10 && used > 10, "{refused} refused, {used} used");
    }

    fn draw_all(library: Library) {
        let level = sim::Level::sandbox();
        let mut game = crate::play::Game::new(library, level, PathBuf::new());
        game.camera.fit([1280, 720]);
        let mut picture = Image::new(1280, 720);
        for at in [[0, 118], [768, 304]] {
            game.camera.at = at;
            game.paint(&mut picture);
        }
        game.colours();
    }
}
