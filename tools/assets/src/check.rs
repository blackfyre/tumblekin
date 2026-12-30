//! Finds faults. `sources` reports what would break a build. `art` measures
//! whether the finished art keeps the limits of the specification.

use crate::{
    draw::{self, Grid, GroundArt, LiquidArt, Particle, Side},
    image::Image,
    lightness,
    model::{
        Asset, Collection, Contract, Kind, Library, Outline, Play, Set, Source, is_walker_role,
    },
    pack, sound,
};
use palette::{Clock, Colour, Cycle, contrast, evaluate, luminance};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

const RESERVED: usize = 24;

/// A still part of a piece of scenery, which may otherwise repeat another piece.
struct Added {
    id: &'static str,
    /// The piece that it repeats, if any.
    of: Option<&'static str>,
    part: &'static str,
    area: Area,
}

/// In cells.
enum Area {
    /// Left, top, right and bottom.
    Box([f32; 4]),
    /// Middle and radius.
    Disc([f32; 2], f32),
}

impl Area {
    fn holds(&self, x: usize, y: usize, scale: f32) -> bool {
        let (x, y) = (x as f32, y as f32);
        match self {
            Area::Box(b) => {
                let [left, top] = [b[0], b[1]].map(|v| (v * scale).floor());
                let [right, bottom] = [b[2], b[3]].map(|v| (v * scale).ceil());
                (left..right).contains(&x) && (top..bottom).contains(&y)
            }
            Area::Disc(at, radius) => {
                let [dx, dy] = [x + 0.5 - at[0] * scale, y + 0.5 - at[1] * scale];
                dx.hypot(dy) <= radius * scale + 0.5
            }
        }
    }
}

const ADDED: [Added; 4] = [
    // The empty window keeps still too, so that it is not taken for the exit.
    Added {
        id: "scenery.cottage",
        of: None,
        part: "window",
        area: Area::Disc([38.0, 29.0], 7.5),
    },
    Added {
        id: "scenery.cottage-shadow",
        of: Some("scenery.cottage"),
        part: "window",
        area: Area::Disc([38.0, 29.0], 7.5),
    },
    Added {
        id: "scenery.lantern-post-ribbon",
        of: Some("scenery.lantern-post"),
        part: "ribbon",
        area: Area::Box([2.5, 15.5, 7.0, 19.5]),
    },
    Added {
        id: "scenery.ribbon",
        of: None,
        part: "ribbon",
        area: Area::Box([0.0, 0.0, 5.0, 4.0]),
    },
];

pub(crate) fn hyphenated(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_id(id: &str) -> bool {
    id.split_once('.')
        .is_some_and(|(group, name)| hyphenated(group) && hyphenated(name))
}

/// Faults in the files. An empty list means that the library can be built.
pub fn sources(lib: &Library) -> Vec<String> {
    let mut p = sound::sources(&lib.sounds);
    contract(lib, &mut p);
    inventory(lib, &mut p);
    walker_sets(lib, &mut p);
    for c in lib.collections() {
        palette_file(c, &lib.contract, &mut p);
        for s in &c.sources {
            record(lib, c, s, &mut p);
            frames(c, s, &lib.contract, &mut p);
        }
        if let Some(theme) = &c.theme {
            theme_file(c, theme, lib, &mut p);
        }
    }
    let taken = [lib.shared.name.as_str(), "walkers"];
    for c in lib
        .themes
        .iter()
        .filter(|c| taken.contains(&c.name.as_str()))
    {
        p.push(format!(
            "{}: this name belongs to another part of the library, a theme cannot have it",
            c.name
        ));
    }
    p
}

/// The game uses exactly one walker set.
fn walker_sets(lib: &Library, p: &mut Vec<String>) {
    let used: Vec<&str> = lib
        .walkers
        .iter()
        .filter(|c| c.walkers.as_ref().is_some_and(|w| w.used_by_game))
        .map(|c| c.name.as_str())
        .collect();
    if used.len() != 1 {
        p.push(format!(
            "walkers: exactly one set must have used_by_game = true, found {} ({})",
            used.len(),
            used.join(", ")
        ));
    }
}

fn contract(lib: &Library, p: &mut Vec<String>) {
    let c = &lib.contract;
    if c.version != pack::VERSION {
        p.push(format!(
            "contract.toml: version {} is not supported, this tool reads version {}",
            c.version,
            pack::VERSION
        ));
    }
    if c.reserved.len() != RESERVED {
        p.push(format!(
            "contract.toml: {} reserved numbers, expected {RESERVED}",
            c.reserved.len()
        ));
    }
    let mut seen = BTreeSet::new();
    let scenery = lib.themes.iter().filter_map(|t| t.theme.as_ref());
    for a in c.assets.iter() {
        if !seen.insert(&a.id) {
            p.push(format!("contract.toml: {} is listed twice", a.id));
        }
        asset(a, "contract.toml", lib, p);
    }
    for theme in scenery {
        for a in &theme.scenery {
            let place = format!("{}: theme.toml", theme.title);
            if a.set != Set::Scenery || !a.id.starts_with("scenery.") || a.outline.is_some() {
                p.push(format!(
                    "{place}: {} must be scenery and cannot have a collision outline",
                    a.id
                ));
            }
            asset(a, &place, lib, p);
        }
    }
}

fn asset(a: &Asset, place: &str, lib: &Library, p: &mut Vec<String>) {
    if !valid_id(&a.id) {
        p.push(format!(
            "{place}: `{}` is not a name of the form group.name",
            a.id
        ));
    }
    if a.kind == Kind::Sprite && (a.size.is_none() || a.pivot.is_none()) {
        p.push(format!("{place}: {} has no size or no pivot", a.id));
    }
    if a.kind == Kind::Sprite {
        let timed = matches!(a.play, Some(Play::Loop | Play::Once));
        if (a.frames > 1) != a.play.is_some() || timed != a.ticks.is_some() {
            p.push(format!(
                "{place}: {} must state what its {} frames are, and ticks only when they play",
                a.id, a.frames
            ));
        }
        let driven = a.play == Some(Play::Driven);
        match &a.value {
            Some(v) if driven && !lib.contract.values.contains(v) => p.push(format!(
                "{place}: {} follows the value {v}, which the contract does not list",
                a.id
            )),
            v if v.is_some() != driven || (a.turn.is_some() && !driven) => p.push(format!(
                "{place}: {} must name a value, and may state a turn, only when its frames are driven",
                a.id
            )),
            _ => {}
        }
        let states = a.states.as_ref().map(Vec::len);
        if states != (a.play == Some(Play::States)).then_some(a.frames) {
            p.push(format!(
                "{place}: {} must name one state for each of its {} frames",
                a.id, a.frames
            ));
        }
    }
    let solid = a.id.starts_with("walker.") || a.id.starts_with("body.") || a.id == "catapult.arm";
    match &a.outline {
        None if solid => p.push(format!("{place}: {} names no collision outline", a.id)),
        Some(name) if !lib.outlines.contains_key(name) => p.push(format!(
            "{place}: {} names the outline {name}, which does not exist",
            a.id
        )),
        _ => {}
    }
}

/// The inventory document and the lists for the tool name the same assets.
fn inventory(lib: &Library, p: &mut Vec<String>) {
    let path = lib.root.join("../docs/asset-inventory.md");
    let Ok(text) = fs::read_to_string(&path) else {
        p.push(format!("{}: cannot be read", path.display()));
        return;
    };
    let written: BTreeSet<&str> = text
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|w| valid_id(w))
        .collect();
    let listed: BTreeSet<&str> = lib
        .contract
        .assets
        .iter()
        .chain(
            lib.themes
                .iter()
                .filter_map(|t| t.theme.as_ref())
                .flat_map(|t| &t.scenery),
        )
        .map(|a| a.id.as_str())
        .collect();
    let groups: BTreeSet<&str> = listed.iter().filter_map(|i| i.split('.').next()).collect();
    for id in listed.difference(&written) {
        p.push(format!("{}: does not list {id}", path.display()));
    }
    for id in written.difference(&listed) {
        // File names such as `contract.toml` have no asset group.
        if id.split('.').next().is_some_and(|g| groups.contains(g)) {
            p.push(format!(
                "{}: lists {id}, which is in neither the contract nor a theme",
                path.display()
            ));
        }
    }
}

