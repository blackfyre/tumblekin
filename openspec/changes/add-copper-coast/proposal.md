# Proposal

## Why

The boss chose Copper Coast as one of four worlds on 22 December 2026 (decision 6 in `docs/game-brief.md`), and on 29 December 2026 a new picture of it as the look that the game is planned around (decision 102). `AGENTS.md` asks for one change for each world. This is the one for Copper Coast.

The picture shows a loud island under a sunset that will not end: orange rock, bright grass, a striped sun, snowy mountains, a paddle steamer, palms and a blue castle.

**Status:** proposed and approved by the boss on 29 December 2026 (decision 111). Not started.

| Part | State |
|---|---|
| The world, its look, pixel art, the story of the world as an outline | Decided by the boss |
| That the fault below is fixed | Announced to the boss with the picture, and approved with this change (decision 111) |
| The props: the deckchair with its mug and the toymaker's shadow | Shown in the picture. Approved with this change (decision 111) |
| Everything else, among it all sizes and the second colourway | Approved as a plan with this change (decision 111). The boss judges the pictures |

**The fault in the picture:** it shows the toymaker in plain view in the castle window, with a face and a moustache. The approved story shows only a shadow, and says that the player never learns the toymaker's age or face. This change fixes it.

**Depends on** `repaint-quiet-valley` and `rebuild-catapult`, which must be archived first. They settle the Shibas, the strip, the brightness rules and the five parts of the catapult. It also depends on `add-game-menu`, which replaces the requirement "Theme art" before this change does.

## What Changes

- **The toymaker is a shadow** in the lit window of the castle tower: coat, bag, and spectacles on the forehead, waving to the steamer. No face. It is scenery for one level, not part of the exit.
- **Way in and out:** a hot-air balloon and a castle gate.
- **Ground:** orange rock with a bright grass edge. Blue blocks are the ground that cannot be removed.
- **The practice level can be shown in another theme** with a start option, so that the boss can judge each world while scrolling and playing.
- **The same machine and the same wooden strip** as in Lantern Falls, drawn with this world's palette.
- **A second colourway,** Neon night. The new set does not show it, so the first pictures of the worlds in `docs/theme-directions/` guide it.

Out of scope: levels for this world, names and texts in the game, music for this world, walkers other than the Shibas, any rule of play, and a pixel of any other theme.

## Capabilities

### New Capabilities

- `copper-coast`: what this world shows, how the toymaker appears in it, and what must not be mistaken for something else.

### Modified Capabilities

- `level-view`: the practice level can be shown in a named theme.

## Impact

- `assets/themes/copper-coast/`: a palette, two colourways, 26 core assets with 105 frames, 5 pieces of scenery (palm, flowers, deckchair with a steaming mug, castle tower, castle tower with the shadow), a dressing for the practice level, and records. The number of core assets counts the strip and the catapult as the two changes above leave them.
- **Count again when this change starts:** since `rebuild-catapult` was finished on 31 December 2026 the contract has 28 core assets with 109 frames, without the optional layer, and the catapult 63 frames in 7 assets. The numbers above and the 59 frames in `design.md` are from before.
- `docs/asset-inventory.md`, `docs/assets.md`, `assets/README.md`, `docs/theme-directions/README.md`, `docs/story/copper-coast.md` and `docs/screenshots/`.
- `crates/game`: the start option and the loading of a named theme. `tools/assets/`: whatever still expects a single theme.
- `crates/sim` and state hashes do not change. No new dependency and no new file format.

## Decisions of the boss

Answered on 29 December 2026, in `docs/game-brief.md`:

1. **This world with its props** is approved as a plan (decision 111). Until levels for it exist, a player meets it only with a start option.
2. **When:** after the feasibility test on the TrimUI Smart Pro and before `add-story-presentation`, one world at a time: Copper Coast, Glow Deep, Toymaker's Bench (decision 111). The shadow of the toymaker then grows from world to world as planned, and the test on the device shows first what a picture may cost.

Two answers to `repaint-quiet-valley` hold here too: a generated picture is a guide only, and everything is drawn again for the game (decision 108). All worlds have the same wooden strip (decision 110).
