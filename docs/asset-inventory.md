# Asset inventory

Status: 22 December 2026. This lists every drawn asset that the first playable sandbox level needs in its first theme, Lantern Falls, and what each later theme must supply. The boss accepted four level themes, chose Lantern Falls as the first, and chose the wind-up Shiba Inu as the walker in every theme for now.

`assets/contract.toml` and `assets/themes/lantern-falls/theme.toml` hold the same lists for the tool. Its `check` command compares them with this document in both directions.

## How to read it

- **Shared** assets are drawn once and used by every theme.
- **Core** assets are drawn once for each theme, with the same identifiers, frame counts, sizes and pivots.
- **Walker** assets are drawn once for each walker set. A set works in every theme.
- **Scenery** belongs to one theme. No rule and no level data depends on it.
- An asset is a drawn file or a set of frames. Palettes, cycle ranges, collision outlines, surface settings and level dressing are data and are not counted.
- A thing that moves only by colour cycling needs no extra frame.

Sizes come from the existing OpenSpec changes: 16 cells per metre, walkers of 6 × 10 cells, crates of 12 × 12 cells and liquid particles of radius 1 cell.

## Count

| Set | Assets |
|---|---:|
| Shared by all themes | 36 |
| Walkers, for each walker set. `walker.tunnel` may be missing until the boss has judged it | 18 |
| Core, for each theme | 28 |
| Core that a theme may leave out | 1 |
| Scenery of Lantern Falls, without its story props | 15 |
| **First playable: shared, one walker set, core and scenery** | **98** |
| Story props of Lantern Falls. The sandbox uses only the ribbon, on its catapult | 5 |

| Theme | Core | Scenery | Total for the theme |
|---|---:|---:|---:|
| Lantern Falls, with the optional layer | 29 | 20 | 49 |
| Copper Coast | 28 | 3 | 31 |
| Toymaker's Bench | 28 | 7 | 35 |
| Glow Deep | 28 | 6 | 34 |

| Walker set | Assets | Used by the game |
|---|---:|---|
| Wind-up Shibas (`shiba`) | 18 | yes |
| Hooded travellers (`travellers`) | 17 | not yet |
| Horned hoppers (`hoppers`) | 17 | not yet |
| Glow newts (`newts`) | 17 | not yet |

With the 36 shared assets, all four themes and all four walker sets together have 254. The scenery of the last three themes is what the options page shows. Each theme's own OpenSpec change can revise it.

The earlier inventory counted 56 assets for one direction. It also counted four palettes and settings, which are now data, and it did not count scenery, edges, large digits or debug art.

## Shared assets

Shared art uses only the palette numbers that mean the same in every theme.

| Assets | Use |
|---|---|
| `icon.skill-dig`, `icon.skill-bridge`, `icon.skill-block` | The first three skills |
| `icon.skill-swim` | The skill Swim |
| `icon.skill-soft-landing` | The skill Soft landing: a small Shiba below a wide canopy |
| `icon.skill-tunnel` | The skill Tunnel: a small Shiba in a level hole that scrapes at the ground ahead |
| `icon.tool-spawn`, `icon.tool-crate`, `icon.tool-pour`, `icon.tool-remove`, `icon.tool-fire` | The sandbox tools |
| `icon.tool-clear` | Clear all: a crescent moon and a Z, as everybody falls asleep |
| `icon.time-pause`, `icon.time-resume`, `icon.time-step`, `icon.time-reset` | Time controls |
| `icon.replay-save`, `icon.replay-open` | Replays |
| `icon.game-menu` | Opens the menu |
| `hud.count-active`, `hud.count-rescued`, `hud.count-lost` | Symbols beside the three counts |
| `hud.refused`, `hud.limit` | An action was refused, or a population limit is reached |
| `hud.typeface` | Original pixel alphabet for labels and messages |
| `hud.digits` | Large digits for the counts |
| `hud.supply-digits` | Bold digits for what is left of a skill or a tool |
| `cursor.pointer`, `cursor.assign`, `cursor.place` | Default cursor, a skill is selected, a tool is selected |
| `marker.walker` | Marks the walker that will receive the skill |
| `marker.swim` | The sign for Swim at a walker that has learnt it: two waves |
| `marker.soft-landing` | The sign for Soft landing at a walker that has learnt it: a canopy with two cords |
| `marker.tunnel` | The sign at a walker that has accepted Tunnel and still walks up to the ground: an arrow into a wall |
| `liquid.kernel` | The soft disc that merges particles into one surface |
| `debug.missing` | Stands in for a frame that cannot be found |