fn palette_file(c: &Collection, contract: &Contract, p: &mut Vec<String>) {
    let (name, file) = (&c.name, &c.palette);
    if file.len() > 256 {
        p.push(format!(
            "{name}: the palette needs {} entries, at most 256 are allowed",
            file.len()
        ));
        return;
    }
    let mut owner: Vec<Option<&str>> = vec![None; file.len()];
    let mut names = BTreeSet::new();
    for r in &file.roles {
        if !names.insert(&r.name) {
            p.push(format!("{name}: role {} is defined twice", r.name));
        }
        if r.purpose.trim().is_empty() {
            p.push(format!("{name}: role {} states no purpose", r.name));
        }
        if r.first > r.last {
            p.push(format!("{name}: role {} ends before it starts", r.name));
        }
        for n in r.first..=r.last {
            match owner[usize::from(n)] {
                Some(other) => p.push(format!(
                    "{name}: entry {n} belongs to {other} and to {}",
                    r.name
                )),
                None => owner[usize::from(n)] = Some(&r.name),
            }
        }
    }
    for (n, _) in owner.iter().enumerate().filter(|(_, o)| o.is_none()) {
        p.push(format!("{name}: entry {n} has no role"));
    }
    for (n, wanted) in contract.reserved.iter().enumerate() {
        let found = owner.get(n).copied().flatten().unwrap_or("no role");
        if found != wanted {
            p.push(format!(
                "{name}: number {n} is reserved for {wanted}, but belongs to {found}"
            ));
        }
    }

    let mut used: BTreeMap<u16, &str> = BTreeMap::new();
    for r in &file.cycles {
        if let Err(e) = r.cycle() {
            p.push(format!("{name}: {e}"));
        }
        if r.first >= r.last || usize::from(r.last) >= file.len() {
            p.push(format!(
                "{name}: range {} runs from {} to {}, outside the palette or without 2 entries",
                r.name, r.first, r.last
            ));
            continue;
        }
        if usize::from(r.first) < RESERVED {
            p.push(format!(
                "{name}: range {} contains the reserved number {}",
                r.name, r.first
            ));
        }
        if !(16..=60_000).contains(&r.step_ms) {
            p.push(format!(
                "{name}: range {} has a step of {} ms, allowed are 16 to 60000",
                r.name, r.step_ms
            ));
        }
        for n in r.first..=r.last {
            if let Some(other) = used.insert(n, &r.name) {
                p.push(format!(
                    "{name}: ranges {other} and {} share entry {n}",
                    r.name
                ));
            }
        }
    }
}

fn theme_file(c: &Collection, theme: &crate::model::ThemeFile, lib: &Library, p: &mut Vec<String>) {
    let name = &c.name;
    if !(1..=2).contains(&theme.scale) {
        p.push(format!("{name}: art scale {} is not 1 or 2", theme.scale));
    }
    if !theme.colourways.contains(&theme.reference) {
        p.push(format!(
            "{name}: the reference colourway {} is not in the list",
            theme.reference
        ));
    }
    for way in &theme.colourways {
        match theme.lights.get(way) {
            Some(light) if lib.contract.lights.contains(light) => {}
            Some(light) => p.push(format!(
                "{name}: colourway {way} names the unknown light {light}"
            )),
            None => p.push(format!("{name}: colourway {way} names no light")),
        }
    }
    let free = 256usize.saturating_sub(c.palette.len());
    let wanted = lib.contract.min_free_entries;
    if theme.complete && free < wanted {
        p.push(format!(
            "{name}: {free} palette entries are free and {wanted} are required"
        ));
    }
    for wanted in lib.contract.cycles.iter().chain(lib.contract.driven.keys()) {
        match c.palette.cycles.iter().find(|r| r.name == *wanted) {
            None => p.push(format!("{name}: the cycle range {wanted} is missing")),
            Some(r) => {
                let value = lib.contract.driven.get(wanted);
                let clock = value.map_or("display".into(), |v| format!("value:{v}"));
                if r.clock != clock {
                    p.push(format!(
                        "{name}: range {wanted} follows the wrong clock `{}`, expected `{clock}`",
                        r.clock
                    ));
                }
                if c.palette
                    .role(wanted)
                    .is_none_or(|role| (role.first, role.last) != (r.first, r.last))
                {
                    p.push(format!("{name}: range {wanted} does not cover its role"));
                }
            }
        }
    }
    for wanted in &lib.contract.statics {
        match c.palette.role(wanted) {
            None => p.push(format!("{name}: the role {wanted} is missing")),
            Some(role) => {
                if let Some(r) = c
                    .palette
                    .cycles
                    .iter()
                    .find(|r| r.first <= role.last && r.last >= role.first)
                {
                    p.push(format!(
                        "{name}: role {wanted} must not cycle, but lies in range {}",
                        r.name
                    ));
                }
            }
        }
    }
    let layers: Vec<&str> = theme.layers.iter().map(|l| l.id.as_str()).collect();
    for a in lib.contract.assets.iter().filter(|a| a.kind == Kind::Layer) {
        let supplied = c.sources.iter().any(|s| s.asset.id == a.id);
        match (layers.contains(&a.id.as_str()), supplied) {
            (false, true) => p.push(format!("{name}: theme.toml does not place layer {}", a.id)),
            (true, false) if a.optional => p.push(format!(
                "{name}: theme.toml places layer {}, which has no picture",
                a.id
            )),
            _ => {}
        }
    }
    for l in &theme.layers {
        let known = |a: &&Asset| a.kind == Kind::Layer && a.id == l.id;
        if !lib.contract.assets.iter().any(|a| known(&a)) {
            p.push(format!(
                "{name}: theme.toml places {}, which is not a layer",
                l.id
            ));
        }
    }
    let mut behind = [0.0; 2];
    for l in &theme.layers {
        if (0..2).any(|i| !(behind[i]..=1.0).contains(&l.parallax[i])) {
            p.push(format!(
                "{name}: layer {} must not move slower than the one behind it or faster than the level",
                l.id
            ));
        }
        behind = l.parallax;
    }
    for (level, dressing) in &c.dressings {
        for place in &dressing.places {
            match theme.scenery.iter().find(|a| a.id == place.asset) {
                None => p.push(format!(
                    "{name}: dressing/{level}.toml names {}, which is not scenery of this theme",
                    place.asset
                )),
                Some(a) if place.frame >= a.frames => p.push(format!(
                    "{name}: dressing/{level}.toml uses frame {} of {}, which has {}",
                    place.frame, a.id, a.frames
                )),
                _ => {}
            }
        }
    }
}

pub(crate) fn date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let number = |i: usize, digits: usize| {
        let part = parts.get(i).filter(|q| q.len() == digits)?;
        part.parse::<u32>().ok()
    };
    parts.len() == 3
        && number(0, 4).is_some()
        && number(1, 2).is_some_and(|m| (1..=12).contains(&m))
        && number(2, 2).is_some_and(|d| (1..=31).contains(&d))
}

