//! Each test copies the real library, breaks one thing and looks at the message.

use assets::{
    check,
    draw::{self, Canvas, Grid, Particle, Side},
    image::{self, Image},
    model::{self, Kind, Library, Play},
    pack, preview, sound,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU32, Ordering},
};

const THEME: &str = "themes/lantern-falls";
/// The walker set that the game uses.
const SET: &str = "walkers/shiba";

/// A copy of the library that disappears with the test.
struct Copy {
    dir: PathBuf,
}

impl Drop for Copy {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if ["build", "preview"].contains(&name) || name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            copy(&path, &to.join(name));
        } else {
            fs::copy(&path, to.join(name)).unwrap();
        }
    }
}

impl Copy {
    fn new() -> Copy {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("assets-test-{}-{n}", std::process::id()));
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        copy(&real.join("assets"), &dir.join("assets"));
        fs::create_dir_all(dir.join("docs")).unwrap();
        let inventory = "docs/asset-inventory.md";
        fs::copy(real.join(inventory), dir.join(inventory)).unwrap();
        Copy { dir }
    }

    fn root(&self) -> PathBuf {
        self.dir.join("assets")
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root().join(name)
    }

    fn theme(&self, name: &str) -> PathBuf {
        self.path(THEME).join(name)
    }

    fn set(&self, name: &str) -> PathBuf {
        self.path(SET).join(name)
    }

    fn load(&self) -> Result<Library, Vec<String>> {
        let mut problems = Vec::new();
        let lib = model::load(&self.root(), &mut problems).map_err(|e| vec![e])?;
        problems.extend(check::sources(&lib));
        if problems.is_empty() {
            Ok(lib)
        } else {
            Err(problems)
        }
    }

    fn good(&self) -> Library {
        self.load().unwrap_or_else(|p| panic!("{}", p.join("\n")))
    }

    fn run(&self, command: &str) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_assets"))
            .args([command, self.root().to_str().unwrap()])
            .output()
            .unwrap()
    }
}

/// Replaces text that must be there.
fn edit(path: PathBuf, from: &str, to: &str) {
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{}: no `{from}`", path.display());
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
}

fn repaint(path: PathBuf, change: impl Fn(&mut Image)) {
    let mut file = image::read_indexed(&path).unwrap();
    change(&mut file.image);
    image::write(&path, &file.image, Some(&file.palette)).unwrap();
}

/// The one message must hold every part.
fn says(problems: &[String], parts: &[&str]) {
    assert!(
        problems.iter().any(|p| parts.iter().all(|q| p.contains(q))),
        "no message with {parts:?} in:\n{}",
        problems.join("\n")
    );
}

fn broken(change: impl Fn(&Copy), parts: &[&str]) {
    let c = Copy::new();
    change(&c);
    match c.load() {
        Ok(_) => panic!("nothing was reported, expected {parts:?}"),
        Err(p) => says(&p, parts),
    }
}

fn ugly(change: impl Fn(&mut Library), parts: &[&str]) {
    let c = Copy::new();
    let mut lib = c.good();
    change(&mut lib);
    says(&check::art(&lib).problems, parts);
}

fn source<'a>(lib: &'a mut Library, id: &str) -> &'a mut model::Source {
    let sets = lib.walkers.iter_mut().filter(|c| SET.ends_with(&c.name));
    lib.themes
        .iter_mut()
        .chain(sets)
        .flat_map(|c| &mut c.sources)
        .find(|s| s.asset.id == id)
        .unwrap()
}

/// The colours of the used walker set in warm light.
fn warm(lib: &mut Library) -> &mut Vec<palette::Colour> {
    let set = lib.walkers.iter_mut().find(|c| SET.ends_with(&c.name));
    &mut set.unwrap().colourways[0].1
}

#[test]
fn the_library_passes_every_check() {
    let c = Copy::new();
    let lib = c.good();
    let report = check::art(&lib);
    assert!(report.problems.is_empty(), "{}", report.problems.join("\n"));
    assert!(report.notes.iter().any(|n| n.contains("entries used")));
    let report = sound::check(&lib);
    assert!(report.problems.is_empty(), "{}", report.problems.join("\n"));
}

// ── Sources ─────────────────────────────────────────────────────────────

#[test]
fn identity_and_inventory() {
    let icon = "shared/icon/skill-dig";
    broken(
        |c| {
            copy(&c.path(icon), &c.path("shared/icon/skill-fly"));
            fs::copy(
                c.path(&format!("{icon}.toml")),
                c.path("shared/icon/skill-fly.toml"),
            )
            .unwrap();
        },
        &["icon.skill-fly", "not listed"],
    );
    broken(
        |c| {
            edit(
                c.root().join("../docs/asset-inventory.md"),
                "`icon.skill-dig`, ",
                "",
            )
        },
        &["does not list icon.skill-dig"],
    );
    broken(
        |c| {
            edit(
                c.root().join("../docs/asset-inventory.md"),
                "`icon.skill-dig`",
                "`icon.skill-dig`, `icon.skill-fly`",
            )
        },
        &["lists icon.skill-fly"],
    );
    broken(
        |c| edit(c.path("contract.toml"), "icon.skill-dig", "icon.Skill_dig"),
        &["icon.Skill_dig", "group.name"],
    );
}

#[test]
fn indexed_sources() {
    let stand = "sources/walker/stand/00.png";
    broken(
        |c| {
            // Full colour: 8 bits for each of three channels.
            let file = fs::File::create(c.set(stand)).unwrap();
            let mut e = png::Encoder::new(file, 48, 48);
            e.set_color(png::ColorType::Rgb);
            e.write_header()
                .unwrap()
                .write_image_data(&[9; 48 * 48 * 3])
                .unwrap();
        },
        &["stand", "stores colours, not palette numbers"],
    );
    broken(
        |c| {
            let f = image::read_indexed(&c.set(stand)).unwrap();
            image::write(&c.set(stand), &f.image.enlarged(2), Some(&f.palette)).unwrap();
        },
        &["96 × 96", "48 × 48"],
    );
    broken(
        |c| {
            let mut f = image::read_indexed(&c.set(stand)).unwrap();
            f.palette.swap(3, 4);
            image::write(&c.set(stand), &f.image, Some(&f.palette)).unwrap();
        },
        &["stand", "palette entry 3 differs"],
    );
    let light = "sources/body/crate-light/00.png";
    broken(
        |c| repaint(c.theme(light), |i| i.set(4, 5, 100)),
        &["crate-light", "pixel 4, 5", "entry 100"],
    );
    broken(
        |c| repaint(c.theme(light), |i| i.set(4, 5, 250)),
        &["crate-light", "pixel 4, 5", "entry 250", "no role"],
    );
    broken(
        // A moving range. Walker sets have no such entries.
        |c| repaint(c.set(stand), |i| i.set(4, 5, 190)),
        &["stand", "pixel 4, 5", "entry 190", "no role"],
    );
    broken(
        |c| {
            let path = c.theme("sources/terrain/edge-grown/00.png");
            let f = image::read_indexed(&path).unwrap();
            let short = f.image.crop(0, 0, f.image.w, 20);
            image::write(&path, &short, Some(&f.palette)).unwrap();
        },
        &["edge-grown", "24 pixels deep"],
    );
    broken(
        |c| {
            let path = c.theme("sources/background/backdrop/00.png");
            let f = image::read_indexed(&path).unwrap();
            let small = f.image.crop(0, 0, 600, 300);
            image::write(&path, &small, Some(&f.palette)).unwrap();
        },
        &["backdrop", "600 × 300", "2048 × 1024"],
    );
    broken(
        |c| {
            let path = c.theme("sources/liquid/phase/00.png");
            let art = image::read_amounts(&path).unwrap();
            let mut info = png::Info::with_size(art.w as u32, art.h as u32);
            info.color_type = png::ColorType::Grayscale;
            info.bit_depth = png::BitDepth::Eight;
            info.icc_profile = Some(vec![1, 2, 3].into());
            let file = fs::File::create(&path).unwrap();
            png::Encoder::with_info(file, info)
                .unwrap()
                .write_header()
                .unwrap()
                .write_image_data(&art.px)
                .unwrap();
        },
        &["liquid/phase", "colour profile"],
    );
    broken(
        |c| edit(c.path("contract.toml"), "play = \"loop\"\n", ""),
        &["walker.walk", "8 frames"],
    );
    broken(
        |c| edit(c.path("contract.toml"), "\"idle\", ", ""),
        &["hud.tag", "one state for each"],
    );
    broken(
        |c| edit(c.path("contract.toml"), "cell = [6, 10]", "cell = [7, 10]"),
        &["typeface", "equal cells"],
    );
}

#[test]
fn a_repainted_source_is_used_and_kept() {
    let c = Copy::new();
    let path = c.set("sources/walker/stand/00.png");
    repaint(path.clone(), |i| i.set(20, 20, 7));
    let before = fs::read(&path).unwrap();
    let build = pack::build(&c.good()).unwrap();
    assert_eq!(before, fs::read(&path).unwrap());
    let packed = preview::Packed::open(&build.join(SET)).unwrap();
    let (art, pivot) = packed.frame("walker.stand", 0).unwrap();
    assert_eq!(art.get(20 - 24 + pivot[0], 20 - 40 + pivot[1]), 7);
}

