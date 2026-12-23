//! Turns the sources into the files that the game loads.

use crate::{
    draw,
    image::{self, Image},
    model::{Collection, Kind, Library, Play, Set, Source, is_walker_role},
    sound,
};
use palette::Colour;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub const VERSION: u32 = 1;
const PAGE: usize = 4096;
const PAGES: usize = 2;
/// Narrower than the limit, because the art of a theme does not fill a full page.
const WIDTH: usize = 2048;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Frame {
    pub page: usize,
    /// x, y, width and height in art pixels.
    pub rect: [usize; 4],
    /// From the left top corner of the rectangle. It can lie outside.
    pub pivot: [i32; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub set: Set,
    /// Art pixels for each cell of this asset.
    pub scale: usize,
    pub play: Option<Play>,
    pub states: Option<Vec<String>>,
    /// The simulation value that picks the frame: `round(value * (frames - 1))`.
    pub value: Option<String>,
    /// Radians that the last frame has turned, clockwise.
    pub turn: Option<f32>,
    pub ticks: Option<u32>,
    pub tiles: bool,
    pub mirror: bool,
    pub characters: Option<String>,
    /// Lettering: width and height of one cell. Cells run row by row.
    pub cell: Option<[usize; 2]>,
    pub frames: Vec<Frame>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Atlas {
    pub version: u32,
    pub collection: String,
    pub scale: usize,
    pub interface_scale: usize,
    pub pages: Vec<String>,
    pub assets: BTreeMap<String, Entry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Span {
    pub first: u16,
    pub last: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CycleData {
    pub name: String,
    pub first: u16,
    pub last: u16,
    pub step_ms: u32,
    pub direction: String,
    pub interpolation: String,
    pub clock: String,
    pub value_steps: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cycles {
    pub version: u32,
    pub still_ms: u32,
    pub max_speed: f32,
    pub cycles: Vec<CycleData>,
    pub roles: BTreeMap<String, Span>,
    pub colourways: Vec<String>,
}

/// Cells that an edge strip covers on each side of the border.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cover {
    pub air: i32,
    pub ground: i32,
}

/// The top and side strips start with air, and the underside with ground. The
/// right strip is the left one turned round.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripCells {
    pub top: Cover,
    pub under: Cover,
    pub side: Cover,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Runtime {
    pub version: u32,
    pub title: String,
    /// The light of each colourway: which colours a walker set shows.
    pub lights: BTreeMap<String, String>,
    pub strips: StripCells,
    /// Cells below ground that stay dry without making a surface.
    pub liquid_gap: i32,
    pub ground: crate::model::Ground,
    pub liquid: crate::model::Liquid,
    pub layers: Vec<crate::model::LayerMove>,
    pub dressing: BTreeMap<String, crate::model::Dressing>,
}

/// What the game must know about a walker set besides its frames.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalkerSet {
    pub version: u32,
    pub title: String,
    pub used_by_game: bool,
    /// Palette numbers that `colours-<light>.png` fills.
    pub entries: Span,
    pub lights: Vec<String>,
}

/// Folder of the walker sets inside the output.
pub const WALKERS: &str = "walkers";

pub(crate) fn json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let mut text =
        serde_json::to_string_pretty(value).map_err(|e| format!("{}: {e}", path.display()))?;
    text.push('\n');
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

struct Item<'a> {
    source: &'a Source,
    frame: usize,
    /// Drawn part of the frame.
    rect: (usize, usize, usize, usize),
}

/// Page and position of one frame.
type Spot = (usize, usize, usize);

/// Places frames in rows, highest first and then by name. Returns page and
/// position for each item, and the height used on each page.
fn place(items: &[Item]) -> Result<(Vec<Spot>, Vec<usize>), String> {
    let (mut page, mut x, mut y, mut row) = (0, 1, 1, 0);
    let mut spots = Vec::new();
    let mut heights = vec![0];
    for item in items {
        let (w, h) = (item.rect.2, item.rect.3);
        if w + 2 > WIDTH || h + 2 > PAGE {
            return Err(format!(
                "{}: a frame of {w} × {h} is larger than a page",
                item.source.asset.id
            ));
        }
        if x + w + 1 > WIDTH {
            (x, y, row) = (1, y + row + 1, 0);
        }
        if y + h + 1 > PAGE {
            (page, x, y, row) = (page + 1, 1, 1, 0);
            heights.push(0);
        }
        spots.push((page, x, y));
        row = row.max(h);
        heights[page] = heights[page].max(y + h + 1);
        x += w + 1;
    }
    if heights.len() > PAGES {
        return Err(format!(
            "the frames need {} pages of {WIDTH} × {PAGE}, and {PAGES} are allowed",
            heights.len()
        ));
    }
    Ok((spots, heights))
}

fn pack(c: &Collection, lib: &Library, dir: &Path) -> Result<(), String> {
    let reference = &c.colourways[0].1;
    let mut items: Vec<Item> = Vec::new();
    for source in &c.sources {
        if !matches!(source.asset.kind, Kind::Sprite | Kind::Glyphs) {
            continue;
        }
        for (frame, art) in source.frames.iter().enumerate() {
            // Lettering keeps its equal cells.
            let rect = match source.asset.kind {
                Kind::Glyphs => (0, 0, art.w, art.h),
                _ => art.bounds().unwrap_or((0, 0, 1, 1)),
            };
            items.push(Item {
                source,
                frame,
                rect,
            });
        }
    }
    items.sort_by(|a, b| {
        (b.rect.3, &a.source.asset.id, a.frame).cmp(&(a.rect.3, &b.source.asset.id, b.frame))
    });
    let (spots, heights) = place(&items)?;
    let mut pages: Vec<Image> = heights.iter().map(|h| Image::new(WIDTH, *h)).collect();
    let mut assets: BTreeMap<String, Entry> = BTreeMap::new();
    for source in &c.sources {
        assets.insert(
            source.asset.id.clone(),
            Entry {
                set: source.asset.set,
                scale: c.scale_of(&source.asset, &lib.contract),
                play: source.asset.play,
                states: source.asset.states.clone(),
                value: source.asset.value.clone(),
                turn: source.asset.turn,
                ticks: source.asset.ticks,
                tiles: source.asset.tiles,
                mirror: source.asset.mirror,
                characters: source.asset.characters.clone(),
                cell: source.asset.cell,
                frames: Vec::new(),
            },
        );
    }
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&i| (&items[i].source.asset.id, items[i].frame));
    for i in order {
        let (item, (page, x, y)) = (&items[i], spots[i]);
        let (rx, ry, w, h) = item.rect;
        let art = &item.source.frames[item.frame];
        for j in 0..h {
            let from = (ry + j) * art.w + rx;
            let to = (y + j) * WIDTH + x;
            pages[page].px[to..to + w].copy_from_slice(&art.px[from..from + w]);
        }
        let asset = &item.source.asset;
        let scale = c.scale_of(asset, &lib.contract) as f32;
        let pivot = asset.pivot.unwrap_or([0.0, 0.0]);
        if let Some(entry) = assets.get_mut(&asset.id) {
            entry.frames.push(Frame {
                page,
                rect: [x, y, w, h],
                pivot: [
                    (pivot[0] * scale).round() as i32 - rx as i32,
                    (pivot[1] * scale).round() as i32 - ry as i32,
                ],
            });
        }
    }
    let mut names = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        let name = format!("atlas-{i}.png");
        image::write(&dir.join(&name), page, Some(reference))?;
        names.push(name);
    }
    json(
        &dir.join("atlas.json"),
        &Atlas {
            version: VERSION,
            collection: c.name.clone(),
            scale: c.scale,
            interface_scale: lib.contract.interface_scale,
            pages: names,
            assets,
        },
    )?;

    for source in &c.sources {
        let name = source.asset.id.replace('.', "-");
        let several = source.asset.frames > 1;
        if matches!(source.asset.kind, Kind::Sprite | Kind::Glyphs) {
            continue;
        }
        let colours = (source.asset.kind != Kind::Amount).then_some(reference.as_slice());
        for (i, art) in source.frames.iter().enumerate() {
            let file = if several {
                format!("{name}-{i}.png")
            } else {
                format!("{name}.png")
            };
            image::write(&dir.join(file), art, colours)?;
        }
    }
    Ok(())
}