fn record(lib: &Library, c: &Collection, s: &Source, p: &mut Vec<String>) {
    let (r, id) = (&s.record, format!("{}: {}", c.name, s.asset.id));
    for (field, value) in [
        ("author", &r.author),
        ("method", &r.method),
        ("licence", &r.licence),
        ("originality_reviewed", &r.originality_reviewed),
    ] {
        if value.trim().is_empty() {
            p.push(format!("{id}: the record has no {field}"));
        }
    }
    if !r.originality_reviewed.is_empty() && !date(&r.originality_reviewed) {
        p.push(format!(
            "{id}: originality_reviewed is `{}`, not a date such as 2026-12-22",
            r.originality_reviewed
        ));
    }
    if r.origin == "reused" && r.licence == "project-decision-pending" {
        p.push(format!(
            "{id}: is reused, so its record must state the licence of its source"
        ));
    }
    match r.origin.as_str() {
        "original" => {}
        "reused" => match (&r.source, &r.sha256) {
            (Some(path), Some(hash)) => match fs::read(lib.root.join(path)) {
                Err(e) => p.push(format!("{id}: reused source {path}: {e}")),
                Ok(bytes) => {
                    let found: String = Sha256::digest(&bytes)
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect();
                    if found != *hash {
                        p.push(format!("{id}: reused source {path} has the hash {found}"));
                    }
                }
            },
            _ => p.push(format!("{id}: is reused without its source and sha256")),
        },
        other => p.push(format!("{id}: origin `{other}` is not original or reused")),
    }
    for role in r.roles.iter().filter(|r| c.palette.role(r).is_none()) {
        p.push(format!("{id}: allows the unknown role {role}"));
    }
}

fn frames(c: &Collection, s: &Source, contract: &Contract, p: &mut Vec<String>) {
    let id = format!("{}: {}", c.name, s.asset.id);
    if s.frames.len() != s.asset.frames {
        p.push(format!(
            "{id}: has {} frames, {} are required",
            s.frames.len(),
            s.asset.frames
        ));
    }
    let scale = c.scale_of(&s.asset, contract);
    let reference = &c.colourways[0].1;
    for (i, art) in s.frames.iter().enumerate() {
        let path = s.paths[i].display();
        if let Some([w, h]) = s.asset.size {
            let size = [w, h].map(|v| (v * scale as f32).round() as usize);
            if [art.w, art.h] != size {
                p.push(format!(
                    "{path}: is {} × {} pixels, expected {} × {}",
                    art.w, art.h, size[0], size[1]
                ));
            }
        }
        // Strips and layers have no size of their own: the drawing rules set it.
        let cells = |c: [i32; 2]| (c[0] + c[1]) as usize * scale;
        let wrong = match (s.asset.kind, i % 4) {
            (Kind::Edge, 0) => (art.h != cells(draw::TOP)).then(|| cells(draw::TOP)),
            (Kind::Edge, 1) => (art.h != cells(draw::UNDER)).then(|| cells(draw::UNDER)),
            (Kind::Edge, _) => (art.w != cells(draw::SIDE)).then(|| cells(draw::SIDE)),
            _ => None,
        };
        if let Some(depth) = wrong {
            p.push(format!(
                "{path}: is {} × {} pixels, but this strip must be {depth} pixels deep",
                art.w, art.h
            ));
        }
        let level = contract.level.map(|v| v * scale);
        if s.asset.kind == Kind::Layer && [art.w, art.h] != level {
            p.push(format!(
                "{path}: is {} × {} pixels, but a layer covers the level with {} × {}",
                art.w, art.h, level[0], level[1]
            ));
        }
        if s.asset.kind == Kind::Amount {
            continue;
        }
        if s.asset.kind == Kind::Glyphs {
            let count = s.asset.characters.as_ref().map_or(0, |c| c.chars().count());
            let [w, h] = s.asset.cell.unwrap_or([1, 1]).map(|v| v.max(1));
            if count == 0 || art.w % w != 0 || art.h % h != 0 || art.w / w * (art.h / h) < count {
                p.push(format!(
                    "{path}: {} × {} pixels do not hold {count} equal cells of {w} × {h}",
                    art.w, art.h
                ));
            }
        }
        if art.bounds().is_none() {
            p.push(format!("{path}: is empty"));
        }
        let (colours, alpha) = &s.embedded[i];
        let first = (0..reference.len()).find(|&n| colours.get(n) != Some(&reference[n]));
        if let Some(n) = first {
            p.push(format!(
                "{path}: palette entry {n} differs from the reference colourway {}",
                c.colourways[0].0
            ));
        }
        let see_through = |n: usize| alpha.get(n).is_some_and(|a| *a != 255);
        if alpha.first() != Some(&0) || (1..reference.len()).any(see_through) {
            p.push(format!("{path}: only entry 0 may be transparent"));
        }
        let mut seen = [false; 256];
        for (at, &n) in art.px.iter().enumerate() {
            if n == 0 || std::mem::replace(&mut seen[usize::from(n)], true) {
                continue;
            }
            let (x, y) = (at % art.w, at / art.w);
            let role = c.palette.role_of(n);
            if role.is_none_or(|r| !s.record.roles.contains(&r.name)) {
                p.push(format!(
                    "{path}: pixel {x}, {y} uses entry {n} ({}), which its record does not allow",
                    role.map_or("no role", |r| &r.name)
                ));
            }
            if s.asset.still
                && (c.palette.cycles.iter()).any(|r| (r.first..=r.last).contains(&u16::from(n)))
            {
                p.push(format!(
                    "{path}: uses entry {n}, which cycles, but {} must be still",
                    s.asset.id
                ));
            }
            if role.is_some_and(|r| is_walker_role(&r.name) != (s.asset.set == Set::Walker)) {
                p.push(format!(
                    "{path}: uses entry {n}. Only walker sets use walker entries, and they use no others"
                ));
            }
        }
    }
}

pub fn generated_list(lib: &Library) -> Vec<String> {
    let path = pack::list_path(&lib.root);
    if fs::read_to_string(&path).is_ok_and(|t| t == pack::asset_list(lib)) {
        Vec::new()
    } else {
        vec![format!(
            "{}: differs from the records, run `assets build`",
            path.display()
        )]
    }
}

#[derive(Default)]
pub struct Report {
    pub problems: Vec<String>,
    pub notes: Vec<String>,
}

/// Measures the art. Call it only when `sources` found nothing.
pub fn art(lib: &Library) -> Report {
    let mut r = Report::default();
    for c in lib.collections() {
        for s in &c.sources {
            pivots(c, s, &lib.contract, &mut r);
            if let Some(outline) = s.asset.outline.as_ref().and_then(|o| lib.outlines.get(o)) {
                agreement(c, s, outline, &lib.contract, &mut r);
            }
        }
    }
    icons(&lib.shared, &mut r);
    for set in &lib.walkers {
        rim(set, &lib.contract, &mut r);
        states(set, &lib.contract, &mut r);
        landing(set, &lib.contract, &mut r);
    }
    for c in &lib.themes {
        r.notes.push(format!(
            "{}: {} palette entries used, {} free, {} assets, {} shared",
            c.name,
            c.palette.len(),
            256 - c.palette.len(),
            c.sources.len(),
            lib.shared.sources.len()
        ));
        for set in &lib.walkers {
            walker_contrast(c, set, "walkers", &[OUTLINE, MAIN, LIGHT], &mut r);
        }
        let used = |set: &&Collection| set.walkers.as_ref().is_some_and(|w| w.used_by_game);
        if let Some(set) = lib.walkers.iter().find(used) {
            walker_contrast(c, set, "the back row", &BACK_ROW_PARTS, &mut r);
        }
        interface(c, lib, &mut r);
        catapult(c, &mut r);
        wound(c, &mut r);
        added(c, &mut r);
        flashes(c, &lib.contract, &mut r);
        patterns(c, &lib.contract, &mut r);
        quiet_ground(c, &lib.contract, &mut r);
        match ground_art(c) {
            Ok(ground) => {
                edges(c, &ground, &mut r);
                lightness::order(c, lib, &ground, &mut r);
            }
            Err(e) => r.problems.push(e),
        }
        match liquid_art(c, &lib.shared) {
            Ok(liquid) => liquid_checks(c, &liquid, &mut r),
            Err(e) => r.problems.push(e),
        }
    }
    r
}