#[test]
fn palette_ranges_and_colourways() {
    let palette = "palette.toml";
    broken(
        |c| {
            edit(
                c.theme(palette),
                "first = 201\nlast = 208",
                "first = 201\nlast = 256",
            )
        },
        &["needs 257 entries"],
    );
    broken(
        |c| {
            edit(
                c.theme(palette),
                "purpose = \"Deep water\"",
                "purpose = \"\"",
            )
        },
        &["liquid-deep", "purpose"],
    );
    let range = "[[cycle]]\nname = \"liquid-middle\"\nfirst = 131\nlast = 138";
    broken(
        |c| {
            edit(
                c.theme(palette),
                range,
                "[[cycle]]\nname = \"liquid-middle\"\nfirst = 131\nlast = 139",
            )
        },
        &["liquid-middle", "liquid-deep", "share entry 139"],
    );
    broken(
        |c| {
            edit(
                c.theme(palette),
                range,
                "[[cycle]]\nname = \"liquid-middle\"\nfirst = 131\nlast = 230",
            )
        },
        &["range liquid-middle", "outside the palette"],
    );
    broken(
        |c| {
            edit(
                c.theme(palette),
                range,
                "[[cycle]]\nname = \"liquid-middle\"\nfirst = 138\nlast = 131",
            )
        },
        &["range liquid-middle", "138 to 131"],
    );
    broken(
        |c| edit(c.theme(palette), "step_ms = 95", "step_ms = 15"),
        &["range fall", "15 ms"],
    );
    broken(
        |c| {
            edit(
                c.theme("colourways/moonlight.toml"),
                "iron = [\"#0a1030\", ",
                "iron = [",
            )
        },
        &["moonlight", "entry 118", "iron"],
    );
}

#[test]
fn records_and_outlines() {
    let record = "sources/walker/stand.toml";
    broken(
        |c| fs::remove_file(c.set(record)).unwrap(),
        &["walker.stand", "no record"],
    );
    for field in ["author", "method", "licence", "originality_reviewed"] {
        broken(
            |c| {
                let text = fs::read_to_string(c.set(record)).unwrap();
                let kept: Vec<&str> = text.lines().filter(|l| !l.starts_with(field)).collect();
                fs::write(c.set(record), kept.join("\n")).unwrap();
            },
            &["walker.stand", field],
        );
    }
    broken(
        |c| {
            edit(
                c.set(record),
                "origin = \"original\"",
                "origin = \"reused\"",
            )
        },
        &["walker.stand", "without its source and sha256"],
    );
    broken(
        |c| {
            edit(
                c.set(record),
                "origin = \"original\"",
                "source = \"contract.toml\"\nsha256 = \"00\"\norigin = \"reused\"",
            )
        },
        &["walker.stand", "has the hash"],
    );
    broken(
        |c| {
            edit(
                c.set(record),
                "origin = \"original\"",
                "origin = \"reused\"",
            );
            edit(
                c.set(record),
                "licence = \"MIT\"",
                "licence = \"project-decision-pending\"",
            )
        },
        &["walker.stand", "must state the licence"],
    );
    broken(
        |c| edit(c.set(record), "\"2026-12-30\"", "\"not yet\""),
        &["walker.stand", "not yet", "not a date"],
    );
    broken(
        |c| fs::remove_file(c.path("collision/crate.toml")).unwrap(),
        &["body.crate-light", "crate", "does not exist"],
    );
    broken(
        |c| edit(c.path("contract.toml"), "outline = \"catapult-arm\"\n", ""),
        &["catapult.arm", "names no collision outline"],
    );
}

#[test]
fn the_list_of_assets_follows_the_records() {
    let c = Copy::new();
    pack::build(&c.good()).unwrap();
    assert!(check::generated_list(&c.good()).is_empty());
    edit(
        c.set("sources/walker/stand.toml"),
        "Tumblekin project",
        "Another author",
    );
    says(
        &check::generated_list(&c.good()),
        &["differs from the records"],
    );
}

// ── Themes ──────────────────────────────────────────────────────────────

#[test]
fn theme_contract() {
    broken(
        |c| {
            fs::remove_file(c.theme("sources/portal/exit.toml")).unwrap();
            fs::remove_dir_all(c.theme("sources/portal/exit")).unwrap();
        },
        &["lantern-falls", "portal.exit", "missing"],
    );
    broken(
        |c| {
            fs::remove_file(c.theme("sources/catapult/winding/08.png")).unwrap();
            fs::remove_file(c.theme("sources/catapult/winding/07.png")).unwrap();
        },
        &[
            "lantern-falls",
            "catapult.winding",
            "7 frames, 9 are required",
        ],
    );
    broken(
        |c| {
            edit(
                c.theme("palette.toml"),
                "name = \"ui-panel\"",
                "name = \"rust\"",
            )
        },
        &["number 14", "ui-panel", "rust"],
    );
    broken(
        |c| {
            edit(
                c.path("contract.toml"),
                "min_free_entries = 40",
                "min_free_entries = 48",
            )
        },
        &["40 palette entries are free and 48 are required"],
    );
    broken(
        |c| {
            edit(
                c.theme("palette.toml"),
                "[[cycle]]\nname = \"exit\"",
                "[[cycle]]\nname = \"way-out\"",
            )
        },
        &["lantern-falls", "range exit is missing"],
    );
    broken(
        |c| edit(c.theme("palette.toml"), "value:catapult-tension", "display"),
        &["tension", "wrong clock"],
    );
    broken(
        |c| {
            edit(
                c.theme("palette.toml"),
                "value:catapult-tension",
                "value:wind",
            )
        },
        &["tension", "wrong clock `value:wind`"],
    );
    broken(
        |c| {
            edit(
                c.theme("theme.toml"),
                "[[layer]]",
                "[[layer]]\nid = \"background.moon\"\nparallax = [0.0, 0.0]\n\n[[layer]]",
            )
        },
        &["background.moon", "not a layer"],
    );
    broken(
        |c| fs::rename(c.path(THEME), c.path("themes/shared")).unwrap(),
        &["shared", "a theme cannot have it"],
    );
    broken(
        |c| {
            let to = c.theme("sources/icon/skill-dig");
            copy(&c.path("shared/icon/skill-dig"), &to);
            fs::copy(
                c.path("shared/icon/skill-dig.toml"),
                to.with_extension("toml"),
            )
            .unwrap();
        },
        &["lantern-falls", "icon.skill-dig"],
    );
    broken(
        |c| {
            edit(
                c.theme("dressing/sandbox.toml"),
                "scenery.canopy",
                "scenery.palm",
            )
        },
        &["sandbox.toml", "scenery.palm"],
    );
}

#[test]
fn walker_sets() {
    broken(
        |c| {
            fs::remove_file(c.set("sources/walker/dig.toml")).unwrap();
            fs::remove_dir_all(c.set("sources/walker/dig")).unwrap();
        },
        &["shiba", "walker.dig", "missing"],
    );
    broken(
        |c| {
            let to = c.theme("sources/walker/stand");
            copy(&c.set("sources/walker/stand"), &to);
            let record = c.set("sources/walker/stand.toml");
            fs::copy(record, to.with_extension("toml")).unwrap();
        },
        &["lantern-falls", "walker.stand"],
    );
    broken(
        |c| {
            let from = "used_by_game = false";
            let to = "used_by_game = true";
            edit(c.path("walkers/travellers/set.toml"), from, to);
        },
        &["exactly one set", "found 2", "shiba", "travellers"],
    );
    broken(
        |c| {
            let to = "used_by_game = false";
            edit(c.set("set.toml"), "used_by_game = true", to);
        },
        &["exactly one set", "found 0"],
    );
    broken(
        |c| edit(c.theme("theme.toml"), "dusk = \"warm\", ", ""),
        &["lantern-falls", "dusk names no light"],
    );
    broken(
        |c| edit(c.theme("theme.toml"), "\"cool\"", "\"green\""),
        &["moonlight", "unknown light green"],
    );
    broken(
        |c| {
            let to = "[colours]\nwalker-main = [\"#ffffff\"]\n";
            edit(c.theme("colourways/dusk.toml"), "[colours]\n", to);
        },
        &["dusk", "walker-main", "elsewhere"],
    );
    broken(
        |c| {
            let to = "[colours]\nui-text = [\"#ffffff\"]\n";
            edit(c.set("colours/warm.toml"), "[colours]\n", to);
        },
        &["warm", "ui-text", "elsewhere"],
    );
    broken(
        |c| {
            let crate_light = c.theme("sources/body/crate-light/00.png");
            repaint(crate_light, |i| i.set(4, 5, 2));
        },
        &["crate-light", "entry 2", "Only walker sets"],
    );
    broken(
        |c| {
            let stand = c.set("sources/walker/stand/00.png");
            repaint(stand, |i| i.set(4, 5, 16));
        },
        &["shiba", "entry 16", "Only walker sets"],
    );
}

/// A set that the game does not use must not reach the game's pictures.
#[test]
fn the_level_shows_the_used_set() {
    let c = Copy::new();
    pack::build(&c.good()).unwrap();
    let level = |c: &Copy| {
        preview::write_all(&c.root()).unwrap();
        image::read_indexed(&c.path("preview/lantern-falls/level-dusk.png")).unwrap()
    };
    let before = level(&c);
    let main = |c: &Copy, set: &str| {
        let path = c.path("walkers").join(set).join("colours/warm.toml");
        let text = fs::read_to_string(path).unwrap();
        let line = text.lines().find(|l| l.starts_with("walker-main"));
        line.unwrap().split('"').nth(1).unwrap().to_string()
    };
    let hex = |c: palette::Colour| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    assert_eq!(hex(before.palette[2]), main(&c, "shiba"));
    edit(
        c.set("set.toml"),
        "used_by_game = true",
        "used_by_game = false",
    );
    edit(
        c.path("walkers/travellers/set.toml"),
        "used_by_game = false",
        "used_by_game = true",
    );
    pack::build(&c.good()).unwrap();
    let after = level(&c);
    assert_eq!(hex(after.palette[2]), main(&c, "travellers"));
    assert!(before.image != after.image);
}

