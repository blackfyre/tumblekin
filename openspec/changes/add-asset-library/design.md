# Design

## Context

See proposal.md for the motivation and `docs/asset-inventory.md` for the assets. The constraints come from `docs/technical-comparison.md` and the two existing changes:

- The simulation is a crate without an engine. Bevy 0.20.1 is a replaceable shell that draws it.
- Terrain is a grid of 1,024 × 512 cells that changes during play, in chunks of 64 × 64 cells. Liquid is up to 5,000 particles.
- The display is 3440 × 1440. A view of the whole level is limited by its height: 1440 / 512 is about 2.8 pixels per cell. A walker's outline is then about 17 × 28 pixels. The HUD would make this smaller. No camera or zoom is specified yet, so 2.8 is an assumption.

The visual direction and all colour values are open. Nothing below depends on which direction is chosen, except where stated.

## Goals / Non-Goals

**Goals:**

- One source for each asset, readable in a diff.
- A change of colourway without redrawing.
- Faults found by a check, not by looking.

**Non-Goals:**

- A general asset tool. It serves this inventory only.
- Skeletal animation or tweening between frames.
- Support for a second engine. The output is plain PNG and JSON, which does not prevent one.

## Decisions

### Mixed art: vector sources, bitmap atlases, run-time terrain and liquid

This is a recommendation about form. It does not choose the look.

| Option | For | Against |
|---|---|---|
| Pixel art | Crisp and characterful at whole-number scales | 2.8 pixels per cell is not a whole number, so pixels would be uneven or the level would not fill the screen. Each outline weight or size means redrawing |
| Vector drawn live | Sharp at any zoom | Bevy has no built-in SVG drawing in the documentation consulted, so it would need another dependency in the shell. 100 animated walkers would be redrawn every frame |
| **Vector sources, built into bitmaps** | Any density from one source. Colourways and outline weights are data. Sources are text. Icons share the format of the Blackfyre icon pack | Small shapes can blur when reduced, so readability must be checked at real size |

If the boss chooses a pixel direction, revise this decision and `asset-sources` before task group 4. The records, metadata, colour roles and checks would stay.

### Source format: a strict subset of SVG

One SVG file per frame. Paths, basic shapes, groups, gradients and filters are allowed. Scripts, live text, embedded bitmaps and external references are refused. Fills and strokes use classes such as `fill-walker-body`, and gradients use `stop-` classes. No colour value appears in a source.

The tool turns a colourway into a small stylesheet and gives it to the SVG parser. `usvg` 0.51.0 supports this through `Options::style_sheet`, which was confirmed in its source. In an ordinary drawing program the classes have no colours, so the preview command is how an artist sees the result.

A sprite strip in one file was rejected because one changed frame would make the whole file differ.

### Folder layout

```text
assets/
  README.md                       rules for artists, short
  roles.toml                      every colour role, its token or its reason as an extension
  colourways/<name>.toml          one value per role, plus liquid opacity
  collision/<name>.toml           outlines in cells, written by hand
  sources/<group>/<name>.toml     record: origin, method, licence, pivot, timing, outline
  sources/<group>/<name>/00.svg   frames, numbered from 00
  build/                          generated, not committed
docs/assets.md                    generated from the records, committed
tools/assets/                     the tool, a separate Cargo workspace
```

`terrain.palette` and `liquid.palette` have a record, and their values are roles in the colourways. `terrain.edge` and `liquid.surface` are settings in their records. `hud.typeface` has a record and a font file under its recorded licence. These five have no SVG frame.

### Names

`group.name` as in the inventory, for example `walker.walk` and `icon.skill-dig`. Roles start with the thing that they colour, for example `walker-outline`, `terrain-solid-edge` and `liquid-surface`. Names describe the thing, not its look, so they survive a change of direction. Working-title names are avoided, because the title is not final.

### Scale and pivots

The drawing area uses 16 units per cell, so a walker's outline is 96 × 160 units. This gives whole numbers for quarter cells, which the checks use.

Two densities are built: 4 pixels per cell for the whole-level view and 8 for a closer view. The game takes the nearest density that is not smaller than the display scale and reduces it with smooth filtering. If the camera's scale is fixed later, build exactly that density instead, because an unscaled image is sharpest.

Walker frames share one drawing area of 12 × 14 cells, so that tools and limbs fit and no frame shifts. The tool trims empty borders in the atlas and adjusts the stored pivot.

### Output

```text
assets/build/
  atlas-<density>.json                   metadata, one per density
  atlas-<density>-<colourway>-<page>.png
  icons-<size>.json, icons-<size>-<colourway>-<page>.png
  terrain-<material>-<density>.png       greyscale, repeating
  liquid-kernel.png                      greyscale
  background-<name>-<colourway>.png      repeats horizontally, 4 pixels per cell
  runtime.json                           edge and surface settings, colours per colourway
```

Terrain, liquid and background images stay outside the atlas because they repeat or are sampled differently.