fn pivots(c: &Collection, s: &Source, contract: &Contract, r: &mut Report) {
    if !s.asset.stands {
        return;
    }
    let scale = c.scale_of(&s.asset, contract) as f32;
    let floor = (s.asset.pivot.unwrap_or_default()[1] * scale).round() as i32;
    let below = (s.asset.below * scale).round() as i32;
    for (i, art) in s.frames.iter().enumerate() {
        let lowest = art.bounds().map_or(0, |(_, y, _, h)| (y + h) as i32);
        let touches = (0..art.w as i32).any(|x| art.get(x, floor - 1) != 0);
        if !touches || lowest > floor + below {
            r.problems.push(format!(
                "{}: {} frame {i} ends at row {lowest}, but the ground is at row {floor}",
                c.name, s.asset.id
            ));
        }
    }
}

/// Distance from a point to a convex or concave outline, negative inside.
fn distance(points: &[[f32; 2]], x: f32, y: f32) -> f32 {
    let (mut best, mut inside) = (f32::MAX, false);
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        best = best.min((x - a[0] - t * dx).hypot(y - a[1] - t * dy));
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    if inside { -best } else { best }
}

fn agreement(c: &Collection, s: &Source, outline: &Outline, contract: &Contract, r: &mut Report) {
    let scale = c.scale_of(&s.asset, contract) as f32;
    let pivot = s.asset.pivot.unwrap_or_default();
    let id = format!("{}: {}", c.name, s.asset.id);
    let walker = s.asset.id.starts_with("walker.");
    if walker && !["walker.stand", "walker.walk"].contains(&s.asset.id.as_str()) {
        return;
    }
    for (i, art) in s.frames.iter().enumerate() {
        // Driven frames can turn about the pivot.
        let share = i as f32 / (s.asset.frames.max(2) - 1) as f32;
        let (sin, cos) = (s.asset.turn.unwrap_or(0.0) * share).sin_cos();
        let points: Vec<[f32; 2]> = outline
            .points
            .iter()
            .map(|q| {
                let (x, y) = (q[0] * cos - q[1] * sin, q[0] * sin + q[1] * cos);
                [(x + pivot[0]) * scale, (y + pivot[1]) * scale]
            })
            .collect();
        let (mut out, mut gap, mut inside, mut covered) = (0.0f32, 0.0f32, 0, 0);
        for y in 0..art.h {
            for x in 0..art.w {
                let d = distance(&points, x as f32 + 0.5, y as f32 + 0.5);
                let drawn = art.px[y * art.w + x] != 0;
                if d < 0.0 {
                    inside += 1;
                    covered += usize::from(drawn);
                }
                if drawn {
                    out = out.max(d);
                } else {
                    gap = gap.max(-d);
                }
            }
        }
        if walker {
            let top = points.iter().map(|q| q[1]).fold(f32::MAX, f32::min);
            let highest = art.bounds().map_or(0, |b| b.1) as f32;
            if (highest - top).abs() > scale {
                r.problems.push(format!(
                    "{id} frame {i}: the highest pixel is {:.1} cells from the outline's top",
                    (highest - top).abs() / scale
                ));
            }
            if covered * 4 < inside * 3 {
                r.problems.push(format!(
                    "{id} frame {i}: covers {}% of its outline, 75% are required",
                    covered * 100 / inside.max(1)
                ));
            }
        } else if out > 1.0 || gap > 1.0 {
            r.problems.push(format!(
                "{id} frame {i}: the shape is {out:.1} pixels outside and {gap:.1} inside its outline, 1 is allowed"
            ));
        }
    }
}

/// Every colour that an entry can show, over a whole turn of its range.
fn shown(c: &Collection, colours: &[Colour]) -> Vec<BTreeSet<Colour>> {
    let mut out: Vec<BTreeSet<Colour>> = colours.iter().map(|&q| BTreeSet::from([q])).collect();
    for cycle in c.cycles() {
        let mut free = cycle.clone();
        free.clock = Clock::Display;
        let quarter = u64::from(free.step_ms) * 250_000;
        for q in 0..u64::from(free.len()) * 4 {
            let now = evaluate(colours, std::slice::from_ref(&free), q * quarter, |_| 0.0);
            for n in free.first..=free.last {
                out[usize::from(n)].insert(now[usize::from(n)]);
            }
        }
    }
    out
}

/// Outline, main and light. The other parts are too small to count.
pub(crate) const OUTLINE: usize = 1;
pub(crate) const MAIN: usize = 2;
const LIGHT: usize = 4;
/// What a walker of the back row shows of these: outline, main, shade and face shade. See
/// `draw::BACK_ROW`.
const BACK_ROW_PARTS: [usize; 4] = [OUTLINE, MAIN, 3, 6];

/// One of these parts stands out from everything behind a walker: outline, body or rim in the
/// front row.
fn walker_contrast(c: &Collection, set: &Collection, who: &str, parts: &[usize], r: &mut Report) {
    let mut least = (f32::MAX, String::new());
    for (name, colours) in &c.colourways {
        let light = c.theme.as_ref().and_then(|t| t.lights.get(name));
        let Some((_, own)) = set.colourways.iter().find(|(n, _)| Some(n) == light) else {
            continue;
        };
        for (n, all) in shown(c, colours).iter().enumerate().skip(RESERVED) {
            for &behind in all {
                let best = parts
                    .iter()
                    .map(|&q| contrast(own[q], behind))
                    .fold(0.0, f32::max);
                let role = c.palette.role_of(n as u8).map_or("", |q| &q.name);
                if best < least.0 {
                    least = (best, format!("{name}, entry {n} ({role})"));
                }
                if best < 3.0 {
                    r.problems.push(format!(
                        "{}: {who} of {} reach only {best:.1}:1 against entry {n} ({role}) in {name}",
                        c.name, set.name
                    ));
                }
            }
        }
    }
    r.notes.push(format!(
        "{}: {who} of {} have at least {:.1}:1, lowest against {}",
        c.name, set.name, least.0, least.1
    ));
}

/// A dark outline and a light rim far enough apart, in every frame. One of two
/// colours that are 9:1 apart has 3:1 against any third colour.
fn rim(set: &Collection, contract: &Contract, r: &mut Report) {
    for (light, colours) in &set.colourways {
        let ratio = contrast(colours[OUTLINE], colours[LIGHT]);
        if ratio < contract.min_rim_contrast {
            r.problems.push(format!(
                "{}: the rim reaches {ratio:.1}:1 against the outline in {light} light, {}:1 is required",
                set.name, contract.min_rim_contrast
            ));
        }
        r.notes.push(format!(
            "{}: rim against outline {ratio:.1}:1 in {light} light",
            set.name
        ));
    }
    for s in &set.sources {
        for (i, art) in s.frames.iter().enumerate() {
            for (what, n) in [("outline", OUTLINE), ("rim", LIGHT)] {
                if !art.px.iter().any(|p| usize::from(*p) == n) {
                    r.problems.push(format!(
                        "{}: {} frame {i} has no {what}",
                        set.name, s.asset.id
                    ));
                }
            }
        }
    }
}

/// The grounds of controls, with the icons that stand on them, the middle of an icon from the left
/// top corner of the ground, and the ground's height, all in art pixels. The game's `strip.rs`
/// draws them so.
struct Ground {
    id: &'static str,
    icons: &'static [&'static str],
    middle: [i32; 2],
    size: [i32; 2],
}

const GROUNDS: [Ground; 3] = [
    Ground {
        id: "hud.tag",
        icons: &["icon.skill-"],
        middle: [18, 25],
        size: [36, 50],
    },
    Ground {
        id: "hud.block",
        icons: &["icon.tool-"],
        middle: [18, 18],
        size: [36, 42],
    },
    Ground {
        id: "hud.plate",
        icons: &["icon.time-", "icon.game-", "icon.replay-"],
        middle: [14, 14],
        size: [28, 28],
    },
];
/// Rows at the lower end of a tag or a block for its key and its number. The bar of an
/// unavailable control stays above them.
const KEY_ROW: i32 = 11;
/// A selected ground is raised by so many art pixels.
const RAISED: i32 = 6;
/// Share of the area behind an icon that has one colour. The rest is grain.
const QUIET: f32 = 0.75;
/// Two icons differ in at least this share of their combined area.
const ICON_DIFFERENCE: f32 = 0.3;

