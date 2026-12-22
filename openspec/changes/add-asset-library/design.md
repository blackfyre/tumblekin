# Design

## Context

See proposal.md for the motivation and `docs/asset-inventory.md` for the assets. The constraints come from `docs/technical-comparison.md` and the two existing changes:

- The simulation is a crate without an engine. Bevy 0.20.1 is a replaceable shell that draws it.
- Terrain is a grid of 1,024 × 512 cells that changes during play, in chunks of 64 × 64 cells. Liquid is up to 5,000 particles.
- The display is 3440 × 1440.

On 22 December 2026 the boss settled the art form, pixel art with colour cycling, and withdrew the design system as a guide for the game art. On the same day the boss accepted directions D to G as four level themes, chose D, Lantern Falls, as the first, accepted a scrolling camera, and decided that the first playable uses this art.

There are two options pages, in the working copy only: `tmp/design-options/tumblekin-look/` with A to C, and `tmp/design-options/tumblekin-look-2/` with D to G. The boss asked for the second set after seeing the first.

| Direction | Art pixels per cell | Screen pixels per art pixel | Internal picture | Palette entries | Of which cycle |
|---|---:|---:|---|---:|---:|
| A · Bench | 2 | 2 | 1720 × 720 | 102 | 66 |
| B · Scope | 1 | 3 | 1146 × 480 | 76 | 46 |
| C · Night lake | 1 | 4 | 860 × 360 | 222 | 184 |
| D · Lantern Falls | 2 | 2 | 1720 × 720 | 242 | 144 |
| E · Copper Coast | 1 | 4 | 860 × 360 | 167 | 122 |
| F · Toymaker's Bench | 2 | 2 | 1720 × 720 | 161 | 81 |
| G · Glow Deep | 2 | 2 | 1720 × 720 | 198 | 116 |

D to G use 4 screen pixels per cell. The screen then shows 84% of a level's width and, above the tool strip, 66% of its height, so the camera scrolls. `add-sandbox-level` specifies it.

The walkers of Toymaker's Bench are wind-up Shiba Inus. The boss chose them over the bears on 22 December 2026 and asked for better arm proportions: forelegs that are short and thick, of the same length in every state, with a cream paw. Later that day the boss made them the walkers of the whole game for now.

## Goals / Non-Goals

**Goals:**

- Movement from the palette: pixels keep their number while colours rotate.
- A change of colourway without redrawing.
- Faults found by a check, not by looking.
- A second theme needs new art and data, and no new code.

**Non-Goals:**

- A general asset tool. It serves this contract only.
- Art for the other three themes. Their walkers are drawn here, their worlds are not.
- Converting full-colour pictures to a palette.
- Support for a second engine. The output is plain PNG, JSON and bytes, which does not prevent one.

## Decisions

### A theme is a complete set behind one contract

`assets/contract.toml` lists the core assets with frame counts, timing, drawing areas in cells, pivots and outlines, the shared assets, the reserved palette numbers and the required cycle ranges. The contract also lists the walker states. Code reads names from the contract, never from a theme or a walker set. A theme adds its art scale, palette, colourways, sources, layer movement and scenery.

| | Shared by all themes | In every walker set | In every theme, with its own art | Only in one theme |
|---|---|---|---|---|
| Art | icons, count symbols, lettering, cursors, marker, liquid disc, debug art | 13 walker states | catapult, terrain, crates, hatch, exit, spout, background, tool strip | scenery |
| Data | contract, collision outlines, reserved numbers | walker colours for two lights, and whether the game uses the set | palette, colourways, surface settings | extra cycle ranges, dressing |

A level names materials, positions and contract assets. It never names scenery. Where scenery stands is written in the theme's **dressing** file for that level. Letting levels name scenery was rejected, because each level would then belong to one theme.

### Walker sets are separate from themes

The boss chose the Shibas for every world and wants the other characters ready for later. A set is a folder under `assets/walkers/`, with the same 13 states, frames and pivots as every other set. `used_by_game` marks the one that the game loads. The tool refuses a library in which that is not exactly one.

