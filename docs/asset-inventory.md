# Asset inventory

Status: 22 December 2026. This lists the assets that the physics spike scene and the first playable sandbox level need, and nothing else. No asset has been drawn for the library. The boss has settled the art form: pixel art with colour cycling. The visual direction is open until the boss chooses one.

## How to read it

- **Source** is where the need comes from. **S**: the spike's reference scene. **L**: the sandbox level's specifications. **B**: the boss's asset library request, as listed in the task for this inventory.
- **Kind** is how the asset reaches the screen:
  - *sprite*: drawn once and packed into an atlas;
  - *run-time input*: an index image, shape or palette range that a shader uses, because the simulation decides the picture;
  - *interface*: an icon, panel, cursor or typeface.
- **Frames** are proposals. The chosen direction can change them. A thing that moves only by colour cycling needs no extra frame.
- Every drawn asset is an indexed PNG that uses the one shared palette.
- The spike draws simple shapes and does not need any file from this list. **S** only means that the thing appears in its scene.

Sizes come from the two existing OpenSpec changes: 16 cells per metre, walkers of 6 × 10 cells, crates of 12 × 12 cells and liquid particles of radius 1 cell.

## Count

| Group | Assets | Frames |
|---|---:|---:|
| 1. Walkers | 12 | 49 |
| 2. Catapult | 3 | 3 |
| 3. Terrain | 5 | – |
| 4. Liquid | 3 | – |
| 5. Entrance and exit | 2 | 5 |
| 6. Loose bodies | 2 | 2 |
| 7. Skill icons | 3 | 3 |
| 8. Tool and control icons | 11 | 11 |
| 9. HUD | 8 | – |
| 10. Cursor and markers | 4 | 4 |
| 11. Background | 2 | 2 |
| 12. Effects | 1 | 4 |
| **Total** | **56** | |

A dash means that frames do not apply. One nine-part panel or one palette counts as one asset.

## What cycles

The options pages show these uses. The chosen direction decides which of them stay.

| Asset | What the moving colours show |
|---|---|
| `liquid.palette` | Flow and shimmer, with a faster range for foam |
| `portal.exit` | Light that runs through the frame: this is the way out |
| `catapult.base` | Tension lamps. The catapult's tension moves this range, not time |
| `portal.hatch` | Status light |
| `terrain.diggable` | Optional seams in the ground |
| `background.backdrop`, `background.distant` | Slow movement behind the play |

Walkers, crates, icons and text never cycle, so they stay readable.

## 1. Walkers

All are sprites. A walker is drawn facing right and mirrored for the other direction, so turning needs no asset.

| Asset | Shows | Frames | Source |
|---|---|---:|---|
| `walker.stand` | Standing still | 1 | S |
| `walker.walk` | Walking, and climbing steps of up to 4 cells | 8 | L, B |
| `walker.fall` | Falling upright under its own control | 2 | L, B |
| `walker.thrown` | Tumbling as a physics body. The simulation supplies the rotation | 2 | S, L, B |
| `walker.recover` | Lying after a throw, then getting up | 3 | S, L |
| `walker.dig` | Removing the ground below | 6 | L, B |
| `walker.bridge` | Laying one step | 6 | L, B |
| `walker.block` | Standing and turning others round | 2 | L, B |
| `walker.float` | Carried by liquid, head above it | 4 | L, B |
| `walker.drown` | Head under liquid | 4 | L, B |
| `walker.rescued` | Leaving through the exit | 6 | L, B |
| `walker.impact` | Death on a hard landing | 5 | L |

`stand`, `recover` and `impact` were not in the request's list of states. The specifications need them.

## 2. Catapult

All are sprites. The simulation supplies the arm's angle.

| Asset | Shows | Source |
|---|---|---|
| `catapult.base` | The fixed frame | S, L, B |
| `catapult.arm` | The moving arm that walkers stand on, drawn at angle zero | S, L, B |
| `catapult.hinge` | A cover over the arm's pivot, drawn in front of the arm | S, L, B |

The mechanism that drives the arm (spring, weight or motor) is not specified. A visible weight or spring would add one asset.

## 3. Terrain

All are run-time inputs. The terrain is a grid that changes during play, so it cannot be a set of fixed tiles.

| Asset | Use | Source |
|---|---|---|
| `terrain.diggable` | Repeating index image for ground that can be removed | S, L, B |
| `terrain.solid` | Repeating index image for ground that cannot be removed. It must differ in pattern, not only in colour | L, B |
| `terrain.bridge` | Repeating index image for bridge steps, which are terrain cells | L, B |
| `terrain.edge` | Edge settings: width and palette entries of the band where ground meets air | S, L, B |
| `terrain.palette` | Palette roles for the three materials and their edges | S, L, B |

