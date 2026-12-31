//! The files that people write: contract, themes, palettes, records and outlines.

use crate::{
    image::{self, Image},
    sound::{self, Sound},
};
use palette::{Clock, Colour, Cycle, Direction, Interpolation};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Packed into an atlas, with a pivot.
    Sprite,
    /// Lettering: one image with equal cells.
    Glyphs,
    /// Repeats in both directions.
    Pattern,
    /// Strips: top, underside, left and right. A second four is for edges that play uncovers.
    Edge,
    /// A picture as large as a level.
    Layer,
    /// Greyscale amounts, not palette numbers.
    Amount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Set {
    Shared,
    /// Drawn by every walker set, and by no theme.
    Walker,
    Core,
    Scenery,
}

/// What the frames of an asset are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Play {
    /// One after the other, and again from the start.
    Loop,
    /// One after the other. The last one stays.
    Once,
    /// Different drawings of one thing. A level or the game picks one.
    Variants,
    /// One frame for each state in `states`.
    States,
    /// The simulation value in `value` picks the frame: 0 the first, 1 the last.
    Driven,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub id: String,
    #[serde(default = "scenery")]
    pub set: Set,
    #[serde(default = "sprite")]
    pub kind: Kind,
    #[serde(default = "one")]
    pub frames: usize,
    /// Drawing area in cells. Patterns, strips and layers state their own size.
    pub size: Option<[f32; 2]>,
    /// In cells from the left top corner of the drawing area.
    pub pivot: Option<[f32; 2]>,
    pub outline: Option<String>,
    /// What several frames are. A single frame has none.
    pub play: Option<Play>,
    pub states: Option<Vec<String>>,
    pub value: Option<String>,
    /// Radians that the outline has turned in the last frame, clockwise.
    pub turn: Option<f32>,
    /// Simulation ticks for each frame.
    pub ticks: Option<u32>,
    /// Can be placed beside itself without a seam.
    #[serde(default)]
    pub tiles: bool,
    #[serde(default)]
    pub mirror: bool,
    /// Stands on the ground: the lowest pixel lies directly above the pivot.
    #[serde(default)]
    pub stands: bool,
    /// Cells that a tool may reach below the ground.
    #[serde(default)]
    pub below: f32,
    /// A theme may leave it out. Then it does not place it either.
    #[serde(default)]
    pub optional: bool,
    /// None of its pixels may cycle.
    #[serde(default)]
    pub still: bool,
    pub characters: Option<String>,
    /// Lettering: width and height of one cell in art pixels. Cells run row by row.
    pub cell: Option<[usize; 2]>,
    /// Belongs to the tool strip, which has the same art scale in every theme.
    #[serde(default)]
    pub interface: bool,
}

