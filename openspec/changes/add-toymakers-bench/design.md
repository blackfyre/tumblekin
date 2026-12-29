# Design

## Context

One concept picture guides this world. It was made with an image generator, is kept outside the repository, and is not on the game's pixels or palette. It has no moving colours and shows one view without cut ground. `docs/story/toymakers-bench.md` holds the story.

Sizes and brightness below were measured by hand in the picture, so they are rough.

## Goals / Non-Goals

**Goals:** a complete theme that looks like the picture, in which Shibas, path and exit are as clear as in Lantern Falls.

**Non-Goals:** a level, a rule, more moving things than Lantern Falls has.

## Decisions

### Where the picture gives way

| In the picture | In the game | Why |
|---|---|---|
| A strip of cloth about 12 cells deep above wooden drawers, by hand | Cloth fills all ground that can be removed. Drawers are not shown inside the level | Digging needs depth. How deep it is comes from the level, not from the picture |
| The trough stands on the path and blocks it | The pool lies in the ground, with its rim level with the path | A trough on the path is a wall, and a walker climbs only 4 cells |
| The lace hangs in front of the wood | The lace is the walkable edge on top | An edge half-way down would look like a second path |
| The hand lies across the end of the path | It lies behind the walkers, beyond the exit | Scenery has no collision and must not look like an obstacle |
| The doll's house is about 47 cells high, by hand | It fits 52 × 40 cells | The contract gives every theme the same sizes |
| Five cushions stand close together, like goods for sale | A long gap on the shelf, with a row of small, empty cushions | `docs/story/toymakers-bench.md`: here the Shibas should have been all night |
| The shelf looks like a ledge | It stays dark and far behind | Nothing in the background may look like ground |
| The cloth is loud: about 0.17, by hand | At most 0.075 | "Quiet ground". The patches differ in hue and less in light |
| The throw, the machine and the strip | As `rebuild-catapult` and `repaint-quiet-valley` settle them | One machine and one strip in all worlds |

### Scale and palette

The theme uses 2 art pixels for each cell, like Lantern Falls, because the picture is as fine as that of Lantern Falls. It has a palette of its own with at most 216 entries, reserved numbers included, and the common ranges for liquid, exit, lamp and tension.

### Brightness

"Order of lightness" asks for a walkable edge 15 lighter than the ground. The picture has far more. The rule that walkers are lighter than the edge holds only in Lantern Falls: here the edge is lighter than the Shibas. "Contrast" and "Back row stands out" hold in every theme and are measured for the first time with this palette.

### Shapes that are shared

The catapult's 59 frames and the strip's 14 have the same shapes as in Lantern Falls. They start as copies of its files with this theme's palette numbers, made by a command, and only then get their own details. That is our own art, so "Permitted origins" allows it, and each record names the source. The machine looks as in Lantern Falls here.

### Seeing the world in the game

`--theme toymakers-bench` from `add-copper-coast` shows the practice level in this theme. If the boss builds this world first, that requirement moves here.

### Order of the work

| Round | What the boss sees |
|---|---|
| 1 Trial | One view with real colours, a piece of real ground, 100 Shibas, and what the picture got wrong |
| 2 Play | Ground, water, crates, way in and out, catapult and strip in the practice level |
| 3 Background and props | The whole world while scrolling |
| 4 Second colourway | Winter morning |

## Risks / Trade-offs

- **The patchwork may lose its charm** when its patches are as calm as the rule asks. The first round shows it, and if it fails the boss sees both.
- **A sleeping hand may look like an accident.** It must be relaxed, beside the warm mug.
- **The stove must never look like a danger.** Its door is closed.
- **Nobody plays here yet.** Without levels this world is seen only with the start option.
- **Build time.** `asset-build` allows 10 seconds for the complete library. Each world adds about as much as Lantern Falls has, so task 5.1 measures it.
- **Size of a release.** A finished theme is packed into it. Task 5.1 records how much it adds.