#[test]
fn driven_frames() {
    let contract = "contract.toml";
    broken(
        |c| {
            edit(
                c.path(contract),
                "value = \"catapult-angle\"",
                "value = \"wind\"",
            )
        },
        &["catapult.arm", "the value wind"],
    );
    broken(
        |c| edit(c.path(contract), "value = \"catapult-tension\"\n", ""),
        &["catapult.winding", "must name a value"],
    );
    broken(
        |c| {
            let to = "play = \"loop\"\nturn = 0.5";
            edit(c.path(contract), "play = \"loop\"", to);
        },
        &["walker.walk", "only when its frames are driven"],
    );
    // An arm that turns further than its frames.
    ugly(
        |l| source(l, "catapult.arm").asset.turn = Some(0.6),
        &["catapult.arm", "frame 23", "outside"],
    );
    ugly(
        |l| {
            let winding = source(l, "catapult.winding");
            winding.frames[4] = winding.frames[3].clone();
        },
        &["catapult.winding", "same picture in frames 3 and 4"],
    );
    ugly(
        // A plank of the bucket over the place where walkers stand.
        |l| source(l, "catapult.sling").frames[0].fill(60, 120, 5, 1, 107),
        &["catapult.sling frame 0", "hides 5 pixels"],
    );
}

#[test]
fn wound_without_colour() {
    // The library itself is the sample that passes.
    let c = Copy::new();
    let lib = c.good();
    let report = check::art(&lib);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    let lamps = |colourway: &str| {
        let end = format!("against an unlit one in {colourway}");
        report.notes.iter().any(|n| n.ends_with(&end))
    };
    assert!(lamps("dusk") && lamps("moonlight"));
    // Lamps that shine at about 2:1, by moonlight only.
    ugly(
        |l| {
            let colours = &mut l.themes[0].colourways[1].1;
            colours[205..=208].fill([170, 140, 80]);
        },
        &["a lit lamp of the catapult has 2.", "in moonlight"],
    );
    // A latch that stays open, although the gear and the key still move.
    ugly(
        |l| {
            let winding = source(l, "catapult.winding");
            let open = winding.frames[7].clone();
            for y in 27..38 {
                for x in 27..36 {
                    winding.frames[8].set(x, y, open.get(x, y));
                }
            }
        },
        &["the latch of catapult.winding", "frames 7 and 8"],
    );
}

#[test]
fn ribbons() {
    let post = "scenery.lantern-post-ribbon";
    // Another bow in the same place is the artist's choice.
    let c = Copy::new();
    let mut lib = c.good();
    source(&mut lib, post).frames[0].fill(5, 31, 9, 8, 209);
    source(&mut lib, "scenery.ribbon").frames[0].fill(0, 0, 10, 8, 209);
    let problems = check::art(&lib).problems;
    assert!(problems.is_empty(), "{problems:?}");
    // One pixel beside the bow, in either picture.
    for id in [post, "scenery.lantern-post"] {
        ugly(
            |l| source(l, id).frames[0].fill(9, 39, 1, 1, 100),
            &[post, "scenery.lantern-post in 1 pixels"],
        );
    }
    ugly(
        |l| source(l, post).frames[0].fill(9, 33, 1, 1, 190),
        &[post, "the range lamp"],
    );
    ugly(
        |l| source(l, "scenery.ribbon").frames[0].fill(4, 2, 1, 1, 190),
        &["scenery.ribbon", "the range lamp"],
    );
    ugly(
        |l| source(l, "scenery.lantern-post").asset.id = "scenery.gone".into(),
        &[post, "scenery.lantern-post, which is missing"],
    );
}

/// The bow on the catapult is tied to the strut and hides nothing that shows its state, in any
/// pose.
#[test]
fn a_ribbon_leaves_the_catapult_clear() {
    let c = Copy::new();
    let mut lib = c.good();
    let text = fs::read_to_string(c.path("proof/lantern-falls.toml")).unwrap();
    let scene: toml::Table = text.parse().unwrap();
    let place = |id: &str| {
        let things = ["behind", "before"].map(|k| scene[k].as_array().unwrap());
        let found = things
            .into_iter()
            .flatten()
            .find(|t| t["asset"].as_str() == Some(id));
        let number = |v: &toml::Value| v.as_float().unwrap_or(v.as_integer().unwrap_or(0) as f64);
        let at = found.unwrap()["at"].as_array().unwrap();
        [number(&at[0]) as f32, number(&at[1]) as f32]
    };
    // Every drawn pixel of an asset, in art pixels of the scene, with its number.
    let mut pixels = |id: &str| -> Vec<(i32, i32, u8)> {
        let at = place(id);
        let source = source(&mut lib, id);
        let pivot = source.asset.pivot.unwrap();
        let [left, top] = [0, 1].map(|i| ((at[i] - pivot[i]) * 2.0).round() as i32);
        let drawn = |art: &Image| {
            let w = art.w;
            let all = art.px.iter().enumerate().filter(|(_, n)| **n != 0);
            all.map(|(i, n)| (left + (i % w) as i32, top + (i / w) as i32, *n))
                .collect::<Vec<_>>()
        };
        source.frames.iter().flat_map(drawn).collect()
    };
    let bow: BTreeSet<(i32, i32)> = pixels("scenery.ribbon")
        .iter()
        .map(|p| (p.0, p.1))
        .collect();
    // Where the bow crosses the strut, it covers the wood and reaches below it.
    let base = pixels("catapult.base");
    let wood: BTreeSet<(i32, i32)> = base
        .iter()
        .filter(|p| (112..=114).contains(&p.2))
        .map(|p| (p.0, p.1))
        .collect();
    let filled: BTreeSet<(i32, i32)> = base.iter().map(|p| (p.0, p.1)).collect();
    let round = |x: i32| {
        let covered = bow.iter().filter(|p| p.0 == x && wood.contains(p));
        let below = bow.iter().filter(|p| p.0 == x && !filled.contains(p));
        let above = |y: i32| wood.contains(&(x, y)) && !bow.contains(&(x, y));
        let top = bow.iter().filter(|p| p.0 == x).map(|p| p.1).min();
        covered.count() >= 3 && below.count() >= 1 && top.is_some_and(|y| !above(y - 1))
    };
    let columns: BTreeSet<i32> = bow.iter().map(|p| p.0).collect();
    assert!(
        columns.into_iter().filter(|x| round(*x)).count() >= 2,
        "the bow floats"
    );
    let hidden =
        |all: Vec<(i32, i32, u8)>| all.iter().filter(|p| bow.contains(&(p.0, p.1))).count();
    for id in ["catapult.winding", "catapult.arm", "catapult.sling"] {
        assert_eq!(hidden(pixels(id)), 0, "the bow hides {id}");
    }
    let mut lamps = pixels("catapult.base");
    lamps.retain(|p| (201..=208).contains(&p.2));
    assert!(!lamps.is_empty());
    assert_eq!(hidden(lamps), 0, "the bow hides a lamp");
}

#[test]
fn the_shadow_in_the_window() {
    let id = "scenery.cottage-shadow";
    // The middle of the window may show anything that keeps still.
    let c = Copy::new();
    let mut lib = c.good();
    source(&mut lib, id).frames[0].fill(66, 48, 20, 20, 110);
    let problems = check::art(&lib).problems;
    assert!(problems.is_empty(), "{problems:?}");
    // The frame of the window and the roof belong to both cottages.
    for (x, y) in [(75, 40), (58, 57), (20, 60)] {
        for piece in [id, "scenery.cottage"] {
            ugly(
                |l| source(l, piece).frames[0].fill(x, y, 1, 1, 100),
                &[id, "scenery.cottage in 1 pixels outside the window"],
            );
        }
    }
    for piece in [id, "scenery.cottage"] {
        ugly(
            |l| source(l, piece).frames[0].fill(75, 57, 1, 1, 190),
            &[&format!("the window of {piece} uses"), "the range lamp"],
        );
    }
}

#[test]
fn a_props_scene_needs_no_catapult() {
    let c = Copy::new();
    let scene = c.path("proof/lantern-falls.toml");
    let text = fs::read_to_string(&scene).unwrap();
    let kept: Vec<&str> = text
        .split("\n\n")
        .filter(|part| !part.contains("\"catapult."))
        .collect();
    fs::write(&scene, kept.join("\n\n")).unwrap();
    pack::build(&c.good()).unwrap();
    preview::write_all(&c.root()).unwrap();
    let picture = |name: &str| c.path("preview/lantern-falls").join(name).exists();
    assert!(picture("props-moonlight-still.png"));
    assert!(!picture("props-catapult-dusk.png"));
}

#[test]
fn a_lost_walker_falls_asleep() {
    ugly(
        |l| source(l, "walker.impact").frames.reverse(),
        &["shiba", "must end lower"],
    );
    ugly(
        |l| source(l, "walker.impact").asset.ticks = Some(5),
        &["shiba", "25 ticks", "at least 60"],
    );
}