fn scenery() -> Set {
    Set::Scenery
}
fn sprite() -> Kind {
    Kind::Sprite
}
fn one() -> usize {
    1
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub version: u32,
    /// Art pixels for each cell in shared art, walkers and the tool strip.
    pub interface_scale: usize,
    /// Width and height of a level in cells. Every background layer covers it.
    pub level: [usize; 2],
    /// The fastest cycling that the game offers. The flash limit holds up to it.
    pub max_cycle_speed: f32,
    pub min_free_entries: usize,
    pub min_state_difference: f32,
    /// Between the outline and the light role of every walker set.
    pub min_rim_contrast: f32,
    /// Shortest time in which a walker falls asleep after a hard landing.
    pub min_landing_ticks: u32,
    /// Walker sets have colours for each of these. A colourway names one.
    pub lights: Vec<String>,
    /// Simulation values from 0 to 1 that frames can follow.
    pub values: Vec<String>,
    pub reserved: Vec<String>,
    pub cycles: Vec<String>,
    /// Ranges that a simulation value moves, and the name of that value.
    pub driven: BTreeMap<String, String>,
    pub statics: Vec<String>,
    #[serde(rename = "asset")]
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Role {
    pub name: String,
    pub first: u16,
    pub last: u16,
    #[serde(default)]
    pub purpose: String,
    /// Runs from dark to light, so that the shade table can darken it.
    #[serde(default)]
    pub ramp: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CycleEntry {
    pub name: String,
    pub first: u16,
    pub last: u16,
    pub step_ms: u32,
    pub direction: String,
    pub interpolation: String,
    pub clock: String,
    pub value_steps: Option<u8>,
}

impl CycleEntry {
    pub fn cycle(&self) -> Result<Cycle, String> {
        let bad = |what: &str, v: &str| format!("range {}: unknown {what} `{v}`", self.name);
        Ok(Cycle {
            first: self.first.try_into().map_err(|_| "entry above 255")?,
            last: self.last.try_into().map_err(|_| "entry above 255")?,
            step_ms: self.step_ms,
            direction: match self.direction.as_str() {
                "forward" => Direction::Forward,
                "reverse" => Direction::Reverse,
                v => return Err(bad("direction", v)),
            },
            interpolation: match self.interpolation.as_str() {
                "step" => Interpolation::Step,
                "smooth" => Interpolation::Smooth,
                v => return Err(bad("interpolation", v)),
            },
            clock: match self.clock.split_once(':') {
                None if self.clock == "display" => Clock::Display,
                Some(("value", name)) if !name.is_empty() => Clock::Value {
                    name: name.into(),
                    steps: self
                        .value_steps
                        .ok_or_else(|| format!("range {}: value_steps is missing", self.name))?,
                },
                _ => return Err(bad("clock", &self.clock)),
            },
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaletteFile {
    pub still_ms: u32,
    #[serde(rename = "role")]
    pub roles: Vec<Role>,
    #[serde(rename = "cycle", default)]
    pub cycles: Vec<CycleEntry>,
}

impl PaletteFile {
    pub fn role_of(&self, n: u8) -> Option<&Role> {
        self.roles
            .iter()
            .find(|r| (r.first..=r.last).contains(&u16::from(n)))
    }

    pub fn role(&self, name: &str) -> Option<&Role> {
        self.roles.iter().find(|r| r.name == name)
    }

    pub fn len(&self) -> usize {
        self.roles
            .iter()
            .map(|r| usize::from(r.last) + 1)
            .max()
            .unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.roles.is_empty()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ColourwayFile {
    colours: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub origin: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub method: String,
    #[serde(default)]
    pub licence: String,
    /// Roles whose entries the frames may use.
    #[serde(default)]
    pub roles: Vec<String>,
    /// Date of the comparison with the originality rule.
    #[serde(default)]
    pub originality_reviewed: String,
    pub source: Option<String>,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LayerMove {
    pub id: String,
    /// Share of the camera's movement that the layer follows, across and down.
    pub parallax: [f32; 2],
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    /// Cells below the surface for each darker step.
    pub shade_every: f32,
    pub shade_steps: u8,
    /// Darker steps for the wall that shows where ground has been removed, beside those of the
    /// ground at the same depth.
    pub back_steps: u8,
    /// Widest hollow, in cells between its two sides, that shows this wall at the start.
    pub hollow: u16,
    /// Rows of cells that the mist covers at the bottom of a deadly hole.
    pub mist: u16,
    /// Role whose darker steps draw the mist. It must not cycle.
    pub mist_role: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Liquid {
    pub threshold: f32,
    /// Cells for each tick above which liquid is drawn as foam.
    pub foam_speed: f32,
    /// Cells of depth for each of the three body ranges.
    pub band: f32,
}

impl Ground {
    pub fn look(&self) -> draw::Ground {
        draw::Ground {
            shade_every: self.shade_every,
            shade_steps: self.shade_steps,
            back_steps: self.back_steps,
            hollow: self.hollow,
            mist: self.mist,
        }
    }
}

impl Liquid {
    pub fn look(&self) -> draw::Liquid {
        draw::Liquid {
            threshold: self.threshold,
            foam_speed: self.foam_speed,
            band: self.band,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeFile {
    pub title: String,
    pub scale: usize,
    pub complete: bool,
    pub colourways: Vec<String>,
    pub reference: String,
    /// The light of each colourway.
    pub lights: BTreeMap<String, String>,
    pub ground: Ground,
    pub liquid: Liquid,
    #[serde(rename = "layer")]
    pub layers: Vec<LayerMove>,
    #[serde(default)]
    pub scenery: Vec<Asset>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub asset: String,
    #[serde(default)]
    pub frame: usize,
    /// Pivot position in cells.
    pub at: [f32; 2],
    #[serde(default)]
    pub mirror: bool,
    /// Drawn in front of the ground instead of behind it.
    #[serde(default)]
    pub front: bool,
    /// Tied to a device: drawn over it, and still behind the ground and the walkers.
    #[serde(default)]
    pub tied: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Dressing {
    #[serde(rename = "place", default)]
    pub places: Vec<Place>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WalkerFile {
    pub title: String,
    /// The game loads exactly one set.
    pub used_by_game: bool,
}

/// A collision shape in cells. The simulation owns the numbers.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    /// Points relative to the pivot, clockwise. `y` grows downwards.
    pub points: Vec<[f32; 2]>,
}

/// One asset with everything that was read for it.
pub struct Source {
    pub asset: Asset,
    pub record: Record,
    pub frames: Vec<Image>,
    /// Palette and alpha inside each file. Empty for greyscale amounts.
    pub embedded: Vec<(Vec<Colour>, Vec<u8>)>,
    pub paths: Vec<PathBuf>,
}

/// The shared art, one theme, or one walker set.
pub struct Collection {
    pub name: String,
    pub scale: usize,
    pub palette: PaletteFile,
    /// Colours by colourway, or by light for a walker set. The first is the reference.
    pub colourways: Vec<(String, Vec<Colour>)>,
    pub sources: Vec<Source>,
    pub theme: Option<ThemeFile>,
    pub walkers: Option<WalkerFile>,
    pub dressings: BTreeMap<String, Dressing>,
}

impl Collection {
    /// Art pixels for each cell of this asset.
    pub fn scale_of(&self, asset: &Asset, contract: &Contract) -> usize {
        if asset.interface {
            contract.interface_scale
        } else {
            self.scale
        }
    }

    pub fn source(&self, id: &str) -> Option<&Source> {
        self.sources.iter().find(|s| s.asset.id == id)
    }

    pub fn cycles(&self) -> Vec<Cycle> {
        self.palette
            .cycles
            .iter()
            .filter_map(|c| c.cycle().ok())
            .collect()
    }
}

pub struct Library {
    pub root: PathBuf,
    pub contract: Contract,
    pub outlines: BTreeMap<String, Outline>,
    pub shared: Collection,
    pub themes: Vec<Collection>,
    pub walkers: Vec<Collection>,
    pub sounds: Vec<Sound>,
}

impl Library {
    pub fn collections(&self) -> impl Iterator<Item = &Collection> {
        std::iter::once(&self.shared)
            .chain(&self.themes)
            .chain(&self.walkers)
    }
}

/// Entries that only walker sets draw with and give colours to.
pub fn is_walker_role(name: &str) -> bool {
    name.starts_with("walker-")
}

pub fn read_toml<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Entries of a directory in name order, or nothing when it does not exist.
fn list(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    out.sort();
    out
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn colour(text: &str) -> Option<Colour> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let part = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

/// Reads the colours of the roles that `own` accepts. The others come from `rest`.
fn read_colourway(
    path: &Path,
    palette: &PaletteFile,
    own: impl Fn(&str) -> bool,
    rest: &[Colour],
    problems: &mut Vec<String>,
) -> Result<Vec<Colour>, String> {
    let file: ColourwayFile = read_toml(path)?;
    let mut out = vec![[0; 3]; palette.len()];
    for role in &palette.roles {
        if !own(&role.name) {
            if file.colours.contains_key(&role.name) {
                problems.push(format!(
                    "{}: role {} gets its colours elsewhere",
                    path.display(),
                    role.name
                ));
            }
            for n in role.first..=role.last {
                if let Some(c) = rest.get(usize::from(n)) {
                    out[usize::from(n)] = *c;
                }
            }
            continue;
        }
        let given = file
            .colours
            .get(&role.name)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for n in role.first..=role.last {
            match given.get(usize::from(n - role.first)).map(|t| colour(t)) {
                Some(Some(c)) => out[usize::from(n)] = c,
                Some(None) => problems.push(format!(
                    "{}: entry {n} of role {} is not a colour",
                    path.display(),
                    role.name
                )),
                None => problems.push(format!(
                    "{}: no colour for entry {n} of role {}",
                    path.display(),
                    role.name
                )),
            }
        }
        if given.len() > usize::from(role.last - role.first) + 1 {
            problems.push(format!(
                "{}: too many colours for role {}",
                path.display(),
                role.name
            ));
        }
    }
    for name in file.colours.keys().filter(|n| palette.role(n).is_none()) {
        problems.push(format!("{}: unknown role {name}", path.display()));
    }
    Ok(out)
}

fn read_sources(
    dir: &Path,
    expected: &[Asset],
    problems: &mut Vec<String>,
) -> Result<Vec<Source>, String> {
    let mut found = BTreeSet::new();
    // Sounds have no frames. `sound::load` reads them.
    let sounds = Path::new("shared").join(sound::FOLDER);
    let art = |p: &PathBuf| p.is_dir() && !p.ends_with(&sounds);
    for group in list(dir).into_iter().filter(art) {
        for path in list(&group) {
            found.insert(format!("{}.{}", stem(&group), stem(&path)));
        }
    }
    let mut out = Vec::new();
    for asset in expected {
        let (group, name) = asset.id.split_once('.').unwrap_or(("", &asset.id));
        let base = dir.join(group).join(name);
        let record_path = base.with_extension("toml");
        if !found.remove(&asset.id) {
            if asset.optional {
                continue;
            }
            problems.push(format!("{}: {} is missing", dir.display(), asset.id));
            continue;
        }
        if !record_path.exists() {
            problems.push(format!("{}: {} has no record", dir.display(), asset.id));
            continue;
        }
        let record = read_toml(&record_path)?;
        let paths = list(&base);
        let (mut frames, mut embedded) = (Vec::new(), Vec::new());
        for (i, path) in paths.iter().enumerate() {
            if path
                .file_name()
                .is_none_or(|n| *n != *format!("{i:02}.png"))
            {
                problems.push(format!("{}: expected {i:02}.png", path.display()));
            }
            if asset.kind == Kind::Amount {
                frames.push(image::read_amounts(path)?);
            } else {
                let file = image::read_indexed(path)?;
                frames.push(file.image);
                embedded.push((file.palette, file.alpha));
            }
        }
        out.push(Source {
            asset: asset.clone(),
            record,
            frames,
            embedded,
            paths,
        });
    }
    for id in found {
        problems.push(format!(
            "{}: {id} is not listed for this folder",
            dir.display()
        ));
    }
    Ok(out)
}

/// Reads the whole library. Unreadable files stop it. Faults inside readable
/// files are added to `problems`.
pub fn load(root: &Path, problems: &mut Vec<String>) -> Result<Library, String> {
    let contract: Contract = read_toml(&root.join("contract.toml"))?;
    let mut outlines = BTreeMap::new();
    for path in list(&root.join("collision")) {
        outlines.insert(stem(&path), read_toml(&path)?);
    }
    let of = |set: Set| -> Vec<Asset> {
        contract
            .assets
            .iter()
            .filter(|a| a.set == set)
            .cloned()
            .collect()
    };

    let shared_dir = root.join("shared");
    let shared_palette = PaletteFile {
        still_ms: 0,
        cycles: Vec::new(),
        roles: contract
            .reserved
            .iter()
            .enumerate()
            .map(|(n, name)| Role {
                name: name.clone(),
                first: n as u16,
                last: n as u16,
                purpose: "Reserved by the contract".into(),
                ramp: false,
            })
            .collect(),
    };
    let reference = read_colourway(
        &shared_dir.join("reference.toml"),
        &shared_palette,
        |_| true,
        &[],
        problems,
    )?;
    let shared = Collection {
        name: "shared".into(),
        scale: contract.interface_scale,
        sources: read_sources(&shared_dir, &of(Set::Shared), problems)?,
        colourways: vec![("reference".into(), reference.clone())],
        palette: shared_palette.clone(),
        theme: None,
        walkers: None,
        dressings: BTreeMap::new(),
    };

    let mut themes = Vec::new();
    for dir in list(&root.join("themes"))
        .into_iter()
        .filter(|p| p.is_dir())
    {
        let theme: ThemeFile = read_toml(&dir.join("theme.toml"))?;
        let palette: PaletteFile = read_toml(&dir.join("palette.toml"))?;
        let mut names = theme.colourways.clone();
        names.sort_by_key(|n| *n != theme.reference);
        let mut colourways = Vec::new();
        for name in names {
            let path = dir.join("colourways").join(&name).with_extension("toml");
            let own = |role: &str| !is_walker_role(role);
            let colours = read_colourway(&path, &palette, own, &reference, problems)?;
            colourways.push((name, colours));
        }
        let mut dressings = BTreeMap::new();
        for path in list(&dir.join("dressing")) {
            dressings.insert(stem(&path), read_toml(&path)?);
        }
        let expected = [of(Set::Core), theme.scenery.clone()].concat();
        themes.push(Collection {
            name: stem(&dir),
            scale: theme.scale,
            sources: read_sources(&dir.join("sources"), &expected, problems)?,
            colourways,
            palette,
            theme: Some(theme),
            walkers: None,
            dressings,
        });
    }
    let mut walkers = Vec::new();
    for dir in list(&root.join("walkers"))
        .into_iter()
        .filter(|p| p.is_dir())
    {
        let mut colourways = Vec::new();
        for light in &contract.lights {
            let path = dir.join("colours").join(light).with_extension("toml");
            let colours =
                read_colourway(&path, &shared_palette, is_walker_role, &reference, problems)?;
            colourways.push((light.clone(), colours));
        }
        walkers.push(Collection {
            name: stem(&dir),
            scale: contract.interface_scale,
            sources: read_sources(&dir.join("sources"), &of(Set::Walker), problems)?,
            colourways,
            palette: shared_palette.clone(),
            theme: None,
            walkers: Some(read_toml(&dir.join("set.toml"))?),
            dressings: BTreeMap::new(),
        });
    }
    Ok(Library {
        root: root.into(),
        contract,
        outlines,
        shared,
        themes,
        walkers,
        sounds: sound::load(root, problems)?,
    })
}