| Question | Choice | Rejected |
|---|---|---|
| Whose colours fill the walker entries? | The set's own, once for warm light and once for cool light. Each colourway of a theme names its light | Colours from each theme: every new set would have to be tuned in every theme, and every theme in every set |
| How does a set stay readable in a theme that does not exist yet? | The light role, which draws the rim, has at least 9:1 against the outline. For any colour behind them, one of the two then has at least 3:1, because 3 × 3 = 9 | Testing each pair of set and theme only: a new theme could break a finished set |
| How many entries? | The 12 that were already reserved, numbers 1 to 12. They lie outside every ramp and every cycle, so no finished picture changes | More entries: they would move the interface numbers in every file, or split the walker entries in two places |
| What fills them inside the theme's own files? | Stand-in colours from `shared/reference.toml`. No theme draws with them | The colours of the set in use: every PNG of every theme would go out of date when the boss picks another set |
| Which scale? | 2 art pixels per cell in every theme, as the tool strip | A second drawing of all 52 frames for a theme with scale 1 |

The last choice has a cost: in Copper Coast, which has scale 1, walkers have finer pixels than the scenery. The change that builds that theme must show this to the boss.

### A lost walker falls asleep

The boss approved the story's gentler loss on 22 December 2026. No walker is drawn flattened, broken or limp, in any set. A Shiba's key stands still from the moment it lies down.

- After a hard landing (`walker.impact`) it lands on its bottom, sits up, lets its ears sink, lies down and closes its eyes. That needs 15 ticks for each of the 5 frames, 75 in all, instead of 5. At 25 ticks in all it could not be read.
- In liquid, `walker.drown` now means "still in time": it paddles upwards. The new state `walker.lost-in-water` shows it curled up with one last bubble.
- `walker.impact` and `walker.recover` run in opposite directions, from high to low and from low to high, so that nobody expects a lost walker to get up.

The simulation removes the walker at once and counts it as lost. Only the picture stays, until its last frame ends. The fade at the end is the game's work, because an indexed picture has no half-transparent pixels. The symbol of that count is a crescent moon, because a cross says "dead" and not every set has a key.

### The catapult is more than its arm

The physics needs only the arm: 72 × 4 cells with two lips, turning by 0.85 radians about a hinge 8 cells above the ground. Drawn alone it looks like a low beam. The art therefore has five parts:

| Asset | Collides | Moves with |
|---|---|---|
| `catapult.base` | no | nothing. Its four lamps cycle with the tension |
| `catapult.winding` | no | `catapult-tension`: the counterweight rises, the winch turns |
| `catapult.arm` | yes, exactly its outline | `catapult-angle` |
| `catapult.sling` | no | `catapult-angle`: bucket and rope |
| `catapult.hinge` | no | nothing. It covers the pivot |

The arm and the sling have 18 frames, one for each 0.05 radians. The earlier plan turned one picture to the nearest 1/16 of a turn. That moves the arm's end by up to 14 cells from the walkers that stand on it, and turned pixel art looks ragged. With 18 frames the end is at most 2 cells away, and exact at rest.

The spike has no winding action. The art only needs a tension value from 0 to 1, which `add-sandbox-level` must supply.

### Palette budget

Each theme has up to 256 entries. Numbers 0 to 23 are reserved: transparent, 12 walker parts, 8 interface roles and 3 debug roles. Shared art uses only these, so one icon file works in every theme and takes the theme's colours. A complete theme leaves at least 40 entries free for later levels. Direction D used 242 on the options page, so its ramps are merged. Lantern Falls now uses 209 and leaves 47. `docs/palette-merge.png` shows the options page's scene with both palettes.

### Walkers are lit from above

Mirroring turns a walker round, so light from one side would jump to the other side when it turns. The options page did this: its walkers have a lighter edge on one side. Two drawings for each frame would avoid it, but would double 52 frames in each set. The choice is to keep mirroring and to light walkers from above only, in every set. The scene itself may still have its light on one side.

### Source format: indexed PNG with one palette for each theme