fn interface(c: &Collection, lib: &Library, r: &mut Report) {
    let contract = &lib.contract;
    let number = |role: &str| contract.reserved.iter().position(|q| q == role);
    let (Some(panel), Some(text), Some(dark), Some(warn)) = (
        number("ui-panel"),
        number("ui-text"),
        number("ui-dark"),
        number("ui-warn"),
    ) else {
        r.problems
            .push("contract.toml: ui-panel, ui-text, ui-dark or ui-warn is not reserved".into());
        return;
    };
    let mut need = |what: &str, front: usize, behind: usize, on: &str, least: f32| {
        for (name, colours) in &c.colourways {
            let ratio = contrast(colours[front], colours[behind]);
            if ratio < least {
                r.problems.push(format!(
                    "{}: {what} reaches {ratio:.1}:1 on {on} in {name}, {least}:1 is required",
                    c.name
                ));
            }
        }
    };
    let roles = |s: &Source| -> Vec<(String, usize)> {
        let roles = s.record.roles.iter();
        roles
            .filter_map(|q| Some((q.clone(), number(q)?)))
            .collect()
    };
    // Pages and the menu have light letters on the panel.
    need("lettering", text, panel, "the panel", 4.5);
    for id in ["hud.refused", "hud.limit"] {
        let Some(s) = lib.shared.source(id) else {
            continue;
        };
        // The signs bring their own dark ground.
        for (role, n) in roles(s).into_iter().filter(|(_, n)| *n != dark) {
            need(&format!("{role} of {id}"), n, dark, "its dark ground", 3.0);
            need(&format!("{role} of {id}"), n, panel, "the panel", 3.0);
        }
    }
    let mut plain = vec![];
    if let Some(art) = c.source("hud.counter").and_then(|s| s.frames.first()) {
        let paper = usize::from(art.get(art.w as i32 / 2, art.h as i32 / 2));
        need("ink", dark, paper, "the card", 4.5);
        for id in ["hud.count-active", "hud.count-rescued", "hud.count-lost"] {
            for (role, n) in lib.shared.source(id).map(roles).unwrap_or_default() {
                need(&format!("{role} of {id}"), n, paper, "the card", 3.0);
            }
        }
        // A short card leaves out rows of the middle, and all text stands on one colour.
        let row = |y: usize| &art.px[y * art.w..(y + 1) * art.w];
        if (art.h / 4..art.h * 3 / 4).any(|y| row(y) != row(art.h / 2)) {
            plain.push("hud.counter frame 0 is not plain in its middle rows".to_owned());
        }
    }
    for ground in &GROUNDS {
        let Some(s) = c.source(ground.id) else {
            continue;
        };
        let icons = lib.shared.sources.iter().filter(|s| {
            let mut starts = ground.icons.iter();
            starts.any(|start| s.asset.id.starts_with(start))
        });
        let icons: Vec<&Source> = icons.collect();
        let pivot = s.asset.pivot.unwrap_or_default();
        let scale = contract.interface_scale as f32;
        let corner = pivot.map(|v| (v * scale).round() as i32);
        for (i, art) in s.frames.iter().enumerate() {
            let state = s.asset.states.as_ref().and_then(|states| states.get(i));
            let state = state.map_or("", |state| state.as_str());
            let raised = if state == "selected" { RAISED } else { 0 };
            let on = format!("{} when {state}", ground.id);
            let [left, top] = [corner[0], corner[1] - raised];
            let pixel = |x: i32, y: i32| usize::from(art.get(left + x, top + y));
            // The ink edges and the light middle of the bar lie over the icon.
            let bar = |n: usize| state == "unavailable" && (n == warn || n == dark);
            let reach = icons.iter().filter_map(|s| s.frames.first());
            let reach = reach.map(|icon| icon.w.max(icon.h) as i32 / 2).max();
            let reach = reach.unwrap_or(0);
            let area = (-reach..reach).flat_map(|y| (-reach..reach).map(move |x| (x, y)));
            let mut seen = [0usize; 256];
            for (x, y) in area {
                let n = pixel(ground.middle[0] + x, ground.middle[1] + y);
                if !bar(n) {
                    seen[n] += 1;
                }
            }
            let (all, most) = (seen.iter().sum::<usize>(), seen.iter().max());
            let share = most.copied().unwrap_or(0) as f32 / all.max(1) as f32;
            if share < QUIET {
                plain.push(format!(
                    "{} frame {i} is not quiet: {:.0}% of the area behind an icon has one colour, {:.0}% are required",
                    ground.id,
                    share * 100.0,
                    QUIET * 100.0
                ));
            }
            for icon in &icons {
                for (role, n) in roles(icon) {
                    for behind in (0..256).filter(|n| seen[*n] > 0) {
                        need(&format!("{role} of {}", icon.asset.id), n, behind, &on, 3.0);
                    }
                }
            }
            let [w, h] = ground.size;
            if ground.id != "hud.plate" {
                let mut row = (h - KEY_ROW..h - 1).flat_map(|y| (1..w - 1).map(move |x| (x, y)));
                if row.any(|(x, y)| pixel(x, y) == warn) {
                    plain.push(format!(
                        "{} frame {i} has its bar in the row of the key and the number",
                        ground.id
                    ));
                }
            }
            if ground.id == "hud.tag" {
                // Key and number stand on the tag itself. Other grounds get a piece of paper.
                let behind = pixel(w / 2, h - KEY_ROW / 2);
                need("ink of the key", dark, behind, &on, 4.5);
            }
        }
    }
    let plain = plain.into_iter().map(|text| format!("{}: {text}", c.name));
    r.problems.extend(plain);
}

/// Two controls can be told apart by the silhouettes of their icons alone.
fn icons(shared: &Collection, r: &mut Report) {
    let icons = shared.sources.iter();
    let icons = icons.filter(|s| s.asset.id.starts_with("icon."));
    let icons: Vec<(&str, &Image)> = icons
        .filter_map(|s| Some((s.asset.id.as_str(), s.frames.first()?)))
        .collect();
    let side = icons.iter().map(|(_, art)| art.w.max(art.h)).max();
    // Icons of different sizes share their middle.
    let centred = |art: &Image| {
        let side = side.unwrap_or(0);
        let mut all = Image::new(side, side);
        let [x, y] = [art.w, art.h].map(|v| (side - v) as i32 / 2);
        all.draw(art, x, y);
        all
    };
    let mut least = (f32::MAX, String::new());
    for (i, (a, first)) in icons.iter().enumerate() {
        for (b, second) in &icons[i + 1..] {
            let apart = difference(&centred(first), &centred(second));
            if apart < ICON_DIFFERENCE {
                r.problems.push(format!(
                    "{a} and {b} differ in {:.0}% of their combined area, {:.0}% are required",
                    apart * 100.0,
                    ICON_DIFFERENCE * 100.0
                ));
            }
            if apart < least.0 {
                least = (apart, format!("{a} and {b}"));
            }
        }
    }
    if icons.len() > 1 {
        r.notes.push(format!(
            "the closest icons are {}, {:.0}% apart",
            least.1,
            least.0 * 100.0
        ));
    }
}

/// The most flashes in any second. A flash is a pair of opposing changes of
/// luminance of at least 0.1 where the darker value is below 0.8.
pub fn flash_rate(levels: &[f32], step_s: f32) -> usize {
    let steps = levels.len() * 2 + (2.0 / step_s) as usize + 2;
    let mut swings: Vec<f32> = Vec::new();
    // The darkest and the brightest value since the last counted swing, and its
    // direction. Before the first one, a swing can go either way.
    let (mut low, mut high, mut rising) = (levels[0], levels[0], None);
    for i in 1..steps {
        let now = levels[i % levels.len()];
        (low, high) = (low.min(now), high.max(now));
        let up = rising != Some(true) && now - low >= 0.1 && low < 0.8;
        let down = rising != Some(false) && high - now >= 0.1 && now < 0.8;
        if up || down {
            swings.push(i as f32 * step_s);
            (low, high, rising) = (now, now, Some(up));
        }
    }
    let within = |from: f32| {
        swings
            .iter()
            .filter(|t| **t >= from && **t < from + 1.0 - 1e-4)
            .count()
    };
    swings
        .iter()
        .map(|t| within(*t).div_ceil(2))
        .max()
        .unwrap_or(0)
}