#[test]
fn a_level_without_dressing_is_complete() {
    let c = Copy::new();
    fs::remove_dir_all(c.theme("dressing")).unwrap();
    pack::build(&c.good()).unwrap();
    preview::write_all(&c.root()).unwrap();
}

/// The contract must fit a theme with coarser pixels, not only Lantern Falls.
#[test]
fn a_theme_at_art_scale_1_builds_and_previews() {
    let c = Copy::new();
    let coarse = c.path("themes/coarse");
    copy(&c.path(THEME), &coarse);
    edit(coarse.join("theme.toml"), "scale = 2", "scale = 1");
    let lib = c.good_except("coarse");
    let theme = lib.themes.iter().find(|t| t.name == "coarse").unwrap();
    for s in theme.sources.iter().filter(|s| !s.asset.interface) {
        for (path, art) in s.paths.iter().zip(&s.frames) {
            let mut half = Image::new(art.w / 2, art.h / 2);
            for y in 0..half.h {
                for x in 0..half.w {
                    // The brighter part keeps thin shapes alive.
                    let at = |i: i32, j: i32| art.get(x as i32 * 2 + i, y as i32 * 2 + j);
                    half.px[y * half.w + x] = [at(0, 1), at(1, 1), at(0, 0), at(1, 0)]
                        .into_iter()
                        .find(|n| *n != 0)
                        .unwrap_or(0);
                }
            }
            let colours =
                (s.asset.kind != Kind::Amount).then_some(theme.colourways[0].1.as_slice());
            image::write(path, &half, colours).unwrap();
        }
    }
    pack::build(&c.good()).unwrap();
    preview::write_all(&c.root()).unwrap();
    let level = image::read_indexed(&c.path("preview/coarse/level-dusk.png"))
        .unwrap()
        .image;
    // Walkers keep their fine pixels, so the picture has two for each cell.
    assert_eq!((level.w, level.h), (2048, 1024));
}

impl Copy {
    /// Loads although one theme still has faults.
    fn good_except(&self, theme: &str) -> Library {
        let mut problems = Vec::new();
        let lib = model::load(&self.root(), &mut problems).unwrap();
        problems.extend(check::sources(&lib));
        assert!(problems.iter().all(|p| p.contains(theme)), "{problems:?}");
        lib
    }
}

// ── Build ───────────────────────────────────────────────────────────────

fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files(&path));
        } else {
            out.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
    out
}

fn relative(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let strip = |p: PathBuf| p.strip_prefix(dir).unwrap().to_path_buf();
    files(dir).into_iter().map(|(p, b)| (strip(p), b)).collect()
}

#[test]
fn two_processes_write_the_same_bytes() {
    let (a, b) = (Copy::new(), Copy::new());
    for c in [&a, &b] {
        let out = c.run("build");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let (a, b) = (relative(&a.path("build")), relative(&b.path("build")));
    assert!(a.len() > 20);
    assert!(a.contains_key(Path::new("lantern-falls/music.wav")));
    assert!(a == b);
}

#[test]
fn a_faulty_source_leaves_the_old_output() {
    let c = Copy::new();
    assert!(c.run("build").status.success());
    let before = files(&c.path("build"));
    fs::write(c.set("sources/walker/stand/00.png"), b"not a picture").unwrap();
    let out = c.run("build");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("walker/stand/00.png"));
    assert!(before == files(&c.path("build")));
}

#[test]
fn a_list_that_cannot_be_written_leaves_the_old_output() {
    let c = Copy::new();
    assert!(c.run("build").status.success());
    let before = files(&c.path("build"));
    edit(
        c.theme("colourways/moonlight.toml"),
        "\"#0a1030\"",
        "\"#0a1131\"",
    );
    // A folder in the place of the list makes the last step fail.
    let list = pack::list_path(&c.root());
    fs::remove_file(&list).unwrap();
    fs::create_dir_all(list.join("full")).unwrap();
    let out = c.run("build");
    assert!(!out.status.success());
    assert!(before == files(&c.path("build")));
    let left = |dir: &Path, start: &str| {
        fs::read_dir(dir)
            .unwrap()
            .any(|e| e.unwrap().file_name().to_str().unwrap().starts_with(start))
    };
    assert!(!left(&c.root(), ".") && !left(&c.dir.join("docs"), "assets.md-"));
}

/// The game reads only the packed files, so they must say how to use each frame.
#[test]
fn metadata_says_how_frames_are_used() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let atlas = |name: &str| preview::Packed::open(&build.join(name)).unwrap().atlas;
    let theme = atlas("lantern-falls");
    let play = |id: &str| theme.assets[id].play;
    let walkers = atlas(SET);
    assert_eq!(walkers.assets["walker.walk"].play, Some(Play::Loop));
    assert_eq!(walkers.assets["walker.impact"].play, Some(Play::Once));
    let set = fs::read_to_string(build.join(SET).join("set.json")).unwrap();
    assert!(set.contains("\"used_by_game\": true"));
    assert_eq!(play("catapult.arm"), Some(Play::Driven));
    let value = theme.assets["catapult.arm"].value.as_deref();
    assert_eq!(value, Some("catapult-angle"));
    // The bucket must follow the arm, and the gear the tension.
    let value = |id: &str| theme.assets[id].value.as_deref();
    assert_eq!(value("catapult.sling"), Some("catapult-angle"));
    assert_eq!(value("catapult.winding"), Some("catapult-tension"));
    assert_eq!(theme.assets["catapult.arm"].turn, Some(1.15));
    assert_eq!(play("scenery.boulder"), Some(Play::Variants));
    assert_eq!(play("hud.tag"), Some(Play::States));
    assert_eq!(theme.assets["hud.tag"].states.as_ref().unwrap().len(), 4);
    assert!(theme.assets["hud.strip"].tiles && !walkers.assets["walker.walk"].tiles);
    assert_eq!(atlas("shared").assets["liquid.kernel"].scale, 2);
    let runtime = fs::read_to_string(build.join("lantern-falls/runtime.json")).unwrap();
    assert!(runtime.contains("\"strips\"") && runtime.contains("\"lights\""));
}

#[test]
fn too_much_art_is_refused_with_the_space_required() {
    let c = Copy::new();
    let mut lib = c.good();
    let tree = source(&mut lib, "scenery.tree");
    let mut big = Image::new(2000, 3000);
    big.px.fill(90);
    tree.frames = vec![big; 3];
    let e = pack::build(&lib).unwrap_err();
    assert!(e.contains("need") && e.contains("2 are allowed"), "{e}");
    assert!(!c.path("build").exists());
}