## 4. Liquid

All are run-time inputs. The liquid is up to 5,000 moving particles.

| Asset | Use | Source |
|---|---|---|
| `liquid.kernel` | The soft disc added to a density image for each particle, so that neighbours merge into one surface | S, L, B |
| `liquid.surface` | Surface settings: merge threshold, surface line width and foam speed | S, L, B |
| `liquid.palette` | Palette entry for the surface line, and cycling ranges for body, depth and foam | S, L, B |

## 5. Entrance and exit

| Asset | Kind | Frames | Source |
|---|---|---:|---|
| `portal.hatch` | sprite | 1 | L, B |
| `portal.exit` | sprite | 4 | L, B |

## 6. Loose bodies

| Asset | Kind | Why it exists | Source |
|---|---|---|---|
| `body.crate-light` | sprite | A crate that floats | S, L, B |
| `body.crate-heavy` | sprite | A crate that sinks. It must differ in shape, so that the player can predict it | S, B |

The spike mixes crate densities. The sandbox specification says only "crates", so the second crate is needed only if the sandbox keeps both densities.

## 7. Skill icons

`icon.skill-dig`, `icon.skill-bridge` and `icon.skill-block`. Source: L, B.

## 8. Tool and control icons

| Assets | Source |
|---|---|
| `icon.tool-spawn`, `icon.tool-crate`, `icon.tool-pour`, `icon.tool-remove`, `icon.tool-fire` | L |
| `icon.time-pause`, `icon.time-resume`, `icon.time-step`, `icon.time-reset` | L |
| `icon.replay-save`, `icon.replay-open` | L |

Releasing a blocking walker is also in the specification, but which control does it is not. It would add one icon if it becomes a tool.

## 9. HUD

| Asset | Use | Source |
|---|---|---|
| `hud.strip` | The panel that holds the controls | L, B |
| `hud.slot` | One control's frame, in four states: idle, focused, selected and unavailable | L, B |
| `hud.count-active`, `hud.count-rescued`, `hud.count-lost` | Symbols beside the three counts | L |
| `hud.refused` | Shows that an action was refused | L |
| `hud.limit` | Shows that a population limit is reached | L |
| `hud.typeface` | Original pixel alphabet for digits, labels and messages | L |

## 10. Cursor and markers

| Asset | Use | Source |
|---|---|---|
| `cursor.pointer` | Default cursor | L, B |
| `cursor.assign` | Shown while a skill is selected | L, B |
| `cursor.place` | Shown while a tool is selected | L, B |
| `marker.walker` | Marks the walker that will receive the skill | L |

## 11. Background

`background.backdrop` (behind everything) and `background.distant` (one quiet layer in front of it). Source: L, B. Both must stay calmer than the walkers.

Directions D to G on the second options page also show scenery that tells a story, such as a cottage, a paddle steamer, a toy shelf or a giant skeleton. It is not counted here, because it depends on the direction. If the boss chooses one of them, its scenery is added to this list first.

## 12. Effects

`effect.fragment`: pieces of ground thrown up by digging, 4 frames. Source: B, as part of the dig state. The game draws them without simulating them.

## Reuse from the Blackfyre icon pack

The Blackfyre portrait icon pack was read on 22 December 2026 and not changed. Its 86 files in `glyphs/` stand for phone applications, many of them brand marks, so none fits. A few of the key symbols in `frame/legends/` match a control:

| Candidate | Possible use | Origin |
|---|---|---|
| `MEDIA-left.svg` (right-pointing triangle) | `icon.time-resume` | Outline of a font glyph |
| `DEVICE-right.svg` (circular arrow) | `icon.time-reset` | Outline of a font glyph |
| `WEATHER-right.svg` (drop) | `icon.tool-pour` | Drawn for the icon pack |

These are models at most. They are vector outlines on a 24 × 24 drawing area, so each would have to be redrawn as pixels. The icons on the options pages are original and use none of them. The first two come from JetBrains Mono, whose licence (SIL Open Font License 1.1) must be recorded before use. The icon pack states no licence for its own drawings.

`frame/frame.svg` is the icon pack's own frame and is not a source for the HUD.

## Out of scope

- **Sound and music.** None is listed, made or planned here.
- Level art for any level other than the sandbox, tribes or themes.
- Menus, title screen, logo and application icon.
- Assets for sand, glue, cement or a second liquid.
