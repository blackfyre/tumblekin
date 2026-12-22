# Design

## Context

See proposal.md for the motivation and `docs/asset-inventory.md` for the assets. The constraints come from `docs/technical-comparison.md` and the two existing changes:

- The simulation is a crate without an engine. Bevy 0.20.1 is a replaceable shell that draws it.
- Terrain is a grid of 1,024 × 512 cells that changes during play, in chunks of 64 × 64 cells. Liquid is up to 5,000 particles.
- The display is 3440 × 1440.

The boss settled the art form on 22 December 2026: pixel art with colour cycling. The visual direction is open. The options page offers three, in the working copy at `tmp/design-options/tumblekin-look/`, which is not committed.

| Direction | Art pixels per cell | Screen pixels per art pixel | Internal picture | Level in view | Palette entries |
|---|---:|---:|---|---|---:|
| A · Bench | 2 | 2 | 1720 × 720 | 84% × 70% | 102 |
| B · Scope | 1 | 3 | 1146 × 480 | 100% × 94% | 76 |
| C · Night lake | 1 | 4 | 860 × 360 | 84% × 70% | 222 |

No camera is specified yet. At 4 screen pixels per cell the game must scroll. Whichever direction is chosen, the decisions below stay. Only the two scales, the ranges, the roles and the art change.

Design-system facts come from version `1797969088-d250`, read on 22 December 2026.

## Goals / Non-Goals

**Goals:**

- Movement from the palette: pixels keep their number while colours rotate.
- A change of colourway without redrawing.
- Faults found by a check, not by looking.

**Non-Goals:**

- A general asset tool. It serves this inventory only.
- Converting full-colour pictures to a palette.
- Support for a second engine. The output is plain PNG, JSON and bytes, which does not prevent one.

## Decisions

### Source format: indexed PNG with one shared palette

One PNG per frame, colour type 3, drawn at one image pixel per art pixel. All sources use the same palette numbers, so that one palette texture serves the whole picture. Number 0 is transparent and every other entry is opaque. The palette inside each PNG must equal the reference colourway. An artist therefore sees true colours, and a program that reorders the palette is caught.

A strip of frames in one file was rejected, because one changed frame would make the whole file differ. PNG changes cannot be read in a text diff. The preview sheet is the way to review them.

### Palette and cycle file

`palette.toml` lists the entries by role and the ranges that rotate. The range fields and their meaning follow `docs/authoring/indexed-palette.md` in the boss's `palette-wallpapers` project:

```toml
[[role]]
name = "liquid-deep"
first = 35
last = 46
extension = "The design system has no liquid colour"

[[cycle]]
name = "liquid-deep"
first = 35
last = 46
step_ms = 267
direction = "forward"      # or "reverse"
interpolation = "step"     # or "smooth"
clock = "display"          # or "value:catapult-tension"
```

`clock` is an addition for this game. A **driven range** takes its position from a value in the simulation, not from time: catapult tension fills its lamps. `still_ms`, at the top of the file, names the cycle time that is shown when cycling is off.

Walkers use only entries outside every range, so they hold still while the background moves.

### Reuse: copy the palette rule, do not depend on the wallpapers project

`palette-wallpapers` (MIT, read at commit `66e3a7a`) already evaluates cycles exactly: always from the original palette at time `t` in whole nanoseconds, never from the previous result.

| Option | Result |
|---|---|
| Depend on its `scene-core` | Rejected. It is version 0.0.0, unpublished and in another repository. It also brings file-system and image-decoding dependencies for wallpapers |
| Depend on its renderer | Rejected. It draws whole wallpapers with `wgpu` 28, and Bevy 0.20.1 needs `wgpu` 30 |
| **Follow its format and copy its evaluation rule** | Chosen. The code needed is about 120 lines, which fits ADR 0044 (Accepted). The copy keeps the MIT notice and names the commit |
| Follow its format only | Possible, but it would mean writing and testing the same rule again |

`HeroColorCycle` in the design system supplies the method, not the picture: one index image, hard pixels, slow ranges and a still frame for reduced motion. Its image is not copied.

### Cycle clock

The shell owns a cycle clock that advances with display time. The simulation never reads it, and it is not part of a replay or a state hash. Driven ranges read simulation state and never write it. Pausing the simulation does not stop the clock, so water shimmers in a paused game. Turning cycling off, or a request for reduced motion, holds the clock at `still_ms`.

Counting simulation ticks instead was rejected. Cycling would stop in a paused game, and changing its speed would tempt someone to touch the tick.

### Drawing: an index texture and a palette texture