#[test]
fn every_frame_keeps_its_numbers_and_has_a_free_border() {
    let c = Copy::new();
    let lib = c.good();
    let build = pack::build(&lib).unwrap();
    for part in lib.collections() {
        let dir = match part.walkers {
            Some(_) => build.join("walkers").join(&part.name),
            None => build.join(&part.name),
        };
        let packed = preview::Packed::open(&dir).unwrap();
        for s in &part.sources {
            let sprite = matches!(s.asset.kind, Kind::Sprite | Kind::Glyphs);
            for (i, art) in s.frames.iter().enumerate().filter(|_| sprite) {
                let id = &s.asset.id;
                let (got, _) = packed.frame(id, i).unwrap();
                let (x, y, w, h) = match s.asset.kind {
                    Kind::Glyphs => (0, 0, art.w, art.h),
                    _ => art.bounds().unwrap(),
                };
                assert!(got == art.crop(x as i32, y as i32, w, h), "{id} {i}");
                let f = packed.find(id, i).unwrap();
                let name = &packed.atlas.pages[f.page];
                let page = image::read_indexed(&dir.join(name)).unwrap().image;
                let [x, y, w, h] = f.rect.map(|v| v as i32);
                for q in -1..=w {
                    assert_eq!(
                        (page.get(x + q, y - 1), page.get(x + q, y + h)),
                        (0, 0),
                        "{id} {i}"
                    );
                }
                for q in -1..=h {
                    assert_eq!(
                        (page.get(x - 1, y + q), page.get(x + w, y + q)),
                        (0, 0),
                        "{id} {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_new_colour_changes_only_its_colourway() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let before = files(&build);
    edit(
        c.theme("colourways/moonlight.toml"),
        "\"#0a1030\"",
        "\"#0a1131\"",
    );
    pack::build(&c.good()).unwrap();
    let after = files(&build);
    let changed: Vec<_> = after
        .iter()
        .filter(|(p, b)| before[*p] != **b)
        .map(|(p, _)| p)
        .collect();
    assert_eq!(
        changed,
        [&build.join("lantern-falls/palette-moonlight.png")]
    );
}

#[test]
fn metadata_of_another_version_is_refused() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    edit(
        build.join("shared/atlas.json"),
        "\"version\": 1",
        "\"version\": 7",
    );
    let e = preview::write_all(&c.root()).unwrap_err();
    assert!(e.contains("version 7") && e.contains("version 1"), "{e}");
}

// ── Previews ────────────────────────────────────────────────────────────

#[test]
fn previews_need_the_packed_files() {
    let c = Copy::new();
    let out = c.run("preview");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("assets build"));
}

#[test]
fn the_crowd_has_100_walkers_in_every_state() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let crowd = preview::crowd_states(&build).unwrap();
    assert_eq!(crowd.len(), 100);
    assert_eq!(crowd.iter().collect::<BTreeSet<_>>().len(), 17);
    let out = preview::write_all(&c.root()).unwrap();
    for way in ["dusk", "moonlight"] {
        let n = files(&out.join("lantern-falls"))
            .keys()
            .filter(|p| p.to_string_lossy().contains(&format!("crowd-{way}")))
            .count();
        assert_eq!(n, 4);
    }
}

// ── Art ─────────────────────────────────────────────────────────────────

#[test]
fn pivots_and_outlines() {
    ugly(
        |l| {
            let f = &mut source(l, "walker.stand").frames[0];
            *f = f.crop(0, 1, f.w, f.h);
        },
        &["walker.stand", "ground"],
    );
    ugly(
        |l| {
            // Two pixels wider on one side.
            let s = source(l, "body.crate-light");
            let mut wide = Image::new(28, 24);
            wide.draw(&s.frames[0], 0, 0);
            wide.fill(24, 0, 2, 24, 110);
            s.frames[0] = wide;
        },
        &["body.crate-light", "pixels outside"],
    );
    ugly(
        |l| source(l, "walker.stand").frames[0].fill(0, 0, 48, 26, 0),
        &["walker.stand", "outline's top"],
    );
}

#[test]
fn contrast_and_interface() {
    ugly(
        |l| {
            // The outline takes the brightness of deep water, and so does the body.
            let deep = l.themes[0].colourways[0].1[142];
            for part in [1, 2, 4] {
                warm(l)[part] = deep;
            }
        },
        &["walkers of shiba reach only", "liquid-deep", "dusk"],
    );
    ugly(
        |l| warm(l)[4] = [150, 100, 60],
        &["shiba", "the rim reaches", "warm"],
    );
    ugly(
        |l| {
            let art = &mut source(l, "walker.walk").frames[3];
            art.px.iter_mut().filter(|n| **n == 4).for_each(|n| *n = 2);
        },
        &["shiba", "walker.walk frame 3 has no rim"],
    );
    ugly(
        |l| l.themes[0].colourways[0].1[16] = [90, 90, 120],
        &["lettering", "dusk", "4.5"],
    );
    ugly(
        |l| {
            let colours = &mut l.themes[0].colourways[1].1;
            colours[20] = colours[14];
        },
        &["ui-warn of hud.refused", "moonlight", "3:1"],
    );
}

/// "None left", "Readable at real size" and the contrast of ink in every state.
/// `the_library_passes_every_check` is the sample that passes.
#[test]
fn grounds_of_controls() {
    // The entry next to the darkest timber is too dark for ink, in one state only.
    for (id, frame, state) in [
        ("hud.tag", 0, "idle"),
        ("hud.block", 2, "selected"),
        ("hud.plate", 3, "unavailable"),
    ] {
        ugly(
            |l| {
                let px = &mut source(l, id).frames[frame].px;
                px.iter_mut().filter(|n| **n > 13).for_each(|n| *n = 111);
            },
            &["ui-dark of icon.", &format!("{id} when {state}"), "3:1"],
        );
    }
    ugly(
        |l| {
            // Grain over half of the block.
            let art = &mut source(l, "hud.block").frames[0];
            for y in (14..56).step_by(2) {
                art.fill(2, y, 36, 1, 114);
            }
        },
        &["hud.block frame 0 is not quiet"],
    );
    ugly(
        |l| source(l, "hud.tag").frames[3].fill(4, 60, 20, 3, 20),
        &["hud.tag frame 3 has its bar in the row of the key"],
    );
    ugly(
        |l| source(l, "hud.counter").frames[0].fill(60, 20, 8, 8, 110),
        &["hud.counter frame 0 is not plain"],
    );
    ugly(
        |l| l.themes[0].colourways[0].1[211..=212].fill([90, 90, 90]),
        &["ink reaches", "the card", "dusk", "4.5"],
    );
}

/// "Two similar icons": one of them is the other with a few pixels less.
#[test]
fn icons_differ() {
    let similar = |share: usize| {
        let c = Copy::new();
        let mut lib = c.good();
        let mut art = Image::new(26, 26);
        art.fill(0, 0, 20, 20, 13);
        let icon = |lib: &mut Library, id: &str, art: &Image| {
            let icons = &mut lib.shared.sources;
            let icon = icons.iter_mut().find(|s| s.asset.id == id).unwrap();
            icon.frames[0] = art.clone();
        };
        icon(&mut lib, "icon.skill-dig", &art);
        art.fill(0, 0, 20, share as i32 / 5, 0);
        icon(&mut lib, "icon.tool-remove", &art);
        let found = check::art(&lib).problems;
        let both = |p: &&String| p.contains("icon.skill-dig") && p.contains("icon.tool-remove");
        found.iter().find(both).cloned()
    };
    let found = similar(20).expect("the check fails");
    assert!(found.contains("differ in 20%"), "{found}");
    assert_eq!(similar(35), None);
}

/// The sizes of the strip before this one.
#[test]
fn old_sizes_of_the_strip_fail() {
    for (path, [w, h]) in [
        ("shared/icon/skill-dig/00.png", [18, 18]),
        ("shared/icon/tool-fire/00.png", [18, 18]),
        ("themes/lantern-falls/sources/hud/tag/00.png", [40, 40]),
        ("themes/lantern-falls/sources/hud/strip/00.png", [512, 48]),
        ("themes/lantern-falls/sources/hud/counter/00.png", [80, 36]),
    ] {
        broken(
            |c| repaint(c.path(path), |i| *i = i.crop(0, 0, w, h)),
            &[path, &format!("is {w} × {h} pixels")],
        );
    }
}

#[test]
fn flashes() {
    // One bright entry among four, for 50 ms each.
    assert_eq!(check::flash_rate(&[1.0, 0.0, 0.0, 0.0], 0.05), 5);
    assert_eq!(check::flash_rate(&[1.0, 0.0, 0.0, 0.0], 0.1), 3);
    // The first value lies in the middle of the swings.
    let foam = [0.30, 0.39, 0.30, 0.21, 0.30, 0.30];
    assert_eq!(check::flash_rate(&foam, 0.02), 9);
    // Changes below 0.1, or above 0.8, are not flashes.
    assert_eq!(check::flash_rate(&[0.09, 0.0], 0.05), 0);
    assert_eq!(check::flash_rate(&[1.0, 0.85], 0.05), 0);
    ugly(
        |l| {
            let c = l.themes[0]
                .palette
                .cycles
                .iter_mut()
                .find(|c| c.name == "fall");
            c.unwrap().step_ms = 20;
        },
        &["range fall flashes", "times a second"],
    );
}

#[test]
fn similar_states() {
    ugly(
        |l| {
            let frames = source(l, "walker.float").frames.clone();
            source(l, "walker.fall").frames = frames[..1].to_vec();
            source(l, "walker.float").frames = frames[..1].to_vec();
        },
        &["walker.fall and walker.float", "15%"],
    );
}

#[test]
fn seams_repeats_and_materials() {
    ugly(
        |l| {
            let f = &mut source(l, "terrain.diggable").frames[0];
            for y in 0..f.h as i32 {
                f.set(0, y, 97);
                f.set(f.w as i32 - 1, y, 103);
            }
            // Keeps the inside calm, so that only the joint stands out.
        },
        &["terrain.diggable", "seam"],
    );
    ugly(
        |l| {
            let same = Image::new(512, 512);
            source(l, "terrain.detail").frames[0] = same;
        },
        &["repeats after 768 × 256 cells"],
    );
    ugly(
        |l| {
            // The same ground, moved by 7 pixels.
            let ground = source(l, "terrain.diggable").frames[0].clone();
            let mut moved = ground.clone();
            for y in 0..ground.h as i32 {
                for x in 0..ground.w as i32 {
                    moved.set(x, y, ground.tile(x + 7, y));
                }
            }
            source(l, "terrain.solid").frames[0] = moved;
        },
        &["same pattern in greyscale"],
    );
    for id in ["terrain.diggable", "terrain.solid", "background.backdrop"] {
        ugly(
            |l| source(l, id).frames[0].fill(50, 60, 40, 40, 0),
            &[id, "hole at 50, 60"],
        );
    }
    ugly(
        |l| source(l, "terrain.edge-solid").frames[4].px.fill(0),
        &["ground 2", "Top"],
    );
    ugly(
        |l| source(l, "terrain.edge-cut").frames[2].px.fill(0),
        &["open sides", "Left"],
    );
}

#[test]
fn a_fresh_hole_has_no_grass_and_the_old_surface_keeps_it() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.ground().unwrap();
    let leaf = &theme.cycles.roles["leaf"];
    let grass = |n: u8| (leaf.first..=leaf.last).contains(&u16::from(n));
    let mut g = Grid::new(80, 60);
    for i in 20 * 80..60 * 80 {
        g.now[i] = draw::DIGGABLE;
        g.start[i] = draw::DIGGABLE;
    }
    g.settle(theme.runtime.ground.hollow);
    for y in 20..40 {
        for x in 30..50 {
            g.now[y * 80 + x] = draw::AIR;
        }
    }
    let row = |g: &Grid, y: i32, from: i32, to: i32| -> Vec<(u8, Option<Side>)> {
        (from * 2..to * 2).map(|x| art.pixel(g, x, y * 2)).collect()
    };
    // The old surface beside the hole.
    assert!(
        row(&g, 20, 5, 25)
            .iter()
            .all(|(n, s)| grass(*n) && *s == Some(Side::Top))
    );
    // The floor of the hole.
    let floor = row(&g, 40, 32, 48);
    assert!(
        floor
            .iter()
            .all(|(n, s)| !grass(*n) && *s == Some(Side::Top))
    );
    // Its sides, without the rows that the floor and the surface cover.
    for x in [29, 50] {
        for y in 28 * 2..36 * 2 {
            let (n, side) = art.pixel(&g, x * 2 + i32::from(x == 29), y);
            assert!(!grass(n) && matches!(side, Some(Side::Left | Side::Right)));
        }
    }
    // Edges of masonry that digging uncovers have no moss either. The masonry itself has some.
    let mut under = g.clone();
    for i in 40 * 80..60 * 80 {
        under.now[i] = draw::SOLID;
        under.start[i] = draw::SOLID;
    }
    for y in 34..46 {
        assert!(
            row(&under, y, 32, 48)
                .iter()
                .all(|(n, s)| s.is_none() || !grass(*n))
        );
    }
    // Digging does not change ground that lies further away.
    let mut whole = g.clone();
    whole.now = whole.start.clone();
    assert_eq!(row(&g, 50, 0, 80), row(&whole, 50, 0, 80));
}

/// "Loud ground". `the_library_passes_every_check` is the sample that passes.
#[test]
fn quiet_ground() {
    let loud = |l: &mut Library| {
        // One pixel in 12 takes the lightest step.
        let ground = &mut source(l, "terrain.diggable").frames[0];
        ground.px.iter_mut().step_by(12).for_each(|n| *n = 103);
    };
    for way in ["dusk", "moonlight"] {
        ugly(
            loud,
            &["lantern-falls", &format!("too loud in {way}, 0."), "0.075"],
        );
    }
}

/// Gives every colour of one role this grey, in both colourways.
fn grey(lib: &mut Library, role: &str, value: u8) {
    let theme = &mut lib.themes[0];
    let role = theme.palette.role(role).unwrap();
    let own = usize::from(role.first)..=usize::from(role.last);
    for (_, colours) in &mut theme.colourways {
        colours[own.clone()].fill([value; 3]);
    }
}

/// "Order of lightness". `the_library_passes_every_check` is the sample that passes.
#[test]
fn order_of_lightness() {
    // The edge keeps its grass, and the ground takes a lightness close to it.
    for (way, edge) in [("dusk", "53."), ("moonlight", "48.")] {
        ugly(
            |l| grey(l, "earth", 100),
            &[
                "lantern-falls: the edge is not clear enough",
                &format!("in {way}: the walkable edge has a lightness of {edge}"),
                "the ground below 42.",
            ],
        );
    }
    for way in ["dusk", "moonlight"] {
        // Grey 170 has a lightness of 69, the front row 69 and 71.
        ugly(
            |l| grey(l, "leaf", 170),
            &[
                "walkers are not clear enough",
                way,
                "the walkable edge",
                "69.",
            ],
        );
    }
}

/// "Sky brighter than the walkers": grey 250 has a lightness of 98. The sun or moon gets the same
/// grey, because its disc alone may be lighter.
#[test]
fn a_bright_sky_passes() {
    let c = Copy::new();
    let mut lib = c.good();
    grey(&mut lib, "sky", 250);
    grey(&mut lib, "sun", 250);
    let found = check::art(&lib);
    assert_eq!(found.problems, [""; 0]);
    let light = ["lightest background 98.", "lightest background 99."];
    let measured = |n: &&String| light.iter().any(|l| n.contains(l));
    assert_eq!(found.notes.iter().filter(measured).count(), 2);
}

/// "Colour that hides the back row": without a dark outline, only its lighter parts are left.
/// The front row still has its rim.
#[test]
fn back_row_stands_out() {
    let hide = |l: &mut Library| {
        let own = warm(l);
        own[3] = own[2];
        own[6] = own[2];
        own[1] = own[2];
    };
    ugly(hide, &["the back row of shiba reach only", "entry", "dusk"]);
}

/// Air beside ground: a hollow of 40 cells with a lower rim on its right, and a valley that is
/// one cell wider than the theme's distance.
fn valleys(theme: &preview::Theme) -> (Grid, i32) {
    let wide = i32::from(theme.runtime.ground.hollow) + 1;
    let mut g = Grid::new(160 + wide, 120);
    for y in 0..g.h {
        for x in 0..g.w {
            let hollow = (30..70).contains(&x) && y < 80;
            let valley = (120..120 + wide).contains(&x) && y < 80;
            let top = if x < 50 { 20 } else { 30 };
            if y >= top && !hollow && !valley {
                let i = (y * g.w + x) as usize;
                g.now[i] = draw::DIGGABLE;
                g.start[i] = draw::DIGGABLE;
            }
        }
    }
    g.settle(theme.runtime.ground.hollow);
    (g, wide)
}

/// "Hollow below the ledge" and "Open air": the wall fills a hollow up to its lower rim.
#[test]
fn a_hollow_has_a_back() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.ground().unwrap();
    let (g, wide) = valleys(&theme);
    // Without the cells that the edges beside them reach.
    for x in 33 * 2..67 * 2 {
        assert!((30 * 2..80 * 2).all(|y| art.pixel(&g, x, y).0 != 0));
        // The grass on the far rim rises by at most 16 pixels.
        assert!((0..30 * 2 - 16).all(|y| art.pixel(&g, x, y).0 == 0));
    }
    for x in 123 * 2..(117 + wide) * 2 {
        assert!((0..74 * 2).all(|y| art.pixel(&g, x, y).0 == 0));
    }
}

