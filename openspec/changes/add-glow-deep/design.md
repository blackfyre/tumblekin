# Design

## Context

One concept picture guides this world. It was made with an image generator, is kept outside the repository, and is not on the game's pixels or palette. It has no moving colours and shows one view without cut ground. `docs/story/glow-deep.md` holds the story.

Sizes and brightness below were measured by hand in the picture, so they are rough.

## Goals / Non-Goals

**Goals:** a complete theme that looks like the picture, in which Shibas, path and exit are as clear as in Lantern Falls.

**Non-Goals:** a level, a rule, more moving things than Lantern Falls has.

## Decisions

### Where the picture gives way

| In the picture | In the game | Why |
|---|---|---|
| Long, pointed teeth in an open jaw | Closed mouth, short, round teeth | "It looks frightening and is not", `docs/story/glow-deep.md` |
| The shadow has a moustache and a beard | Coat, bag and spectacles only | `story.md`: no gender, and nobody learns the toymaker's age or face |
| The shadow holds up a key | It pats its pockets for its spectacles, which are on its forehead | `docs/story/glow-deep.md`. The spectacles must be seen first, so the hand is away from them |
| Large mushrooms look like platforms | They stand clearly behind, with their stems in shade | Scenery has no collision. A Shiba that walks past a platform looks like a fault |
| Pink crystals in the ground look like finds to collect | Smaller and duller than those above the ground | There is nothing to collect |
| Lava falls glow like the exit | They stay far behind and darker than the exit | They are no danger and no goal |
| The ground is loud: about 0.19, by hand | At most 0.075 | "Quiet ground". Fewer, thinner roots |
| The throw, the machine and the strip | As `rebuild-catapult` and `repaint-quiet-valley` settle them | One machine and one strip in all worlds |

### Scale and palette

The theme uses 2 art pixels for each cell, like Lantern Falls, because the picture is as fine as that of Lantern Falls. It has a palette of its own with at most 216 entries, reserved numbers included, and the common ranges for liquid, exit, lamp and tension.

### Brightness

"Order of lightness" asks for a walkable edge 15 lighter than the ground. The picture has far more. The rule that walkers are lighter than the edge holds only in Lantern Falls: here the edge is lighter than the Shibas. "Contrast" and "Back row stands out" hold in every theme and are measured for the first time with this palette.

### Shapes that are shared

The catapult's 59 frames and the strip's 14 have the same shapes as in Lantern Falls. They start as copies of its files with this theme's palette numbers, made by a command, and only then get their own details. That is our own art, so "Permitted origins" allows it, and each record names the source. The machine is of pale and violet wood here.

### Seeing the world in the game

`--theme glow-deep` from `add-copper-coast` shows the practice level in this theme. If the boss builds this world first, that requirement moves here.

### Order of the work

| Round | What the boss sees |
|---|---|
| 1 Trial | One view with real colours, a piece of real ground, 100 Shibas, and what the picture got wrong |
| 2 Play | Ground, water, crates, way in and out, catapult and strip in the practice level |
| 3 Background and props | The whole world while scrolling |
| 4 Second colourway | Fire season |

## Risks / Trade-offs

- **Frightening for a small child.** The boss judges skull and shadow first, before anything else is painted.
- **Too many lights.** Moss, roots, crystals, lamp, lava and exit all glow. Only liquid, exit, lamp and tension move. The rest stands still.
- **The green pool may look like poison.** Shibas swim in it as in any pool. The game designer checks it.
- **Nobody plays here yet.** Without levels this world is seen only with the start option.
- **Build time.** `asset-build` allows 10 seconds for the complete library. Each world adds about as much as Lantern Falls has, so task 5.1 measures it.
- **Size of a release.** A finished theme is packed into it. Task 5.1 records how much it adds.