The game holds the atlas as an unsigned 8-bit index texture and the current palette as a texture of 256 × 1 colours. Each material reads the number with an exact texel fetch, looks up the colour, and discards number 0. Numbers are never filtered or blended, because the average of two numbers is an unrelated colour. Each time a range moves, only the palette is uploaded: 1,024 bytes.

The scene is drawn into a small image at the internal size and then enlarged by a whole number with nearest sampling. Bevy ships an example of this method, `pixel_grid_snap`. The rest was not tried in Bevy. It is a risk below.

A single index picture that is resolved once at the end was considered. It is closer to the options page, but needs an integer render target, which an ordinary Bevy 2D camera is not known to offer.

Things that turn, such as a thrown walker and the catapult's arm, are drawn at angles rounded to 1/16 of a turn, for display only. This keeps pixel clusters steady.

### Liquid: from particles to pixels that cycle

1. Each particle adds a soft disc to a density image at the internal size. This image holds amounts, not palette numbers, so blending is correct here.
2. An art pixel above the threshold becomes liquid. Its number is `first + (phase mod length)` of one liquid range. Depth below the surface picks the range. Depth and level position give the phase.
3. The topmost liquid pixels take the static surface entry. Pixels where the liquid is faster than the foam speed take the foam range.
4. The palette turns numbers into colours. Rotating it makes still water shimmer, and particle movement makes it flow.

Phase uses level position and never a particle's identity, so neighbouring pixels do not flicker when particles change places. Liquid is opaque and walkers are drawn in front of it.

### What the game draws at run time

| Input | From | Form |
|---|---|---|
| Material of each cell | simulation, read only | one byte per cell. Only changed chunks are uploaded |
| Terrain patterns | library | index images of 64 × 64 cells, repeating, placed by level position |
| Edge width and entries | library | `runtime.json` |
| Particle position, radius and speed | simulation, read only | blended between two ticks |
| Particle disc | library | greyscale image |
| Threshold, foam speed, liquid ranges | library | `runtime.json` |

The shader finds edges from neighbouring cells, so a new hole gets its edge at once and no tile variants are drawn. Edge entries can lie in a range.

### Flashing and reduced motion

A flash is a pair of opposing changes in relative luminance of at least 0.1, where the darker value is below 0.8. This is the WCAG definition. The limit is three flashes in any second for every entry, whatever its area, which is stricter than WCAG. The check evaluates the palette over time, so it needs no picture. On the options page the highest measured value was 2.25 a second, with every range cycling at three times normal speed.

### Folder layout

```text
assets/
  README.md                       rules for artists, short
  palette.toml                    roles, their token or reason, and cycles
  colourways/<name>.toml          one colour per entry
  collision/<name>.toml           outlines in cells, written by hand
  sources/<group>/<name>.toml     record: origin, method, licence, pivot, timing, outline
  sources/<group>/<name>/00.png   frames, numbered from 00
  build/                          generated, not committed
docs/assets.md                    generated from the records, committed
tools/assets/                     the tool, a separate Cargo workspace
  palette/                        palette evaluation, no dependencies
```

`terrain.palette` and `liquid.palette` have a record, and their values are roles in `palette.toml`. `terrain.edge` and `liquid.surface` are settings in their records. These four have no frame. `hud.typeface` is an original pixel alphabet drawn as frames, so no font licence is involved.

### Names

`group.name` as in the inventory, for example `walker.walk`. Roles start with the thing that they colour, for example `walker-outline` and `liquid-surface`. Names describe the thing, not its look, so they survive a change of direction. Working-title names are avoided, because the title is not final.

### Scale and pivots

The library has one art scale: 1 or 2 art pixels per cell, set by the chosen direction. A walker's collision outline is then 6 × 10 or 12 × 20 art pixels. The enlargement on screen is a setting of the game, not of the art.

Walker frames share one drawing area of 16 × 16 cells, so that tools and limbs fit and no frame shifts. The tool trims empty borders in the atlas and adjusts the stored pivot.

### Output

```text
assets/build/
  atlas-<page>.png              index images, colour type 3
  atlas.json                    frames, pivots and timing
  palette-<colourway>.png       256 × 1, opaque except entry 0
  cycles.json                   ranges, and still_ms
  terrain-<material>.png        index image, repeating
  background-<name>.png         index image, repeating horizontally
  liquid-kernel.png             greyscale
  runtime.json                  edge, threshold, foam and range settings
```

Output is not committed. It can be rebuilt with one command, and committed copies could go stale. The cost is one extra command after a checkout, and the game must name that command when the files are missing. The framework has no decision on this for game art.