/// The wall ends in an uneven rim with grass that is darker than the grass in front.
#[test]
fn the_far_rim_is_uneven_and_dark() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.ground().unwrap();
    let (g, _) = valleys(&theme);
    let leaf = &theme.cycles.roles["leaf"];
    let (mut tops, mut grass) = (BTreeSet::new(), 0);
    for x in 33 * 2..67 * 2 {
        let shown = |y: i32| art.pixel(&g, x, y).0;
        tops.insert((0..80 * 2).find(|y| shown(*y) != 0).unwrap());
        for n in (0..40 * 2).map(shown).map(u16::from) {
            if (leaf.first..=leaf.last).contains(&n) {
                grass += 1;
                assert!(n + 3 <= leaf.last, "{x}: {n}");
            }
        }
    }
    assert!(tops.len() > 3 && grass > 200, "{tops:?}, {grass}");
}

/// Deadly falls are longer than this in the tests below.
const SAFE: i32 = 100;

/// Holes of 40 cells in ground of 200 rows, and what each is.
fn holes(theme: &preview::Theme) -> Grid {
    let mut g = Grid::new(520, 260);
    // The left side and the depth. The others go through to the bottom of the level.
    let floors = [
        (20, SAFE),
        (80, SAFE + 1),
        (140, 230),
        (200, 230),
        (260, 230),
    ];
    for y in 30..g.h {
        for x in 0..g.w {
            let hole = floors
                .iter()
                .find(|(left, _)| (*left..left + 40).contains(&x));
            let i = (y * g.w + x) as usize;
            if hole.is_none_or(|(_, deep)| y >= 30 + deep) {
                g.now[i] = draw::DIGGABLE;
                g.start[i] = draw::DIGGABLE;
            }
        }
    }
    // One bridge ends in the air, the other reaches the far side.
    for (columns, last) in [(200..230, 29), (260..300, 29)] {
        for x in columns {
            g.now[(last * g.w + x) as usize] = draw::BRIDGE;
        }
    }
    g.safe_fall = SAFE as f32;
    g.settle(theme.runtime.ground.hollow);
    g
}

/// "Deadly gap", "Hollow with a harmless drop", "A shaft becomes deadly", "A hole loses its
/// floor", "Bridge across the hole" and "Liquid on the floor": no grass on the far edge and still
/// mist on the floor, only where a fall from the rim is deadly.
#[test]
fn a_deadly_hole_has_mist_and_no_grass() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.ground().unwrap();
    let mut g = holes(&theme);
    let (leaf, rows) = (&theme.cycles.roles["leaf"], i32::from(art.look.mist));
    // Grass on the far edge and mist in the middle of a hole, without the edges beside it.
    let looks = |g: &Grid, left: i32, deep: i32| {
        let (mut grass, mut mist) = (0, [0; 2]);
        let floor = 30 + deep;
        for x in (left + 4) * 2..(left + 36) * 2 {
            for y in 20 * 2..floor * 2 {
                let (n, side) = art.pixel(g, x, y);
                if side.is_some() {
                    continue;
                }
                grass += i32::from((leaf.first..=leaf.last).contains(&u16::from(n)));
                // Its wisps rise a little above their rows.
                let high = y < (floor - rows * 3 / 2) * 2;
                let foggy = (art.mist.0 + 1..=art.mist.0 + draw::MIST_STEPS).contains(&n);
                mist[usize::from(high)] += i32::from(foggy);
            }
        }
        (grass > 0, mist[0] > 1000, mist[1] > 0)
    };
    let (harmless, deadly) = ((true, false, false), (false, true, false));
    assert_eq!(looks(&g, 20, SAFE), harmless);
    assert_eq!(looks(&g, 80, SAFE + 1), deadly);
    assert_eq!(looks(&g, 140, 230), deadly);
    assert_eq!(looks(&g, 200, 230), deadly, "half a bridge");
    assert_eq!(looks(&g, 260, 230), harmless, "a whole bridge");
    // Digging, first as deep as is harmless, then one row more, then through the lowest row.
    let dig = |g: &mut Grid, deep: i32| {
        for y in 30..30 + deep {
            let first = (y * g.w + 400) as usize;
            g.now[first..first + 40].fill(draw::AIR);
        }
        g.find_drops()
    };
    let columns: Vec<i32> = (400..440).collect();
    assert!(dig(&mut g, SAFE).is_empty());
    assert_eq!(looks(&g, 400, SAFE), harmless);
    for deep in [SAFE + 1, 230] {
        assert_eq!(dig(&mut g, deep), columns);
        assert_eq!(looks(&g, 400, deep), deadly);
    }
    // Liquid takes the mist away, not the bare edge. It runs out of a hole without a floor.
    let flooded = g.flood(|_| true);
    assert_eq!(flooded, (80..120).collect::<Vec<i32>>());
    assert_eq!(looks(&g, 80, SAFE + 1), (false, false, false));
    assert_eq!(looks(&g, 400, 230), deadly);
    // A fall into the hole of a bridge that is gone is deadly again.
    let bridge = (29 * g.w + 280) as usize;
    g.now[bridge] = draw::AIR;
    assert_eq!(g.find_drops(), (260..300).collect::<Vec<i32>>());
    assert_eq!(looks(&g, 260, 230), deadly);
    // It lies still: no entry of its ramp cycles.
    let span = u16::from(art.mist.0)..u16::from(art.mist.0 + art.mist.1);
    let mut ranges = theme.cycles.cycles.iter();
    assert!(ranges.all(|r| r.last < span.start || r.first >= span.end));
}

