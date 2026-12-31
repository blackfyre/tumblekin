# Proposal

## Why

The boss chose Toymaker's Bench as one of four worlds on 22 December 2026 (decision 6 in `docs/game-brief.md`), and on 29 December 2026 a new picture of it as the look that the game is planned around (decision 102). `AGENTS.md` asks for one change for each world. This is the one for Toymaker's Bench.

The picture shows a lamp-lit workbench on a snowy night: patchwork cloth with a lace edge, warm wood, a stove, a clock at four, a toy shelf and a sleeping hand.

**Status:** proposed and approved by the boss on 29 December 2026 (decision 111). Not started.

| Part | State |
|---|---|
| The world, its look, pixel art, the story of the world as an outline | Decided by the boss |
| That the fault below is fixed | Announced to the boss with the picture, and approved with this change (decision 111) |
| The props: the sleeve and hand with the mug, and the gap with cushions on the shelf | Shown in the picture. Approved with this change (decision 111) |
| Everything else, among it all sizes and the second colourway | Approved as a plan with this change (decision 111). The boss judges the pictures |

**The fault in the picture:** it has only a thin strip of cloth above the wood, so there is too little to dig. The water trough stands on the path instead of in it. This change fixes it.

**Depends on** `repaint-quiet-valley` and `rebuild-catapult`, which must be archived first. They settle the Shibas, the strip, the brightness rules and the five parts of the catapult. It also depends on `add-copper-coast`, which brings the start option for a theme.

## What Changes

- **Deep cloth.** All ground that can be removed is layers of patchwork, down to the wooden board. The board is the ground that cannot be removed.
- **The trough is sunk into the bench.** Its wooden sides are part of the ground and end level with the cloth, so Shibas reach the water as in any other pool.
- **Way in and out:** a music box and a doll's house.
- **The toymaker** is a sleeve and a sleeping hand at the end of the bench, beside a steaming mug.
- **The same machine and the same wooden strip** as in Lantern Falls, drawn with this world's palette.
- **A second colourway,** Winter morning. The new set does not show it, so the first pictures of the worlds in `docs/theme-directions/` guide it.

Out of scope: levels for this world, names and texts in the game, music for this world, walkers other than the Shibas, any rule of play, and a pixel of any other theme.

## Capabilities

### New Capabilities

- `toymakers-bench`: what this world shows, how the toymaker appears in it, and what must not be mistaken for something else.

### Modified Capabilities

None.

## Impact

- `assets/themes/toymakers-bench/`: a palette, two colourways, 26 core assets with 105 frames, 5 pieces of scenery (reels of thread, stove, sleeping hand with the mug, toy shelf with cushions, hanging lamp), a dressing for the practice level, and records. The number of core assets counts the strip and the catapult as the two changes above leave them.
- **Count again when this change starts:** since `rebuild-catapult` was finished on 31 December 2026 the contract has 28 core assets with 109 frames, without the optional layer, and the catapult 63 frames in 7 assets. The numbers above and the 59 frames in `design.md` are from before.
- `docs/asset-inventory.md`, `docs/assets.md`, `assets/README.md`, `docs/theme-directions/README.md`, `docs/story/toymakers-bench.md` and `docs/screenshots/`.
- No code is expected to change. If some does, it is reported.
- `crates/sim` and state hashes do not change. No new dependency and no new file format.

## Decisions of the boss

Answered on 29 December 2026, in `docs/game-brief.md`:

1. **This world with its props** is approved as a plan (decision 111). Until levels for it exist, a player meets it only with a start option.
2. **When:** after the feasibility test on the TrimUI Smart Pro and before `add-story-presentation`, one world at a time: Copper Coast, Glow Deep, Toymaker's Bench (decision 111). The shadow of the toymaker then grows from world to world as planned, and the test on the device shows first what a picture may cost.

Two answers to `repaint-quiet-valley` hold here too: a generated picture is a guide only, and everything is drawn again for the game (decision 108). All worlds have the same wooden strip (decision 110).