/// For each number, the next darker number of its ramp, or itself.
pub fn shade_table(c: &Collection) -> Vec<u8> {
    let mut table: Vec<u8> = (0..=255).collect();
    for role in c.palette.roles.iter().filter(|r| r.ramp) {
        for n in role.first + 1..=role.last {
            table[usize::from(n)] = (n - 1) as u8;
        }
    }
    table
}

fn pack_theme(c: &Collection, lib: &Library, dir: &Path) -> Result<(), String> {
    let theme = c
        .theme
        .as_ref()
        .ok_or_else(|| format!("{} is not a theme", c.name))?;
    for (name, colours) in &c.colourways {
        let mut full: Vec<Colour> = colours.clone();
        full.resize(256, [0; 3]);
        let row = Image {
            w: 256,
            h: 1,
            px: (0..=255).collect(),
        };
        image::write(&dir.join(format!("palette-{name}.png")), &row, Some(&full))?;
    }
    let shade = Image {
        w: 256,
        h: 1,
        px: shade_table(c),
    };
    image::write(&dir.join("shade.png"), &shade, None)?;
    json(
        &dir.join("cycles.json"),
        &Cycles {
            version: VERSION,
            still_ms: c.palette.still_ms,
            max_speed: lib.contract.max_cycle_speed,
            cycles: c
                .palette
                .cycles
                .iter()
                .map(|r| CycleData {
                    name: r.name.clone(),
                    first: r.first,
                    last: r.last,
                    step_ms: r.step_ms,
                    direction: r.direction.clone(),
                    interpolation: r.interpolation.clone(),
                    clock: r.clock.clone(),
                    value_steps: r.value_steps,
                })
                .collect(),
            roles: c
                .palette
                .roles
                .iter()
                .map(|r| {
                    let span = Span {
                        first: r.first,
                        last: r.last,
                    };
                    (r.name.clone(), span)
                })
                .collect(),
            colourways: c.colourways.iter().map(|(n, _)| n.clone()).collect(),
        },
    )?;
    json(
        &dir.join("runtime.json"),
        &Runtime {
            version: VERSION,
            title: theme.title.clone(),
            lights: theme.lights.clone(),
            strips: StripCells {
                top: Cover {
                    air: draw::TOP[0],
                    ground: draw::TOP[1],
                },
                under: Cover {
                    air: draw::UNDER[1],
                    ground: draw::UNDER[0],
                },
                side: Cover {
                    air: draw::SIDE[0],
                    ground: draw::SIDE[1],
                },
            },
            liquid_gap: draw::GAP,
            ground: theme.ground.clone(),
            liquid: theme.liquid.clone(),
            layers: theme.layers.clone(),
            dressing: c.dressings.clone(),
        },
    )
}