/// "Crate in a hollow by moonlight": its border stands out from the dark wall on all four sides.
#[test]
fn a_wooden_crate_has_an_outline() {
    let c = Copy::new();
    let mut lib = c.good();
    let dark = usize::from(lib.themes[0].palette.role("earth").unwrap().first);
    let art = source(&mut lib, "body.crate-light").frames[0].clone();
    let (w, h) = (art.w, art.h);
    let border = |i: &usize| [0, w - 1].contains(&(i % w)) || [0, h - 1].contains(&(i / w));
    let border: BTreeSet<u8> = (0..w * h).filter(border).map(|i| art.px[i]).collect();
    assert_eq!(border.len(), 1, "the border differs between its sides");
    let border = usize::from(*border.first().unwrap());
    for (name, colours) in &lib.themes[0].colourways {
        let ratio = palette::contrast(colours[border], colours[dark]);
        assert!(ratio >= 2.0, "{name}: {ratio}");
    }
}

/// The mist may not use a ramp that cycles.
#[test]
fn mist_does_not_move() {
    for (role, says) in [("mist", "must not cycle"), ("nothing", "is missing")] {
        ugly(
            |l| l.themes[0].theme.as_mut().unwrap().ground.mist_role = role.into(),
            &["mist's role", says],
        );
    }
}

/// A theme without the near layer is complete, but its picture and its place belong together.
#[test]
fn the_near_layer_is_optional() {
    let near = "[[layer]]\nid = \"background.near\"\nparallax = [0.7, 0.5]\n";
    let remove = |c: &Copy| {
        fs::remove_dir_all(c.theme("sources/background/near")).unwrap();
        fs::remove_file(c.theme("sources/background/near.toml")).unwrap();
    };
    let unplaced = |c: &Copy| edit(c.theme("theme.toml"), near, "");
    broken(unplaced, &["does not place layer background.near"]);
    broken(remove, &["background.near", "has no picture"]);

    let c = Copy::new();
    unplaced(&c);
    remove(&c);
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    assert_eq!(theme.runtime.layers.len(), 2);
}

/// A layer in front never falls behind the layers at its back, and none overtakes the level.
#[test]
fn layers_move_in_their_order() {
    for wrong in ["[0.4, 0.5]", "[0.7, 0.1]", "[1.1, 0.5]"] {
        broken(
            |c| edit(c.theme("theme.toml"), "[0.7, 0.5]", wrong),
            &["lantern-falls", "background.near", "must not move slower"],
        );
    }
}

/// Entry 171 belongs to the falls, which cycle.
#[test]
fn the_near_layer_is_still() {
    broken(
        |c| {
            edit(
                c.theme("sources/background/near.toml"),
                "\"forest\"",
                "\"forest\", \"fall\"",
            );
            repaint(c.theme("sources/background/near/00.png"), |a| a.px[0] = 171);
        },
        &["near/00.png", "entry 171", "must be still"],
    );
}

/// A dip of 7 rows in a surface shows no wall, and one of 8 rows does.
#[test]
fn a_dip_is_no_hollow() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.ground().unwrap();
    for deep in [7, 8] {
        let mut g = Grid::new(100, 80);
        for i in 40 * 100..80 * 100 {
            if !(30..70).contains(&(i % 100)) || i / 100 >= 40 + deep {
                g.now[i] = draw::DIGGABLE;
                g.start[i] = draw::DIGGABLE;
            }
        }
        g.settle(theme.runtime.ground.hollow);
        assert_eq!(art.pixel(&g, 50 * 2, 40 * 2).0 != 0, deep == 8);
    }
}

/// "Digging beside a hollow": its wall is the one that the same ground shows once it is dug.
#[test]
fn the_wall_of_a_hollow_joins_that_of_a_tunnel() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.ground().unwrap();
    let (mut hollow, _) = valleys(&theme);
    let mut dug = hollow.clone();
    for y in 30..80 {
        for x in 30..70 {
            dug.start[(y * dug.w + x) as usize] = draw::DIGGABLE;
        }
    }
    dug.settle(theme.runtime.ground.hollow);
    for g in [&mut hollow, &mut dug] {
        for y in 50..70 {
            for x in 10..30 {
                g.now[(y * g.w + x) as usize] = draw::AIR;
            }
        }
    }
    // The middle of the tunnel and the hollow, across the old border at cell 30.
    for y in 60 * 2..66 * 2 {
        for x in 13 * 2..67 * 2 {
            let (one, other) = (art.pixel(&hollow, x, y), art.pixel(&dug, x, y));
            assert!(one == other && one.0 != 0 && one.1.is_none(), "{x}, {y}");
        }
    }
}

#[test]
fn liquid_at_rest() {
    ugly(
        |l| l.themes[0].theme.as_mut().unwrap().liquid.threshold = 1.5,
        &["holes in the liquid"],
    );
    ugly(
        |l| {
            let colours = &mut l.themes[0].colourways[0].1;
            colours[153] = colours[133];
        },
        &["surface line", "dusk"],
    );
}

/// The number of a pixel depends on place, not on which particle covers it.
#[test]
fn liquid_ignores_the_order_of_particles() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let shared = preview::Packed::open(&build.join("shared")).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.liquid(&shared).unwrap();
    let mut drops: Vec<Particle> = (0..200)
        .map(|i| Particle {
            x: 5.0 + (i % 20) as f32 * 2.0,
            y: 5.0 + (i / 20) as f32 * 2.0,
            speed: 0.0,
        })
        .collect();
    // One canvas for all pictures: nothing of an earlier one may stay.
    let mut canvas = Canvas::new(100, 60);
    let mut paint = |drops: &[Particle]| {
        let mut out = Image::new(100, 60);
        art.paint(
            &mut canvas,
            drops,
            |_, _| false,
            |_, _| false,
            |x, y, n| out.set(x, y, n),
        );
        out
    };
    let one = paint(&drops);
    assert!(paint(&[]).px.iter().all(|n| *n == 0));
    drops.reverse();
    assert!(one == paint(&drops));
    assert!(one.px.iter().any(|n| *n != 0));
}

/// Drops in even rows, as a level places them, have one line on top and none at their sides.
#[test]
fn even_rows_of_drops_have_one_surface() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let shared = preview::Packed::open(&build.join("shared")).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.liquid(&shared).unwrap();
    let drops: Vec<Particle> = (0..400)
        .map(|i| Particle {
            x: 5.0 + (i % 20) as f32 * 2.0,
            y: 5.0 + (i / 20) as f32 * 2.0,
            speed: 0.0,
        })
        .collect();
    let mut out = Image::new(100, 100);
    let mut canvas = Canvas::new(100, 100);
    art.paint(
        &mut canvas,
        &drops,
        |_, _| false,
        |_, _| false,
        |x, y, n| out.set(x, y, n),
    );
    let (left, top, w, h) = out.bounds().unwrap();
    let line = art.surface.0..art.surface.0 + art.surface.1;
    let rows = usize::from(art.surface.1);
    for (i, n) in out.px.iter().enumerate().filter(|(_, n)| **n != 0) {
        // The corners are round.
        assert!(
            !line.contains(n) || i / 100 < top + rows + 2,
            "{}, {}",
            i % 100,
            i / 100
        );
    }
    for x in left + 4..left + w - 4 {
        assert_eq!(out.px[top * 100 + x], art.surface.0, "{x}");
        assert!((top..top + h - 2).all(|y| out.px[y * 100 + x] != 0), "{x}");
    }
}