Releasing a blocking walker is in the specification, but which control does it is not. It would add one icon if it becomes a tool.

## Walkers

Each walker set draws these. A walker is drawn facing right and mirrored for the other direction, so turning needs no asset.

| Asset | Shows | Frames |
|---|---|---:|
| `walker.stand` | Standing still | 1 |
| `walker.walk` | Walking, and climbing steps of up to 4 cells | 8 |
| `walker.fall` | Falling upright under its own control. Paws, ears and scarf of a Shiba stream upwards | 2 |
| `walker.soft-landing` | Sinking slowly and upright below its open aid. The Shibas hold up their scarf (decision 156), the hoppers a striped beach cloth, the newts a bell-flower and the travellers their cloak | 2 |
| `walker.thrown` | Tumbling as a physics body. The simulation supplies the rotation | 2 |
| `walker.recover` | Lying after a throw, then getting up. A Shiba lies dazed with stars above its head, gets on all fours, then on two legs | 3 |
| `walker.dig` | Removing the ground below. The Shibas dig with a spade | 6 |
| `walker.tunnel` | Removing the ground ahead, leaning forward. The Shibas scrape with both front paws in turn, and earth flies back. A proposal: the other sets show `walker.dig` until the boss has judged it | 6 |
| `walker.bridge` | Laying one step. The Shibas put a plank down and hit it with a mallet | 6 |
| `walker.block` | Standing and turning others round. The Shibas face the player with both arms out, and hold nothing | 2 |
| `walker.float` | Carried by liquid, head above it, arms resting on the surface. A Shiba treads water: its ears are up, and its body shows darker under the surface | 4 |
| `walker.swim` | Swimming with its head up, lying along the surface | 6 |
| `walker.tired` | The last 3 seconds afloat for a walker that cannot swim: slumped, with its head sunk to one side, eyes nearly closed and arms hanging under the surface, and a drop beside its head. A Shiba lies lower than when it floats, its ears hang, and its head dips with full cheeks | 4 |
| `walker.climb` | Climbing a wall ahead of it, and pulling itself out of liquid | 4 |
| `walker.drown` | Head under liquid for 40 ticks or longer, still in time: paddling upwards. Until then the picture of floating, swimming or tiring stays | 4 |
| `walker.lost-in-water` | Lost in liquid: eyes closed, with one last bubble. A Shiba stops paddling, folds its paws and sinks slowly. The other sets curl up | 3 |
| `walker.rescued` | Leaving through the exit | 6 |
| `walker.impact` | Lost on a hard landing: sits, lies down and falls asleep | 5 |

18 assets, 74 frames.

## Core assets of a theme