Pages are packed by a short in-house routine that places frames in rows, sorted by height and then by identifier. The amount of art is small, so tight packing is not worth a dependency.

### Collision outlines belong to the simulation

Outlines are hand-written data in cells: a capsule for walkers and convex shapes for the crates and the catapult. The simulation includes them when it is compiled, so a change alters the build identity and old replays are refused, as `input-replay` requires. The tool only reads them, to compare the art and to draw them in previews.

Deriving outlines from the art was rejected. A small drawing change would alter physics and break replays.

Until `crates/sim` exists, the outline files copy sizes that the two existing changes state. `add-sandbox-level` must then take its sizes from these files or be checked against them, so that there is one definition. That is part of the revision named in the proposal.

### Colourways and the design system

A colourway is one palette. All colourways share roles, numbers and ranges, so swapping one is a single 1,024-byte upload. The options page offers the system's four themes: Paper, Dark, Normandy and Samurai.

| Used for | From the design system |
|---|---|
| Walkers, outlines, HUD, crates | `bf-ink`, `bf-paper` and their neighbours in each theme |
| Accent: exit, catapult arm, selected control | `bf-accent` family |
| Liquid base colour | `bf-info`, `bf-ok` or `bf-ink-subtle`, depending on the direction |

Proposed extensions, for this game only:

| Extension | Why the system does not cover it |
|---|---|
| `tk-liquid-*`, `tk-foam`, `tk-surface` | It has no liquid colour. They are mixed from the liquid base colour |
| `tk-*-cycle` | It names cycle times per component and has no general set |
| `tk-dither` | It has no rule for ordered dither. Needed for direction C |
| Mixtures of two tokens for ground and ramps | A ramp needs steps between two tokens |

Normandy and Samurai have no `bf-info` of their own, so the options page uses Paper's value there. The library never writes to the design system. `tk-` is a prefix for these notes. Role names in the library carry no prefix.

### Records and licences

Each record states `origin` (`original` or `reused`), `author` as "Tumblekin project" rather than a person's name, `method` (drawn by hand, written by an AI agent, or generated by a script) and `licence`. Because the project's licence is undecided, original assets say `project-decision-pending`. A reused file adds its path and hash. Art from the Blackfyre icon pack would have to be redrawn as pixels. The record then names the source file as the model.

### The tool

A Rust command-line program with three commands: `build`, `check` and `preview`. It has its own workspace, so that its dependencies never enter the game's tree and it does not wait for `add-sandbox-level`. The preview resolves palettes on the processor, with the same palette crate that the game may use.

Direct dependencies, read on crates.io on 22 December 2026. All are older than 7 days:

| Crate | Version | Released | Why |
|---|---|---|---|
| `png` | 0.18.1 | 14 February 2026 | Reads and writes indexed PNG without changing palette order. The compression is not worth writing in-house |
| `toml` | 1.2.3 | 25 November 2026 | Records, palette and colourways |
| `serde` | 1.0.230 | 8 December 2026 | Reads and writes the data files |
| `serde_json` | 1.0.157 | 7 December 2026 | Metadata |
| `sha2` | 0.11.3 | 30 November 2026 | Hashes of reused sources |

This follows ADR 0044 (Accepted). The lockfile and release-age rules follow ADR 0061 (Proposed, adopted as a project choice). Tests run in one process against small sample files, which fits ADR 0031 (Accepted) and needs no tier under ADR 0077 (Accepted). The 3:1 and 4.5:1 limits are the WCAG AA values that ADR 0056 (Proposed) names as a baseline.

Python with an image library was rejected, because it adds a second language and toolchain to a Rust project.

## Risks / Trade-offs

- [Index and palette materials were not tried in Bevy 0.20.1] → The first task of the change that loads the library must draw one sprite, one terrain chunk and the liquid this way on the boss's machine, before anything depends on it.
- [Small walkers are unreadable in a crowd whatever the style] → Draw four walker states first and let the boss judge the crowd preview before the rest is drawn.
- [The 15% silhouette limit is loose] → The closest pair on the options page differed by 29% to 35%. Measure the first four states, then propose a tighter limit with its evidence.
- [256 entries run out] → Direction C already uses 222. The check reports the number left. Shorter ramps free entries.
- [A shared palette means that one new range can move every number] → Leave gaps between groups. The tool refuses sources whose palette is out of date, instead of recolouring them silently.
- [Art and collision sizes drift from the game] → One outline file per shape, compared by `check`.
- [A drawing program reorders or merges palette entries] → The check compares each PNG's palette with the reference colourway.