fn flashes(c: &Collection, contract: &Contract, r: &mut Report) {
    let mut most = (0, String::new());
    for (name, colours) in &c.colourways {
        for (cycle, entry) in c.cycles().iter().zip(&c.palette.cycles) {
            if cycle.clock != Clock::Display || cycle.first >= cycle.last {
                continue;
            }
            let levels: Vec<f32> = (cycle.first..=cycle.last)
                .rev()
                .map(|n| luminance(colours[usize::from(n)]))
                .collect();
            let step = cycle.step_ms as f32 / 1000.0 / contract.max_cycle_speed;
            let rate = flash_rate(&levels, step);
            if rate > most.0 {
                most = (rate, format!("{} in {name}", entry.name));
            }
            if rate > 3 {
                r.problems.push(format!(
                    "{}: range {} flashes {rate} times a second in {name}, 3 are allowed",
                    c.name, entry.name
                ));
            }
        }
    }
    r.notes.push(format!(
        "{}: at most {} flashes in a second at the fastest cycling ({})",
        c.name, most.0, most.1
    ));
}

/// Share of two silhouettes that only one of them covers.
fn difference(a: &Image, b: &Image) -> f32 {
    let (mut either, mut both) = (0usize, 0usize);
    for (p, q) in a.px.iter().zip(&b.px) {
        either += usize::from(*p != 0 || *q != 0);
        both += usize::from(*p != 0 && *q != 0);
    }
    1.0 - both as f32 / either.max(1) as f32
}

fn states(c: &Collection, contract: &Contract, r: &mut Report) {
    let walkers: Vec<&Source> = c
        .sources
        .iter()
        .filter(|s| s.asset.id.starts_with("walker."))
        .collect();
    let mut least = (f32::MAX, String::new());
    for (i, a) in walkers.iter().enumerate() {
        for b in &walkers[i + 1..] {
            let most = a
                .frames
                .iter()
                .flat_map(|x| b.frames.iter().map(move |y| difference(x, y)))
                .fold(0.0, f32::max);
            let names = format!("{} and {}", a.asset.id, b.asset.id);
            if most < contract.min_state_difference {
                r.problems.push(format!(
                    "{}: {names} differ in {:.0}% of their area at most, {:.0}% are required",
                    c.name,
                    most * 100.0,
                    contract.min_state_difference * 100.0
                ));
            }
            if most < least.0 {
                least = (most, names);
            }
        }
    }
    if walkers.len() > 1 {
        r.notes.push(format!(
            "{}: the closest walker states are {}, {:.0}% apart",
            c.name,
            least.1,
            least.0 * 100.0
        ));
    }
}

/// A lost walker goes from upright to lying, slowly enough to be read.
fn landing(c: &Collection, contract: &Contract, r: &mut Report) {
    let Some(s) = c.sources.iter().find(|s| s.asset.id == "walker.impact") else {
        return;
    };
    let ticks = s.frames.len() as u32 * s.asset.ticks.unwrap_or(0);
    if ticks < contract.min_landing_ticks {
        r.problems.push(format!(
            "{}: walker.impact takes {ticks} ticks, at least {} are required",
            c.name, contract.min_landing_ticks
        ));
    }
    // The outline draws no dust, so its highest pixel is the walker's.
    let height = |art: &Image| {
        let top = art.px.iter().position(|n| usize::from(*n) == OUTLINE);
        art.h - top.map_or(art.h, |i| i / art.w)
    };
    let (first, last) = (s.frames.first().map(height), s.frames.last().map(height));
    if last >= first {
        r.problems.push(format!(
            "{}: walker.impact must end lower than it starts",
            c.name
        ));
    }
}

/// What a story prop adds to a piece keeps its colour, and the rest stays the
/// same as the piece without it.
fn added(c: &Collection, r: &mut Report) {
    for Added { id, of, part, area } in ADDED {
        let Some(s) = c.source(id) else { continue };
        let inside = |i: usize, w: usize| area.holds(i % w, i / w, c.scale as f32);
        for art in &s.frames {
            for range in &c.palette.cycles {
                let own = range.first..=range.last;
                let mut pixels = art.px.iter().enumerate();
                if pixels.any(|(i, n)| own.contains(&u16::from(*n)) && inside(i, art.w)) {
                    r.problems.push(format!(
                        "{}: the {part} of {id} uses the range {}, but it must not cycle",
                        c.name, range.name
                    ));
                }
            }
        }
        let Some(of) = of else { continue };
        let Some(plain) = c.source(of) else {
            r.problems
                .push(format!("{}: {id} repeats {of}, which is missing", c.name));
            continue;
        };
        let same_size = |(a, b): (&Image, &Image)| (a.w, a.h) == (b.w, b.h);
        if s.frames.len() != plain.frames.len()
            || !s.frames.iter().zip(&plain.frames).all(same_size)
        {
            r.problems.push(format!(
                "{}: {id} and {of} differ in size or number of frames",
                c.name
            ));
            continue;
        }
        for (a, b) in s.frames.iter().zip(&plain.frames) {
            let differs = (0..a.px.len())
                .filter(|&i| a.px[i] != b.px[i] && !inside(i, a.w))
                .count();
            if differs > 0 {
                r.problems.push(format!(
                    "{}: {id} differs from {of} in {differs} pixels outside the {part}. Repaint both",
                    c.name
                ));
            }
        }
    }
}

/// Lowest contrast between a lit and an unlit lamp of the catapult.
const LAMP_CONTRAST: f32 = 3.0;
/// Where the latch of `catapult.winding` stands while it is open. Neither the gear nor the key
/// reaches it.
const LATCH: Area = Area::Box([13.5, 13.5, 18.0, 19.0]);

/// The catapult shows without colour that it is wound: by the light of its lamps, and by the
/// outline of its latch.
fn wound(c: &Collection, r: &mut Report) {
    let cycles = c.cycles();
    let driven = |cycle: &&Cycle| matches!(cycle.clock, Clock::Value { .. });
    let lamps: BTreeSet<u8> = (c.sources.iter())
        .filter(|s| s.asset.id.starts_with("catapult."))
        .flat_map(|s| s.frames.iter().flat_map(|art| art.px.iter().copied()))
        .filter(|n| {
            let mut ranges = cycles.iter().filter(driven);
            ranges.any(|q| (q.first..=q.last).contains(n))
        })
        .collect();
    if lamps.is_empty() && c.source("catapult.base").is_some() {
        r.problems
            .push(format!("{}: the catapult has no lamps", c.name));
    }
    for (name, colours) in &c.colourways {
        let [unlit, lit] = [0.0, 1.0].map(|tension| evaluate(colours, &cycles, 0, |_| tension));
        let least = (lamps.iter().map(|n| usize::from(*n)))
            .map(|n| contrast(lit[n], unlit[n]))
            .fold(f32::MAX, f32::min);
        if least < LAMP_CONTRAST {
            r.problems.push(format!(
                "{}: a lit lamp of the catapult has {least:.1}:1 against an unlit one in {name}, {LAMP_CONTRAST}:1 is required",
                c.name
            ));
        } else if !lamps.is_empty() {
            r.notes.push(format!(
                "{}: a lit lamp of the catapult has {least:.1}:1 against an unlit one in {name}",
                c.name
            ));
        }
    }
    let Some(winding) = c.source("catapult.winding") else {
        return;
    };
    let latch = |art: &Image| -> Vec<bool> {
        (0..art.px.len())
            .filter(|i| LATCH.holds(i % art.w, i / art.w, c.scale as f32))
            .map(|i| art.px[i] != 0)
            .collect()
    };
    if let [.., before, last] = winding.frames.as_slice()
        && latch(before) == latch(last)
    {
        let n = winding.frames.len() - 1;
        r.problems.push(format!(
            "{}: the latch of catapult.winding has the same shape in frames {} and {n}",
            c.name,
            n - 1
        ));
    }
}