Output is not committed. It can be rebuilt with one command, and committed copies could go stale. The cost is one extra command after a checkout, and the game must name that command when the files are missing. The framework has no decision on this for game art.

Pages are packed by a short in-house routine that places frames in rows, sorted by height and then by identifier. The amount of art is small, so tight packing is not worth a dependency.

### What the game draws at run time

Terrain needs, per frame drawn:

| Input | From | Form |
|---|---|---|
| Material of each cell: empty, diggable, solid or bridge | simulation, read only | one byte per cell. Only changed chunks are uploaded |
| Three material textures | library | greyscale, 64 × 64 cells, repeating, placed by level position |
| Edge width and shade | library | `runtime.json`, in cells |
| Base, shade, highlight and edge colour per material | colourway | `runtime.json` |

The shader finds edges from neighbouring cells, so a new hole gets its edge at once and no tile variants are drawn.

Liquid needs:

| Input | From | Form |
|---|---|---|
| Position of each particle, blended between two ticks | simulation, read only | two numbers per particle |
| Radius and speed | simulation, read only | speed drives foam only |
| Particle disc | library | greyscale image |
| Merge threshold, surface line width, foam speed | library | `runtime.json` |
| Surface, body, depth and foam colours, and opacity | colourway | `runtime.json` |

The usual method draws the discs into an off-screen image and then colours everything above the threshold. Bevy's `Material2d` accepts textures, uniform values and storage buffers, which covers both tables. This was read in its current documentation and not tried. The spike draws plain discs and does not need any of this.

### Collision outlines belong to the simulation

Outlines are hand-written data in cells: a capsule for walkers and convex shapes for the crates and the catapult. The simulation includes them when it is compiled, so a change alters the build identity and old replays are refused, as `input-replay` requires. The tool only reads them, to compare the art and to draw them in previews.

Deriving outlines from the art was rejected. A small drawing change would alter physics, break replays and make colourways or directions behave differently.

Until `crates/sim` exists, the outline files copy sizes that the two existing changes state. `add-sandbox-level` must then take its sizes from these files or be checked against them, so that there is one definition. That is part of the revision named in the proposal.

### Colourways and the design system

`roles.toml` is the only link to the design system. Each role names its token or gives the reason for an extension. The values stay empty of any claim until the design system can be read. Expected extensions are liquid, terrain materials and walker colours, but the design system must be read before that is stated as fact. The library never writes to the design system.

The number of colourways is open. The format allows several, and the first direction needs at least one.

### Records and licences

Each record states `origin` (`original` or `reused`), `author` as "Tumblekin project" rather than a person's name, `method` (drawn by hand, written by an AI agent, or generated by a script) and `licence`. Because the project's licence is undecided, original assets say `project-decision-pending`. A reused file adds its path and hash. The Blackfyre icon pack has no commits yet, so a hash is the only fixed reference to its files.

### The tool

A Rust command-line program with three commands: `build`, `check` and `preview`. It has its own workspace, so that its dependencies never enter the game's tree and it does not wait for `add-sandbox-level`.

Direct dependencies, read on crates.io on 22 December 2026. All are older than 7 days:

| Crate | Version | Released | Why |
|---|---|---|---|
| `resvg` | 0.51.0 | 7 December 2026 | Correct SVG drawing needs deep expertise. Used without its text and bitmap features |
| `toml` | 1.2.3 | 25 November 2026 | Records and colourways |
| `serde` | 1.0.230 | 8 December 2026 | Reads and writes the data files |
| `serde_json` | 1.0.157 | 7 December 2026 | Metadata |
| `sha2` | 0.11.3 | 30 November 2026 | Hashes of reused sources |

This follows ADR 0044 (Accepted). The lockfile and release-age rules follow ADR 0061 (Proposed, adopted as a project choice). Tests run in one process against small sample files, which fits ADR 0031 (Accepted) and needs no tier under ADR 0077 (Accepted). The 3:1 and 4.5:1 limits are the WCAG AA values that ADR 0056 (Proposed) names as a baseline.

Python with a command-line converter was rejected, because it adds a second language and toolchain to a Rust project.

## Risks / Trade-offs

- [Small walkers are unreadable in a crowd whatever the style] → Draw four walker states first and let the boss judge the crowd preview before the rest is drawn.
- [The 15% silhouette limit is a guess] → Measure it on the first four states. If it rejects shapes that the boss can tell apart, or accepts ones that the boss cannot, propose a new limit and its evidence.
- [Smooth reduction blurs thin outlines] → Preview at 2.8 pixels per cell, not only at the built densities.
- [Art and collision sizes drift from the game] → One outline file per shape, compared by `check`.
- [The chosen direction needs effects that SVG cannot express] → The options page is drawn before any library art, so this shows early. Revise the design then.
- [An upgrade of the SVG library changes pixels] → Pin the version and compare the preview sheets when upgrading.