| Assets | Use | Frames |
|---|---|---:|
| `catapult.base` | The frame on its four red wheels with the crossbar, and four lanterns on the rear strut that light with the tension | 1 |
| `catapult.winding` | The winding key, the gear and the latch, from rest to fully wound | 9 |
| `catapult.arm` | The arm that walkers stand on, exactly as it collides, from level to fully raised | 24 |
| `catapult.sling` | The carved bowl of the bucket and the rope that move with the arm. They do not collide | 24 |
| `catapult.arm-open` | The level arm without its outer lip, exactly as it collides while the bucket is open. Two more frames for the first steps upwards, because water can lift it a little | 3 |
| `catapult.side` | The outer side of the open bucket, folded down on the bank. It does not collide | 1 |
| `catapult.hinge` | The end of the rope bundle, over the pivot | 1 |
| `terrain.diggable` | Repeating pattern of ground that can be removed | 1 |
| `terrain.detail` | Stones, roots and finds over that pattern. It repeats at a different distance, which hides the repeat | 1 |
| `terrain.solid` | Repeating pattern of ground that cannot be removed. It must differ in pattern, not only in colour | 1 |
| `terrain.bridge` | Repeating pattern of bridge steps | 1 |
| `terrain.edge-grown` | Edges of diggable ground that were there when the level started: top, underside, left and right | 4 |
| `terrain.edge-cut` | Edges of diggable ground that play has made: top, underside, left and right | 4 |
| `terrain.edge-solid` | Edges of ground that cannot be removed: top, underside, left and right, first as they were when the level started and then as play uncovers them, without moss | 8 |
| `portal.hatch`, `portal.exit` | Where walkers enter and leave | 1 each |
| `liquid.spout` | Where liquid enters the level | 1 |
| `body.crate-light`, `body.crate-heavy` | A crate that floats and one that sinks. They differ in shape | 1 each |
| `hud.strip`, `hud.counter` | The board of the tool strip, and the card of the three counts | 1 each |
| `hud.tag`, `hud.block`, `hud.plate` | The grounds of a skill, of a tool, and of a control for time or the menu, each with a shape of its own and in four states (idle, focused, selected, unavailable) | 4 each |
| `background.backdrop`, `background.distant` | Behind everything, and one quieter layer in front of it | 1 each |
| `background.near` | Optional: near plants between the other layers and the level, in Lantern Falls dark bushes and reeds. It moves faster than they do when the player scrolls, and never by itself | 1 |
| `liquid.phase` | Repeating greyscale pattern that says where each liquid pixel stands in its range, so ripples lie flat | 1 |
| `effect.fragment` | Pieces of ground thrown up by digging. The game draws them without simulating them | 4 |

28 assets that every theme needs, and 1 that it may leave out.

## Scenery

Scenery is placed by the theme's own dressing file for a level. A level without one is complete and playable.

| Theme | Scenery | In the background |
|---|---|---|
| Lantern Falls | `scenery.tree`, `scenery.branch`, `scenery.canopy`, `scenery.cottage`, `scenery.lantern-hanging`, `scenery.lantern-post`, `scenery.signpost`, `scenery.fence`, `scenery.reeds`, `scenery.fern`, `scenery.flowers`, `scenery.mushrooms`, `scenery.boulder`, `scenery.jetty`, `scenery.boat`, and the story props `scenery.cottage-shadow`, `scenery.mug`, `scenery.lantern-post-ribbon`, `scenery.ribbon`, `scenery.work-bag` | Sky, sun or moon, clouds, stars, hills, lake, island tower, shore lamps, cliff village with one fall, bushes and reeds |
| Copper Coast | Palm, signpost, fence | Mountains, striped hills, sun, sea, paddle steamer |
| Toymaker's Bench | Toy shelf, clock, tools, fairy lights, lamp, stove, reels | Panelling, window with snow, curtains |
| Glow Deep | Fungus, crystal, skeleton, stalactite, glow-worm threads, fossil | Pillars and caves, lava falls |

`scenery.cottage-shadow` repeats `scenery.cottage` outside the glass of the round window, and `scenery.lantern-post-ribbon` repeats `scenery.lantern-post` outside the ribbon. Whoever repaints one repaints the other, and `check` compares them.

The balloon and castle, the music box and doll's house, and the bell-flower and crystal portal are the hatches and exits of the last three themes. The taps and the horn are their spouts.

## What cycles

| Asset | What the moving colours show |
|---|---|
| Liquid | Flow and shimmer, with a faster range for foam |
| `portal.exit` | Light that runs through the frame: this is the way out |
| `catapult.base`, `catapult.winding` | Tension lamps. The catapult's tension moves this range, not time |
| `portal.hatch`, lanterns, windows | A slow glow |
| Backgrounds | Falls, lake, clouds, stars and mist in Lantern Falls |

Walkers, crates, icons and text never cycle, so they stay readable.

## Reuse from the Blackfyre icon pack

Nothing was reused. The icon pack was read on 22 December 2026 and not changed. Its drawings are vector outlines of brand marks and keyboard symbols, so none fits as pixel art. The icons in the library are original.

## Out of scope

- **Sound and music.** None is listed, made or planned here.
- Level art for any level other than the sandbox.
- Menus, title screen, logo and application icon.
- Assets for sand, glue, cement or a second liquid.