/// Driven frames move, and the bucket leaves the arm's surface free.
fn catapult(c: &Collection, r: &mut Report) {
    for s in &c.sources {
        if s.asset.play != Some(Play::Driven) {
            continue;
        }
        for (i, pair) in s.frames.windows(2).enumerate() {
            if pair[0] == pair[1] {
                r.problems.push(format!(
                    "{}: {} shows the same picture in frames {i} and {}",
                    c.name,
                    s.asset.id,
                    i + 1
                ));
            }
        }
    }
    let find = |id: &str| c.sources.iter().find(|s| s.asset.id == id);
    let (Some(arm), Some(sling)) = (find("catapult.arm"), find("catapult.sling")) else {
        return;
    };
    let pivot = |s: &Source| {
        s.asset
            .pivot
            .unwrap_or_default()
            .map(|v| v * c.scale as f32)
    };
    let (a, b) = (pivot(arm), pivot(sling));
    let move_by = [0, 1].map(|i| (b[i] - a[i]).round() as i32);
    for (i, (arm, sling)) in arm.frames.iter().zip(&sling.frames).enumerate() {
        let hidden = (0..arm.h as i32)
            .flat_map(|y| (0..arm.w as i32).map(move |x| (x, y)))
            .filter(|&(x, y)| arm.get(x, y) != 0 && sling.get(x + move_by[0], y + move_by[1]) != 0)
            .count();
        if hidden > 0 {
            r.problems.push(format!(
                "{}: catapult.sling frame {i} hides {hidden} pixels of the arm",
                c.name
            ));
        }
    }
}

fn luminances(colours: &[Colour], art: &Image) -> Vec<f32> {
    let table: Vec<f32> = colours.iter().map(|q| luminance(*q)).collect();
    art.px
        .iter()
        .map(|n| table.get(usize::from(*n)).copied().unwrap_or(0.0))
        .collect()
}

