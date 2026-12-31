# Proposal

## Why

The boss chose Glow Deep as one of four worlds on 22 December 2026 (decision 6 in `docs/game-brief.md`), and on 29 December 2026 a new picture of it as the look that the game is planned around (decision 102). `AGENTS.md` asks for one change for each world. This is the one for Glow Deep.

The picture shows a cavern lit by its plants: violet rock with glowing roots and crystals, bright moss, large mushrooms, a great skull with a lamp in its eye, lava falls far behind.

**Status:** proposed and approved by the boss on 29 December 2026 (decision 111). Not started.

| Part | State |
|---|---|
| The world, its look, pixel art, the story of the world as an outline | Decided by the boss |
| That the fault below is fixed | Announced to the boss with the picture, and approved with this change (decision 111) |
| The props: the mushroom with its mug and the toymaker's huge shadow | Shown in the picture. Approved with this change (decision 111) |
| Everything else, among it all sizes and the second colourway | Approved as a plan with this change (decision 111). The boss judges the pictures |

**The fault in the picture:** the teeth of the skull are long and sharp. The approved story says that the place "looks frightening and is not". This change fixes it.

**Depends on** `repaint-quiet-valley` and `rebuild-catapult`, which must be archived first. They settle the Shibas, the strip, the brightness rules and the five parts of the catapult. It also depends on `add-copper-coast`, which brings the start option for a theme.

## What Changes

- **The skull is old and friendly:** a closed mouth, short, round teeth, moss on its brow, and the mended lamp in its eye.
- **The toymaker's shadow** is as large as the cavern wall: coat, bag, spectacles on the forehead. No beard and no face.
- **Way in and out:** a bell-flower and a crystal door.
- **Ground:** violet rock with glowing roots and a bright edge of moss. Stone blocks are the ground that cannot be removed.
- **The same machine and the same wooden strip** as in Lantern Falls, drawn with this world's palette.
- **A second colourway,** Fire season. The new set does not show it, so the first pictures of the worlds in `docs/theme-directions/` guide it.

Out of scope: levels for this world, names and texts in the game, music for this world, walkers other than the Shibas, any rule of play, and a pixel of any other theme.

## Capabilities

### New Capabilities

- `glow-deep`: what this world shows, how the toymaker appears in it, and what must not be mistaken for something else.

### Modified Capabilities

None.

## Impact

- `assets/themes/glow-deep/`: a palette, two colourways, 26 core assets with 105 frames, 5 pieces of scenery (mushroom, crystal, glow-worm threads, small mushrooms, mushroom with a steaming mug), a dressing for the practice level, and records. The number of core assets counts the strip and the catapult as the two changes above leave them.
- **Count again when this change starts:** since `rebuild-catapult` was finished on 31 December 2026 the contract has 28 core assets with 109 frames, without the optional layer, and the catapult 63 frames in 7 assets. The numbers above and the 59 frames in `design.md` are from before.
- `docs/asset-inventory.md`, `docs/assets.md`, `assets/README.md`, `docs/theme-directions/README.md`, `docs/story/glow-deep.md` and `docs/screenshots/`.
- No code is expected to change. If some does, it is reported.
- `crates/sim` and state hashes do not change. No new dependency and no new file format.

## Decisions of the boss

Answered on 29 December 2026, in `docs/game-brief.md`:

1. **This world with its props** is approved as a plan (decision 111). Until levels for it exist, a player meets it only with a start option.
2. **When:** after the feasibility test on the TrimUI Smart Pro and before `add-story-presentation`, one world at a time: Copper Coast, Glow Deep, Toymaker's Bench (decision 111). The shadow of the toymaker then grows from world to world as planned, and the test on the device shows first what a picture may cost.

Two answers to `repaint-quiet-valley` hold here too: a generated picture is a guide only, and everything is drawn again for the game (decision 108). All worlds have the same wooden strip (decision 110).