One PNG per frame, colour type 3, drawn at one image pixel per art pixel. All sources of a theme use the same palette numbers, so that one palette texture serves the whole picture. The PNG is the source. The first version of the art was painted by scripts, which are not part of the library, and no command of the library writes to a source. An agent may edit a source with a command of its own when the edit starts from the current file and changes only the named frames or areas. Painting a source again from an old script is not allowed, because a person may have repainted it. A person can open any file and repaint it. Number 0 is transparent and every other entry is opaque. The palette inside each PNG must equal the reference colourway. An artist therefore sees true colours, and a program that reorders the palette is caught.

A strip of frames in one file was rejected, because one changed frame would make the whole file differ. PNG changes cannot be read in a text diff. The preview sheet is the way to review them.

### Palette and cycle file

`palette.toml` lists the entries by role and the ranges that rotate. The range fields and their meaning follow `docs/authoring/indexed-palette.md` in the boss's `palette-wallpapers` project:

```toml
[[role]]
name = "liquid-deep"
first = 35
last = 42
purpose = "Deep water"

[[cycle]]
name = "liquid-deep"
first = 35
last = 42
step_ms = 180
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

`HeroColorCycle`, a component of the Blackfyre design system, was read as an example of the method: one index image, hard pixels, slow ranges and a still frame for reduced motion. Nothing is copied from it.

### Cycle clock

The shell owns a cycle clock that advances with display time. The simulation never reads it, and it is not part of a replay or a state hash. Driven ranges read simulation state and never write it. Pausing the simulation does not stop the clock, so water shimmers in a paused game. Turning cycling off, or a request for reduced motion, holds the clock at `still_ms`.

Counting simulation ticks instead was rejected. Cycling would stop in a paused game, and changing its speed would tempt someone to touch the tick.

### Drawing: an index texture and a palette texture

The game holds the atlas as an unsigned 8-bit index texture and the current palette as a texture of 256 × 1 colours. Each material reads the number with an exact texel fetch, looks up the colour, and discards number 0. Numbers are never filtered or blended, because the average of two numbers is an unrelated colour. Each time a range moves, only the palette is uploaded: 1,024 bytes.

The scene is drawn into a small image at the internal size and then enlarged by a whole number with nearest sampling. Bevy ships an example of this method, `pixel_grid_snap`. The rest was not tried in Bevy. It is a risk below.

A single index picture that is resolved once at the end was considered. It is closer to the options page, but needs an integer render target, which an ordinary Bevy 2D camera is not known to offer.

Bodies that turn freely, such as a thrown walker or a crate, are drawn at angles rounded to 1/16 of a turn, for display only. This keeps pixel clusters steady. The catapult has a frame for each angle instead.

### Liquid: from particles to pixels that cycle

1. Each particle adds a soft disc to a density image at the internal size. This image holds amounts, not palette numbers, so blending is correct here.
2. An art pixel above the threshold becomes liquid. Its number is `first + (phase mod length)` of one liquid range. Depth below the surface picks the range. A repeating phase pattern, `liquid.phase`, gives the phase for each level position. It holds long flat ripples.
3. The topmost liquid pixels below air take the static surface entry. A gap of up to 2 cells under ground is not air, because particles do not fill it. Liquid below ground or below a body has no surface of its own: it takes the surface of the liquid beside it in the same rows. An overhang inside a pool would otherwise show a bright line and shallow colours. The game must therefore know the surface for each column before it draws, as `surfaces` in `tools/assets/src/draw.rs` does. Pixels where the liquid is faster than the foam speed take the foam range.
4. The palette turns numbers into colours. Rotating it makes still water shimmer, and particle movement makes it flow.

Phase uses level position and never a particle's identity, so neighbouring pixels do not flicker when particles change places. Liquid is opaque. **Order of drawing**, from back to front: background layers, scenery behind the ground, hatch, exit, spout, the catapult's base and winding gear, ground, liquid, crates and the catapult's arm, sling and hinge, walkers, scenery in front.

### What the game draws at run time

| Input | From | Form |
|---|---|---|
| Material of each cell | simulation, read only | one byte per cell. Only changed chunks are uploaded |
| Material of each cell at the start of the level | simulation, once | one byte per cell. It separates grown edges from cut ones |
| Terrain patterns, detail and edges | library | index images, repeating, placed by level position |
| Distance from open air at the start | game, once | one byte per cell |
| Shade table | library | 256 bytes: for each number, the next darker number of its ramp |
| Particle position, radius and speed | simulation, read only | blended between two ticks |
| Particle disc | library | greyscale image |
| Threshold, foam speed, liquid ranges | library | `runtime.json` |

The shader finds edges from neighbouring cells, so a new hole gets its edge at once and no tile variants are drawn. For each art pixel it does the following:

1. Take the number from the material's pattern at the level position. For diggable ground, a detail pixel that is not transparent replaces it.
2. Darken it with the shade table, by one step for each stated distance from open air, with ordered dither between steps. The distance is measured once, when the level starts, and stored as one byte per cell. Digging does not change it, so distant ground keeps its shade. Measuring straight up instead was tried and rejected: it left upright bands of light and dark below tunnels and pillars.
3. If the pixel is within an edge strip's depth of air, take the number from the strip for that side. The top strip wins over the sides, and the sides win over the underside.
4. In air, grass above a surface and roots below an underside come from the same strips, which reach a few pixels past the ground. Elsewhere, air that was diggable ground at the start shows the ground pattern, darkened by a fixed number of steps, as a back wall.

An edge is grown when the ground cell and the air cell beside it both have the material that they had at the start of the level. Every other edge is cut. Masonry has both kinds too: its second four strips are the same stones without moss, for masonry that digging uncovers. Growing grass on every edge, as the options page did, was rejected, because a hole that a walker has just dug would be green at once.

**Repeats.** One pattern shows its repeat when a screen holds several copies. The diggable pattern covers 256 × 256 cells, and the detail covers a different distance, so the combination does not repeat within a level. Prominent things such as stones and finds are only in the detail.

### Flashing and reduced motion

A flash is a pair of opposing changes in relative luminance of at least 0.1, where the darker value is below 0.8. This is the WCAG definition. The limit is three flashes in any second for every entry, whatever its area, which is stricter than WCAG. The check evaluates the palette over time, so it needs no picture. On the options pages the highest measured value was 2.56 a second, with every range cycling at three times normal speed. In Lantern Falls the limit holds up to twice the normal speed, which the contract states as `max_cycle_speed`. The game must not offer faster cycling.

### Folder layout

```text
assets/
  README.md                         rules for artists, short
  contract.toml                     what every theme supplies, shared assets, reserved numbers
  collision/<name>.toml             outlines in cells, written by hand
  shared/reference.toml             colours of the reserved numbers, for editing shared art
  shared/<group>/<name>.toml        record
  shared/<group>/<name>/00.png      frames, numbered from 00
  themes/<theme>/theme.toml         scale, colourways, scenery, layers, surface settings
  themes/<theme>/palette.toml       roles, their purpose, and cycles
  themes/<theme>/colourways/<name>.toml
  themes/<theme>/dressing/<level>.toml
  themes/<theme>/sources/<group>/<name>.toml and <name>/00.png
  walkers/<set>/set.toml            title, and whether the game uses the set
  walkers/<set>/colours/<light>.toml
  walkers/<set>/sources/walker/<state>.toml and <state>/00.png
  proof/sandbox.toml                the scene that the previews draw
  build/                            generated, not committed
  preview/                          generated, not committed