/// Mean difference between neighbouring columns: the largest inside, and across
/// the joint of two copies.
fn joint(l: &[f32], w: usize, h: usize, columns: bool) -> (f32, f32) {
    let (n, m) = if columns { (w, h) } else { (h, w) };
    let at = |i: usize, j: usize| if columns { l[j * w + i] } else { l[i * w + j] };
    let mean =
        |a: usize, b: usize| (0..m).map(|j| (at(a, j) - at(b, j)).abs()).sum::<f32>() / m as f32;
    let inside = (1..n).map(|i| mean(i - 1, i)).fold(0.0, f32::max);
    (inside, mean(n - 1, 0))
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// How alike a pattern is to itself a few pixels further on, in several
/// directions. Moving the pattern does not change it, and neither does its
/// brightness or contrast.
fn texture(colours: &[Colour], art: &Image) -> Vec<f32> {
    let l = luminances(colours, art);
    let mean = l.iter().sum::<f32>() / l.len() as f32;
    let spread = l.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / l.len() as f32;
    let mut out = Vec::new();
    for far in 1..=12 {
        for (dx, dy) in [(far, 0), (0, far), (far, far), (far, art.h - far)] {
            let mut sum = 0.0;
            for y in 0..art.h {
                let other = (y + dy) % art.h * art.w;
                for x in 0..art.w {
                    sum += (l[y * art.w + x] - mean) * (l[other + (x + dx) % art.w] - mean);
                }
            }
            out.push(sum / l.len() as f32 / spread.max(1e-6));
        }
    }
    out
}

fn patterns(c: &Collection, contract: &Contract, r: &mut Report) {
    // Nothing may show through ground or through the layer at the very back.
    let back = c.theme.as_ref().and_then(|t| t.layers.first());
    let full = ["terrain.diggable", "terrain.solid", "terrain.bridge"]
        .into_iter()
        .chain(back.map(|l| l.id.as_str()));
    for id in full {
        for art in c.source(id).iter().flat_map(|s| &s.frames) {
            if let Some(at) = art.px.iter().position(|n| *n == 0) {
                r.problems.push(format!(
                    "{}: {id} has a hole at {}, {}",
                    c.name,
                    at % art.w,
                    at / art.w
                ));
            }
        }
    }
    for s in &c.sources {
        let id = format!("{}: {}", c.name, s.asset.id);
        for (i, art) in s.frames.iter().enumerate() {
            // Strips repeat along one side only.
            let ways: &[bool] = match (s.asset.kind, i) {
                (Kind::Pattern, _) => &[true, false],
                (Kind::Edge, 0 | 1 | 4 | 5) => &[true],
                (Kind::Edge, _) => &[false],
                _ => continue,
            };
            for (name, colours) in &c.colourways {
                let l = luminances(colours, art);
                for &columns in ways {
                    let (inside, across) = joint(&l, art.w, art.h, columns);
                    if across > inside {
                        r.problems.push(format!(
                            "{id} frame {i}: a seam shows in {name}, {across:.3} across the joint and {inside:.3} inside"
                        ));
                    }
                }
            }
        }
    }
    let one = |id: &str| c.source(id).and_then(|s| s.frames.first());
    if let (Some(a), Some(b)) = (one("terrain.diggable"), one("terrain.detail")) {
        let far = |a: usize, b: usize| a / gcd(a, b) * b / c.scale;
        let (w, h) = (far(a.w, b.w), far(a.h, b.h));
        if w <= contract.level[0] && h <= contract.level[1] {
            r.problems.push(format!(
                "{}: the ground repeats after {w} × {h} cells, inside a level",
                c.name
            ));
        }
        r.notes.push(format!(
            "{}: the ground repeats after {w} × {h} cells",
            c.name
        ));
    }
    if let (Some(a), Some(b)) = (one("terrain.diggable"), one("terrain.solid")) {
        let reference = &c.colourways[0].1;
        let (ta, tb) = (texture(reference, a), texture(reference, b));
        let apart = ta.iter().zip(&tb).map(|(p, q)| (p - q).abs()).sum::<f32>() / ta.len() as f32;
        // A moved copy gives 0.
        if apart < 0.05 {
            r.problems.push(format!(
                "{}: both kinds of ground have the same pattern in greyscale ({apart:.2})",
                c.name
            ));
        }
    }
}

/// Width and height of the areas in which ground must be calm, in art pixels.
const CALM: [usize; 2] = [420, 140];
/// The largest standard deviation of brightness in them, where 1 is white.
const LOUDEST: f64 = 0.075;

/// Ground that can be removed is calmer than what stands on it, everywhere in a level.
fn quiet_ground(c: &Collection, contract: &Contract, r: &mut Report) {
    let one = |id: &str| c.source(id).and_then(|s| s.frames.first());
    let (Some(ground), Some(detail)) = (one("terrain.diggable"), one("terrain.detail")) else {
        return;
    };
    let [w, h] = contract.level.map(|v| v * c.scale);
    let mut px = vec![0; w * h];
    for (i, n) in px.iter_mut().enumerate() {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        *n = match detail.tile(x, y) {
            0 => ground.tile(x, y),
            n => n,
        };
    }
    let whole = Image { w, h, px };
    for (name, colours) in &c.colourways {
        let grey: Vec<f64> = luminances(colours, &whole)
            .into_iter()
            .map(|l| f64::from(l).powf(1.0 / 2.2))
            .collect();
        let (loud, [x, y]) = loudest(&grey, w, CALM);
        if loud > LOUDEST {
            r.problems.push(format!(
                "{}: the ground is too loud in {name}, {loud:.3} at {x}, {y}, at most {LOUDEST} is allowed",
                c.name
            ));
        }
        r.notes.push(format!(
            "{}: the ground's brightness spreads by at most {loud:.3} in {name}",
            c.name
        ));
    }
}

/// The largest standard deviation in any area of this size, and the area's left top corner.
fn loudest(values: &[f64], w: usize, area: [usize; 2]) -> (f64, [usize; 2]) {
    let count = (area[0] * area[1]) as f64;
    // Sums of the values and of their squares, for each column of the rows that the area covers.
    let mut columns = vec![[0.0; 2]; w];
    let mut most = (0.0, [0, 0]);
    let add = |row: &[f64], sign: f64, columns: &mut [[f64; 2]]| {
        for (sums, v) in columns.iter_mut().zip(row) {
            sums[0] += sign * v;
            sums[1] += sign * v * v;
        }
    };
    let rows: Vec<&[f64]> = values.chunks(w).collect();
    for (y, row) in rows.iter().enumerate() {
        add(row, 1.0, &mut columns);
        if y >= area[1] {
            add(rows[y - area[1]], -1.0, &mut columns);
        }
        if y + 1 < area[1] {
            continue;
        }
        let mut sums = [0.0; 2];
        for x in 0..w {
            for i in 0..2 {
                sums[i] += columns[x][i];
                if x >= area[0] {
                    sums[i] -= columns[x - area[0]][i];
                }
            }
            if x + 1 >= area[0] {
                let spread = (sums[1] / count - (sums[0] / count).powi(2))
                    .max(0.0)
                    .sqrt();
                if spread > most.0 {
                    most = (spread, [x + 1 - area[0], y + 1 - area[1]]);
                }
            }
        }
    }
    most
}

fn frame(c: &Collection, id: &str, i: usize) -> Result<Image, String> {
    c.source(id)
        .and_then(|s| s.frames.get(i))
        .cloned()
        .ok_or_else(|| format!("{}: {id} has no frame {i}", c.name))
}

fn strips(c: &Collection, id: &str, first: usize) -> Result<draw::Strips, String> {
    Ok([
        frame(c, id, first)?,
        frame(c, id, first + 1)?,
        frame(c, id, first + 2)?,
        frame(c, id, first + 3)?,
    ])
}

/// The ramp of the mist in a deadly hole. The mist is still, because only what flows
/// or leads somewhere moves.
fn mist(c: &Collection, name: &str) -> Result<draw::Span, String> {
    let role = c.palette.role(name);
    let role = role.ok_or_else(|| format!("{}: the mist's role {name} is missing", c.name))?;
    if role.last < role.first + u16::from(draw::MIST_STEPS) {
        return Err(format!("{}: the mist's role {name} is too short", c.name));
    }
    let cycles = c.cycles();
    if cycles
        .iter()
        .any(|r| u16::from(r.first) <= role.last && u16::from(r.last) >= role.first)
    {
        return Err(format!("{}: the mist's role {name} must not cycle", c.name));
    }
    Ok((role.first as u8, (role.last - role.first + 1) as u8))
}

fn ground_art(c: &Collection) -> Result<GroundArt, String> {
    let ground = &c.theme.as_ref().ok_or("not a theme")?.ground;
    Ok(GroundArt {
        scale: c.scale as i32,
        diggable: frame(c, "terrain.diggable", 0)?,
        detail: frame(c, "terrain.detail", 0)?,
        solid: frame(c, "terrain.solid", 0)?,
        bridge: frame(c, "terrain.bridge", 0)?,
        grown: strips(c, "terrain.edge-grown", 0)?,
        cut: strips(c, "terrain.edge-cut", 0)?,
        hard: strips(c, "terrain.edge-solid", 0)?,
        bare: strips(c, "terrain.edge-solid", 4)?,
        shade: pack::shade_table(c),
        mist: mist(c, &ground.mist_role)?,
        look: ground.look(),
    })
}

/// A block with air on every combination of its sides shows an edge on each.
fn edges(c: &Collection, art: &GroundArt, r: &mut Report) {
    const SIDES: [(Side, i32, i32); 4] = [
        (Side::Top, 0, -1),
        (Side::Under, 0, 1),
        (Side::Left, -1, 0),
        (Side::Right, 1, 0),
    ];
    let (n, block) = (24, 8);
    for material in [draw::DIGGABLE, draw::SOLID] {
        for dug in [false, true] {
            for open in 0..16 {
                let mut g = Grid::new(n * 3, n * 3);
                for y in 0..g.h {
                    for x in 0..g.w {
                        let (bx, by) = (
                            (x - n).div_euclid(block).signum()
                                * i32::from(!(n..n + block).contains(&x)),
                            (y - n).div_euclid(block).signum()
                                * i32::from(!(n..n + block).contains(&y)),
                        );
                        let air = SIDES
                            .iter()
                            .enumerate()
                            .any(|(i, (_, dx, dy))| open >> i & 1 == 1 && (bx, by) == (*dx, *dy));
                        let i = (y * g.w + x) as usize;
                        g.now[i] = if air { draw::AIR } else { material };
                        // Play removes only diggable ground, also from masonry.
                        g.start[i] = if dug && air { draw::DIGGABLE } else { g.now[i] };
                    }
                }
                let k = art.scale;
                let mut seen = Vec::new();
                for y in n * k..(n + block) * k {
                    for x in n * k..(n + block) * k {
                        if let (_, Some(side)) = art.pixel(&g, x, y)
                            && !seen.contains(&side)
                        {
                            seen.push(side);
                        }
                    }
                }
                for (i, (side, ..)) in SIDES.iter().enumerate() {
                    if (open >> i & 1 == 1) != seen.contains(side) {
                        r.problems.push(format!(
                            "{}: ground {material} with open sides {open:04b} shows a wrong {side:?} edge",
                            c.name
                        ));
                    }
                }
            }
        }
    }
}

fn liquid_art(c: &Collection, shared: &Collection) -> Result<LiquidArt, String> {
    let span = |name: &str| {
        c.palette
            .role(name)
            .map(|r| (r.first as u8, (r.last - r.first + 1) as u8))
            .ok_or_else(|| format!("{}: the role {name} is missing", c.name))
    };
    Ok(LiquidArt {
        scale: c.scale as i32,
        kernel: frame(shared, "liquid.kernel", 0)?,
        kernel_scale: shared.scale as f32,
        phase: frame(c, "liquid.phase", 0)?,
        bodies: [
            span("liquid-shallow")?,
            span("liquid-middle")?,
            span("liquid-deep")?,
        ],
        foam: span("liquid-foam")?,
        surface: span("liquid-surface")?,
        look: c.theme.as_ref().ok_or("not a theme")?.liquid.look(),
    })
}

fn liquid_checks(c: &Collection, art: &LiquidArt, r: &mut Report) {
    // Particles of radius 1 at rest, 2 cells apart in both directions.
    let drops: Vec<Particle> = (0..400)
        .map(|i| Particle {
            x: 4.0 + (i % 20) as f32 * 2.0,
            y: 4.0 + (i / 20) as f32 * 2.0,
            speed: 0.0,
        })
        .collect();
    let k = art.scale;
    let size = 46 * k as usize;
    let sum = art.density(&drops, size, size);
    let inside = (4 * k as usize)..(42 * k as usize);
    let hole = inside.clone().any(|y| {
        inside
            .clone()
            .any(|x| sum[y * size + x] < art.look.threshold)
    });
    if hole {
        r.problems.push(format!(
            "{}: resting particles leave holes in the liquid",
            c.name
        ));
    }
    for (name, colours) in &c.colourways {
        let mean = {
            let (first, n) = art.bodies[1];
            let l: Vec<f32> = (first..first + n)
                .map(|q| luminance(colours[usize::from(q)]))
                .collect();
            l.iter().sum::<f32>() / l.len() as f32
        };
        let line = luminance(colours[usize::from(art.surface.0)]);
        let ratio = (line.max(mean) + 0.05) / (line.min(mean) + 0.05);
        if ratio < 3.0 {
            r.problems.push(format!(
                "{}: the surface line reaches {ratio:.1}:1 against the liquid in {name}, 3:1 is required",
                c.name
            ));
        }
    }
}