fn pack_walkers(c: &Collection, dir: &Path) -> Result<(), String> {
    let set = c
        .walkers
        .as_ref()
        .ok_or_else(|| format!("{} is not a walker set", c.name))?;
    let own: Vec<u16> = c
        .palette
        .roles
        .iter()
        .filter(|r| is_walker_role(&r.name))
        .flat_map(|r| r.first..=r.last)
        .collect();
    let (Some(&first), Some(&last)) = (own.first(), own.last()) else {
        return Err("contract.toml: no number is reserved for walkers".into());
    };
    for (light, colours) in &c.colourways {
        let part = &colours[usize::from(first)..=usize::from(last)];
        let row = Image {
            w: part.len(),
            h: 1,
            px: (0..part.len() as u8).collect(),
        };
        image::write_colours(&dir.join(format!("colours-{light}.png")), &row, part)?;
    }
    json(
        &dir.join("set.json"),
        &WalkerSet {
            version: VERSION,
            title: set.title.clone(),
            used_by_game: set.used_by_game,
            entries: Span { first, last },
            lights: c.colourways.iter().map(|(n, _)| n.clone()).collect(),
        },
    )
}

/// The generated list of assets with their records.
pub fn asset_list(lib: &Library) -> String {
    let mut out = String::from(
        "# Assets\n\nGenerated by `assets build` from the records. Do not edit.\n\n\
         The licence text is in `LICENSE` at the root of the repository.\n",
    );
    for c in lib.collections() {
        let title = match (&c.theme, &c.walkers) {
            (Some(t), _) => t.title.clone(),
            (_, Some(w)) if w.used_by_game => format!("Walkers: {}, used by the game", w.title),
            (_, Some(w)) => format!("Walkers: {}, not used by the game yet", w.title),
            _ => "Shared".into(),
        };
        out += &format!(
            "\n## {}\n\n| Asset | Frames | Origin | Author | Method | Licence | Originality compared |\n|---|---:|---|---|---|---|---|\n",
            title
        );
        let mut sources: Vec<&Source> = c.sources.iter().collect();
        sources.sort_by_key(|s| &s.asset.id);
        for s in sources {
            let r = &s.record;
            let origin = match (&r.source, &r.sha256) {
                (Some(path), Some(hash)) => format!("{}: `{path}`, SHA-256 `{hash}`", r.origin),
                _ => r.origin.clone(),
            };
            out += &format!(
                "| `{}` | {} | {origin} | {} | {} | {} | {} |\n",
                s.asset.id,
                s.frames.len(),
                r.author,
                r.method,
                r.licence,
                r.originality_reviewed
            );
        }
    }
    if !lib.sounds.is_empty() {
        out += "\n## Sounds\n\n| Sound | Title | Seconds | Author | Method | Licence | Originality | Compared |\n|---|---|---:|---|---|---|---|---|\n";
    }
    for s in &lib.sounds {
        let r = &s.score.record;
        out += &format!(
            "| `{}` | {} | {:.2} | {} | {} | {} | {} | {} |\n",
            s.id,
            s.score.title,
            s.score.seconds(),
            r.author,
            r.method,
            r.licence,
            r.originality,
            r.originality_reviewed
        );
    }
    out
}