docs/assets.md                      generated from the records, committed
tools/assets/                       the tool, a separate Cargo workspace
  palette/                          palette evaluation, no dependencies
```

`hud.typeface` and `hud.digits` are original pixel alphabets, so no font licence is involved. Each is one PNG with equal cells, because a hundred files of one letter each would be hard to repaint. The contract states the size of a cell and the order of the characters.

### Names

`group.name` as in the inventory, for example `walker.walk`. Roles start with the thing that they colour, for example `walker-outline` and `liquid-surface`. Names describe the thing, not its look, so they mean the same in every theme. Working-title names are avoided, because the title is not final.

### Scale and pivots

Each theme has one art scale: 1 or 2 art pixels per cell. Lantern Falls uses 2. The tool strip and shared art always use 2, so that icons and lettering stay fine in a theme with coarse pixels. A walker's collision outline is then 6 × 10 or 12 × 20 art pixels. The enlargement on screen is a setting of the game, not of the art.

Walker frames share one drawing area of 24 × 24 cells, so that tools and limbs fit and no frame shifts. The tool trims empty borders in the atlas and adjusts the stored pivot.

### Output

```text
assets/build/
  shared/atlas-<page>.png           index images, colour type 3
  shared/atlas.json                 frames, pivots and timing
  shared/liquid-kernel.png          greyscale
  walkers/<set>/atlas-<page>.png, atlas.json, set.json
  walkers/<set>/colours-<light>.png  12 × 1, for the numbers 1 to 12
  <theme>/atlas-<page>.png, atlas.json
  <theme>/palette-<colourway>.png   256 × 1, opaque except entry 0
  <theme>/cycles.json               ranges, and still_ms
  <theme>/shade.png                 256 × 1, the shade table
  <theme>/terrain-<name>.png        patterns and detail
  <theme>/terrain-edge-<name>-<side>.png   0 top, 1 underside, 2 left, 3 right. For solid, 4 to 7: the same, uncovered by play
  <theme>/liquid-phase.png          greyscale
  <theme>/background-<name>.png     layers
  <theme>/runtime.json              strip sizes in cells, depth, threshold, foam, layers and dressing