/// Under a ledge inside a pool the water stays deep, and has no surface line.
#[test]
fn only_air_makes_a_surface() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let shared = preview::Packed::open(&build.join("shared")).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    let art = theme.liquid(&shared).unwrap();
    // A ledge from cell 20 to 30, 40 cells below the surface. Below it, the first
    // particles leave a dry gap.
    let ledge = |x: f32, y: f32| (20.0..30.0).contains(&x) && (45.0..50.0).contains(&y);
    let drops: Vec<Particle> = (0..1500)
        .map(|i| (5.0 + (i % 25) as f32 * 2.0, 5.0 + (i / 25) as f32 * 2.0))
        .filter(|&(x, y)| !ledge(x, y) && !ledge(x, y - 3.0))
        .map(|(x, y)| Particle { x, y, speed: 0.0 })
        .collect();
    let mut out = Image::new(112, 260);
    let mut canvas = Canvas::new(out.w, out.h);
    let blocked = |x: i32, y: i32| ledge(x as f32 / 2.0, y as f32 / 2.0);
    art.paint(
        &mut canvas,
        &drops,
        blocked,
        |_, _| false,
        |x, y, n| out.set(x, y, n),
    );
    let line = art.surface.0..art.surface.0 + art.surface.1;
    let shallow = art.bodies[0].0..art.bodies[0].0 + art.bodies[0].1;
    for y in 100..180 {
        for x in 20..80 {
            let n = out.get(x, y);
            assert!(!line.contains(&n) && !shallow.contains(&n));
        }
    }
    assert!((20..80).all(|x| (0..20).any(|y| line.contains(&out.get(x, y)))));
}

#[test]
fn a_still_pool_cycles_without_changing_a_number() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let theme = preview::Theme::open(&build.join("lantern-falls")).unwrap();
    // The numbers come from the particles alone, so only the palette can move.
    let role = &theme.cycles.roles["liquid-deep"];
    let deep = usize::from(role.first)..=usize::from(role.last);
    let (now, later) = (theme.colours(0, 0, 0.5), theme.colours(0, 1000, 0.5));
    assert_ne!(now[deep.clone()], later[deep]);
    let line = usize::from(theme.cycles.roles["liquid-surface"].first);
    assert_eq!(now[line], later[line]);
}

// ── Sound ───────────────────────────────────────────────────────────────

const MUSIC: &str = "music.toml";
const SKILL: &str = "shared/sound/skill.toml";

/// A record and a plain tone without a fade, for sounds that a test writes.
const TONE: &str = r#"
[record]
author = "Test"
method = "Test"
licence = "MIT"
originality = "No melody was taken from another work"
originality_reviewed = "2026-12-23"

[[instrument]]
name = "tone"
wave = "fm"
level = 1.0
attack = 0.0
decay = 0.0
sustain = 1.0
release = 0.01
"#;

/// Checks one sound that the test wrote as a theme's music or as an effect.
fn heard(c: &Copy, path: PathBuf, head: &str, notes: &str) -> Vec<String> {
    let track = format!("[[track]]\ninstrument = \"tone\"\nnotes = \"{notes}\"\n");
    fs::write(path, format!("title = \"Test\"\n{head}\n{TONE}\n{track}")).unwrap();
    sound::check(&c.good()).problems
}

#[test]
fn faulty_notes_name_the_file_and_leave_the_old_output() {
    let c = Copy::new();
    assert!(c.run("build").status.success());
    let before = files(&c.path("build"));
    let music = c.theme(MUSIC);
    edit(music, "instrument = \"bell\"", "instrument = \"bugle\"");
    let out = c.run("build");
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    says(&[text], &["lantern-falls/music.toml", "`bugle`"]);
    assert!(before == files(&c.path("build")));

    broken(
        |c| edit(c.theme(MUSIC), "F#4:1*0.8", "H4:1*0.8"),
        &["music.toml", "`H4:1*0.8` is not a note"],
    );
    broken(
        |c| edit(c.theme(MUSIC), "F#4:1*0.8", "F#4:2*0.8"),
        &["lead", "bar 5 ends after 16 beats"],
    );
    broken(
        |c| edit(c.theme(MUSIC), "beats = 108.0", "beats = 111.0"),
        &["lead", "take 108 beats, not 111"],
    );
    broken(
        |c| edit(c.theme(MUSIC), "tempo = 80.0", "tempo = 0.0"),
        &["music.lantern-falls", "tempo is 0"],
    );
    broken(
        |c| edit(c.path(SKILL), "beats = 0.42", "beats = 0.38"),
        &["sound.skill", "a note rings until"],
    );
    broken(
        |c| fs::write(c.path("shared/sound/bark.mp3"), b"").unwrap(),
        &["bark.mp3", "not a file of an effect"],
    );
}

#[test]
fn a_sound_needs_its_record() {
    for (field, value) in [
        ("author", "Tumblekin project"),
        ("licence", "MIT"),
        ("originality", "No melody was taken from another work"),
    ] {
        let line = format!("{field} = \"{value}\"\n");
        broken(
            |c| edit(c.path(SKILL), &line, ""),
            &["sound.skill", &format!("no {field}")],
        );
    }
    broken(
        |c| edit(c.path(SKILL), "No melody was", "One melody was"),
        &["sound.skill", "No melody was taken"],
    );
}

#[test]
fn sounds_have_the_form_that_the_game_reads() {
    let c = Copy::new();
    let build = pack::build(&c.good()).unwrap();
    let list = fs::read_to_string(build.join("shared/sounds.json")).unwrap();
    let list: sound::List = serde_json::from_str(&list).unwrap();
    let effects = [
        "break", "crate", "loss", "pour", "refusal", "remove", "rescue", "skill", "spawn",
        "splash", "throw",
    ];
    let mut ids = vec!["music.lantern-falls".to_string()];
    ids.extend(effects.map(|e| format!("sound.{e}")));
    assert!(list.sounds.keys().eq(&ids), "{:?}", list.sounds.keys());
    for (id, entry) in list.sounds {
        let bytes = fs::read(build.join(&entry.file)).unwrap();
        let short = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        let rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
        let channels = if id.starts_with("music.") { 2 } else { 1 };
        // Uncompressed, channels and bits.
        assert_eq!([short(20), short(22), short(34)], [1, channels, 16], "{id}");
        assert_eq!(
            (rate, &bytes[..4], &bytes[36..40]),
            (48_000, &b"RIFF"[..], &b"data"[..])
        );
        assert_eq!(entry.channels, usize::from(channels));
        assert_eq!(bytes.len(), 44 + entry.samples * entry.channels * 2);
    }
}

#[test]
fn lengths_of_sounds() {
    let c = Copy::new();
    let effect = || c.path("shared/sound/long.toml");
    let head = "tempo = 60.0\nlevel = 0.5\nbeats = 1.6";
    let found = heard(&c, effect(), head, "A4:1.5");
    says(&found, &["sound.long", "1.60 s", "at most 1.5 s"]);
    let found = heard(&c, effect(), &head.replace("1.6", "1.5"), "A4:1.4");
    assert!(found.is_empty(), "{found:?}");

    let head = "tempo = 60.0\nlevel = 0.4\nbeats = 59.0";
    let found = heard(&c, c.theme(MUSIC), head, "A4:59");
    says(&found, &["music.lantern-falls", "59.00 s", "60 to 90 s"]);
    let head = format!("sketch = true\n{head}");
    let found = heard(&c, c.theme(MUSIC), &head, "A4:59");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn all_sounds_together_have_a_limit() {
    let c = Copy::new();
    let mut lib = c.good();
    for _ in 0..3 {
        lib.sounds.extend(c.good().sounds);
    }
    says(&sound::check(&lib).problems, &["20 MB are allowed"]);
}

#[test]
fn unclean_effects() {
    let c = Copy::new();
    let effect = || c.path("shared/sound/test.toml");
    let head = "tempo = 60.0\nbeats = 1.0\nlevel = ";
    // The second note adds to the first and is too much.
    let two = "A4+A4:0.5";
    let found = heard(
        &c,
        effect(),
        &format!("{head}0.6"),
        &format!("A4:0.4 {two}"),
    );
    says(&found, &["sound.test", "too loud", "at 0.40"]);
    let found = heard(
        &c,
        effect(),
        &format!("{head}0.3"),
        &format!("A4:0.4 {two}"),
    );
    assert!(found.is_empty(), "{found:?}");
    let found = heard(&c, effect(), &format!("{head}0.0"), "A4:0.5");
    says(&found, &["sound.test", "silent throughout"]);
    // Noise without a fade is strong from its first sample.
    let text = fs::read_to_string(effect()).unwrap();
    let text = text.replace("level = 0.0", "level = 0.4");
    fs::write(effect(), text.replace("\"fm\"", "\"noise\"")).unwrap();
    says(&sound::check(&c.good()).problems, &["sound.test", "begins"]);
}

#[test]
fn music_repeats_without_a_click() {
    let c = Copy::new();
    let head = "sketch = true\ntempo = 60.0\nbeats = 4.0\nlevel = 0.4";
    let render = |c: &Copy| {
        let lib = c.good();
        let music = lib.sounds.iter().find(|s| s.id == "music.lantern-falls");
        music.unwrap().render().unwrap()
    };
    // The end of the last note is heard at the beginning, which is a rest.
    let found = heard(&c, c.theme(MUSIC), head, "-:2 A4:2");
    assert!(found.is_empty(), "{found:?}");
    let left = &render(&c).channels[0];
    assert!(left[..480].iter().any(|s| s.abs() > 1000));
    assert!(left[480..96_000].iter().all(|s| *s == 0));

    // The last sample is changed to one far away from the first.
    let mut samples = render(&c);
    let music = |lib: &Library| lib.sounds.iter().position(|s| s.id.starts_with("music."));
    let lib = c.good();
    let sound = &lib.sounds[music(&lib).unwrap()];
    assert!(sound::limits(sound, &samples).is_empty());
    let cut = samples.channels[0].iter().rposition(|s| *s > 9000).unwrap();
    for channel in &mut samples.channels {
        channel.truncate(cut);
        channel[..480].fill(0);
    }
    says(
        &sound::limits(sound, &samples),
        &["clicks where it repeats"],
    );
}