/// Where the generated list belongs, next to the library's folder.
pub fn list_path(root: &Path) -> PathBuf {
    root.join("../docs/assets.md")
}

/// Writes everything beside the old output and swaps the two only at the end.
pub fn build(lib: &Library) -> Result<PathBuf, String> {
    let done = lib.root.join("build");
    let fresh = lib.root.join(format!(".build-{}", std::process::id()));
    let io = |e: std::io::Error| format!("{}: {e}", done.display());
    let list = list_path(&lib.root);
    let fresh_list = list.with_extension(format!("md-{}", std::process::id()));
    let write = || -> Result<(), String> {
        fs::write(&fresh_list, asset_list(lib))
            .map_err(|e| format!("{}: {e}", fresh_list.display()))?;
        fs::create_dir_all(&fresh).map_err(io)?;
        for c in lib.collections() {
            let dir = match c.walkers {
                Some(_) => fresh.join(WALKERS).join(&c.name),
                None => fresh.join(&c.name),
            };
            fs::create_dir_all(&dir).map_err(io)?;
            pack(c, lib, &dir)?;
            if c.theme.is_some() {
                pack_theme(c, lib, &dir)?;
            }
            if c.walkers.is_some() {
                pack_walkers(c, &dir)?;
            }
        }
        sound::pack(&lib.sounds, &fresh)?;
        Ok(())
    };
    // The old output stays after a fault. The incomplete one is of no use.
    let give_up = |e: String| {
        fs::remove_dir_all(&fresh).ok();
        fs::remove_file(&fresh_list).ok();
        Err(e)
    };
    if let Err(e) = write() {
        return give_up(e);
    }
    let old = lib.root.join(format!(".old-{}", std::process::id()));
    let had = done.exists();
    if had && let Err(e) = fs::rename(&done, &old) {
        return give_up(io(e));
    }
    let swapped = fs::rename(&fresh, &done).map_err(io).and_then(|()| {
        fs::rename(&fresh_list, &list).map_err(|e| format!("{}: {e}", list.display()))
    });
    if let Err(e) = swapped {
        fs::remove_dir_all(&done).ok();
        if had {
            fs::rename(&old, &done).map_err(io)?;
        }
        return give_up(e);
    }
    if had {
        fs::remove_dir_all(&old).map_err(io)?;
    }
    Ok(done)
}