```

Output is not committed. It can be rebuilt with one command, and committed copies could go stale. The cost is one extra command after a checkout, and the game must name that command when the files are missing. The framework has no decision on this for game art.

Pages are packed by a short in-house routine that places frames in rows, sorted by height and then by identifier. The amount of art is small, so tight packing is not worth a dependency.

### What the frames of an asset are

The contract states `play` for each asset with several frames, and the metadata repeats it: `loop`, `once` (the last frame stays), `variants` (different drawings of one thing), `states` (one frame for each name in `states`) or `driven` (the frames follow the simulation value named in `value`). `tiles` says that an asset can be placed beside itself. The metadata also states the art scale of each asset, because the tool strip keeps 2 in a theme with scale 1.

### Background layers

Each layer is as large as a level at the theme's scale and does not repeat. `theme.toml` states how much of the camera's movement it follows, across and down. Both layers of Lantern Falls follow the same share downwards, because the island and the cliffs of the front layer stand in the lake of the back one.

### Collision outlines belong to the simulation

Outlines are hand-written data in cells: a capsule for walkers and one or more boxes for the crates and the catapult's arm. The simulation includes them when it is compiled, so a change alters the build identity and old replays are refused, as `input-replay` requires. The tool only reads them, to compare the art.

Deriving outlines from the art was rejected. A small drawing change would alter physics and break replays.

Until `crates/sim` exists, the outline files copy sizes that the two existing changes state. Neither change states the arm of the catapult, so its size, 72 × 4 cells with two lips of 2 × 3 cells and a hinge 8 cells above the ground, was read from the spike's branch on 22 December 2026. `add-sandbox-level` must then take its sizes from these files or be checked against them, so that there is one definition. A task there says so.

### Colour comes from the theme

A colourway is one palette. All colourways share roles, numbers and ranges, so swapping one is a single 1,024-byte upload. Lantern Falls has two: dusk and moonlight.

No outside colour system is prescribed. Ramps are built from key colours chosen by hand, with the hue shifting from shadow to light, and the steps between them blended in a perceptual colour space. The options page supplies the first key colours. This replaces an earlier plan that took every role from the Blackfyre design system.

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
- [Small walkers are unreadable in a crowd] → The boss judges the crowd preview. Each state can be repainted alone.
- [The 15% silhouette limit is loose] → The closest pair on the options page differed by 29% to 41%, depending on the direction. Measure the first four states, then propose a tighter limit with its evidence.
- [256 entries run out] → A complete theme must leave 40 free, and the check reports the number.
- [The contract fits Lantern Falls but not the next theme] → Toymaker's Bench has no grass and no sky, and Copper Coast has another art scale. Test the contract with a small sample theme at art scale 1 before any of them is drawn.
- [One new range can move every number of a theme] → Add new entries at the end. The tool refuses sources whose palette is out of date, instead of recolouring them silently.
- [Art and collision sizes drift from the game] → One outline file per shape, compared by `check`.
- [A drawing program reorders or merges palette entries] → The check compares each PNG's palette with the reference colourway.
