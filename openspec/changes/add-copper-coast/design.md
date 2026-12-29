# Design

## Context

One concept picture guides this world. It was made with an image generator, is kept outside the repository, and is not on the game's pixels or palette. It has no moving colours and shows one view without cut ground. `docs/story/copper-coast.md` holds the story.

Sizes and brightness below were measured by hand in the picture, so they are rough.

## Goals / Non-Goals

**Goals:** a complete theme that looks like the picture, in which Shibas, path and exit are as clear as in Lantern Falls.

**Non-Goals:** a level, a rule, more moving things than Lantern Falls has.

## Decisions

### Where the picture gives way

| In the picture | In the game | Why |
|---|---|---|
| The toymaker stands in the window with a face | A shadow with coat, bag and spectacles | `docs/story/copper-coast.md` and `story.md` |
| The mug stands on a small table | On the arm of the deckchair | `docs/story/copper-coast.md` says so, and the chair and mug stay one prop |
| The castle is about 90 cells high and the balloon about 50, measured by hand against a Shiba of 10 | The gate fits 52 × 40 cells and the balloon 44 × 40 | The contract gives every theme the same sizes. The tower is separate scenery behind the gate |
| The rock is loud: a spread of brightness of about 0.17, by hand | At most 0.075 | "Quiet ground". The stones differ in hue and less in light |
| White clouds and a white steamer are as bright as anything in front | They stay behind | "Background stays behind". Their outlines are softer and they have less contrast than walkers and devices |
| Sunset in purple and pink | As in the picture | The first picture had a blue sky. The newer set wins |
| The throw, the machine and the strip | As `rebuild-catapult` and `repaint-quiet-valley` settle them | One machine and one strip in all worlds |

### Scale and palette

The theme uses 2 art pixels for each cell, like Lantern Falls, because the picture is as fine as that of Lantern Falls. The first picture of this world had 1. That coarser look is given up with it. It has a palette of its own with at most 216 entries, reserved numbers included, and the common ranges for liquid, exit, lamp and tension.

### Brightness

"Order of lightness" asks for a walkable edge 15 lighter than the ground. The picture has far more. The rule that walkers are lighter than the edge holds only in Lantern Falls: here the edge is lighter than the Shibas. "Contrast" and "Back row stands out" hold in every theme and are measured for the first time with this palette.

### Shapes that are shared

The catapult's 59 frames and the strip's 14 have the same shapes as in Lantern Falls. They start as copies of its files with this theme's palette numbers, made by a command, and only then get their own details. That is our own art, so "Permitted origins" allows it, and each record names the source. The machine's wheels and frame are red and blue here.

### A start option for a theme

`--theme copper-coast` shows the practice level in that theme. Without it, the game shows Lantern Falls as today. An unknown name is refused like an unknown level. The menu does not offer it, because it is a tool for judging. This belongs to the world that is built first. If the boss chooses another order, the requirement moves to that change.

A theme without music has nothing to play, so only effects sound. Task 1.3 proves that such a theme loads. A piece for each world would be work for the sound designer, and nobody has asked for it.

### Order of the work

| Round | What the boss sees |
|---|---|
| 1 Trial | One view with real colours, a piece of real ground, 100 Shibas, and what the picture got wrong |
| 2 Play | Ground, water, crates, way in and out, catapult and strip in the practice level |
| 3 Background and props | The whole world while scrolling |
| 4 Second colourway | Neon night |

## Risks / Trade-offs

- **The gate and the lit window can be confused.** Both glow. The window does not move and is at most half as bright as the exit, as in the cottage of Lantern Falls.
- **Orange Shibas on orange rock.** In a dug tunnel they stand before the darker back wall. The first round shows this case.
- **Nobody plays here yet.** Without levels this world is seen only with the start option.
- **Build time.** `asset-build` allows 10 seconds for the complete library. Each world adds about as much as Lantern Falls has, so task 5.1 measures it.
- **Size of a release.** A finished theme is packed into it. Task 5.1 records how much it adds.
