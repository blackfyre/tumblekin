# Proposal

## Why

The boss found that the graphics "feel too generic" (26 December 2026). A trial scene then tried the quiet valley, and the boss accepted its direction, a lower, broader cliff and a wooden tool strip (decisions 91 and 92 in `docs/game-brief.md`). The boss approved this plan on 27 December 2026 (decision 95) and kept the vibrant colours (decision 99).

On 29 December 2026 the boss chose the pictures that the look follows: "A", and "Yes, plan the game around it" (decisions 101 and 102). The boss also accepted the new drawings and the strip in the vibrant colours, and a sky brighter than the Shibas (decisions 103 and 104). This version of the plan follows those answers.

**Status:** the plan of 27 December 2026 is approved. **Its changes of 29 December 2026 are not.** Nothing of them is built before the boss approves them. "What stays valid" in `design.md` lists both.

| Part | State |
|---|---|
| Pixel art, the vibrant colours, the new drawings, the strip of paper tags, wooden blocks and brass plates, a sky that may be brighter than the Shibas | Decided by the boss |
| A lower, broader cliff | Decided by the boss, and shown again in the chosen picture |
| The back row of the crowd, one cell higher and a little darker | The producer's reading (decision 94). The boss saw it and raised no objection. The chosen picture does not show it |
| Everything that the boss was told would be fixed, among it Shibas at the game's real size and one digging tool | Announced to the boss. How it is fixed is a **proposal** |
| New limits for brightness, the redrawn Shibas as a round of their own, every size and number | **Proposal** |

The chosen pictures are concepts from an image generator. They do not sit on the game's pixels or palette and have no moving colours. So they show a look, not finished art.

## What Changes

- **Colours.** The vibrant colours of both colourways stay. Three entries for paper are already added at the end.
- **Order of lightness.** Walkers and the edges on which they walk stay clearest. The limit on how bright the background may be goes. In its place every walker, also one of the back row, must stand out against every colour behind it.
- **Ground.** Broad, calm layers with few stones and a bright grass edge.
- **Background.** A wide sunset with its sun, and by moonlight the moon. The island tower, the low, broad cliff with lit houses and one fall, and dark bushes. The three layers and their speeds stay.
- **Great tree, props, water and crates** in the same style.
- **Crowd.** Every second walker is drawn one cell higher and a little darker, behind the others. Only the picture changes.
- **Shibas.** All 16 states of the wind-up Shibas are drawn again after the pose sheet, at the size that the game has now. They dig with a spade.
- **Tool strip.** Skills are paper tags, tools are wooden blocks, time and menu are brass plates, and the counts stand on one paper card. It needs one row at 1920 × 1080 with all 21 planned controls. Today it needs two with 14.
- **Every icon is drawn again,** larger, in dark ink on a light ground.

**Replaced:** the pictures of round 1 (ground) and round 2 (background) of `refine-lantern-falls-art`, which the boss accepted on 23 December 2026 (decisions 69 and 72). Their rules stay: quiet ground, backs of hollows, far rims, deadly holes, still mist, crate borders, and the near layer. Round 3 of that change, the tool strip, is not built there. It moves here.

Out of scope:

- the pictures of the catapult, which belong to `rebuild-catapult`, and the pictures of the necromancer mode, which belong to `add-necromancer-mode`. `design.md` lists the text that both need;
- other walker sets and the other three worlds, which have changes of their own;
- the menu pages, except that they share the interface colours;
- any rule of play, skill, supply, level geometry, place of the hatch or collision outline;
- speed on the TrimUI Smart Pro.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `asset-presentation`: the order of lightness, the back row against the background, layers in the ground of Lantern Falls only, the look of the Shibas, and tool icons (moved here from `refine-lantern-falls-art`).
- `level-view`: the crowd in two rows, the materials and states of the strip, where messages stand, "Controls stay in view" and "Word for the lost count".

## Impact

- `assets/themes/lantern-falls/`: terrain, background, scenery, liquid, bodies, portal and hud, with their records and the dressing. The palette keeps its colours.
- `assets/walkers/shiba/`: 66 frames in 16 states, and perhaps the set's own 12 colours in both lights.
- `assets/shared/`: icons. `assets/contract.toml`: larger skill and tool icons, and three assets in place of `hud.slot`. Lantern Falls is the only theme with files, so no other theme breaks.
- `tools/assets/`: the changed and new checks.
- `crates/game`: `strip.rs` and the drawing of walkers in `painter.rs`. `crates/sim` does not change, and neither do state hashes or replays.
- `README.md`, `assets/README.md`, `tools/assets/README.md`, `docs/asset-inventory.md`, `docs/assets.md`, `docs/theme-directions/README.md`, `docs/tools.md` and `docs/screenshots/`.
- No new dependency and no new file format.

**Archive order:** `refine-lantern-falls-art` first, then this change, then `add-skills-and-supply` and the three other worlds.

## Decisions for the boss

1. **Approve the changed plan for Lantern Falls, the strip and the Shibas?** Recommended: yes.
2. **What may a generated picture be used for?** (a) Only as a reference, and every asset is drawn again on the game's pixels. (b) The picture itself is cleaned up into game art. Recommended: (a). The records can then say plainly how each file was made. Under (b) it is open what the records and the MIT licence would have to say, and somebody qualified has to answer that first. See "Generated pictures" in `design.md`.
3. **Where do the Shibas come out?** The chosen picture lets them walk out of a door in the great tree. The approved story and the practice level have a small hanging house. Recommended: keep the hanging house, and the tree keeps its door as decoration. The other way changes the story and the level.
4. **One wooden strip in all four worlds,** or one in the style of each world? The new set shows only the wooden one, and the first pictures of the worlds showed four. Recommended: the same strip everywhere, because it comes from the toymaker's workshop and the player learns it once.

The five questions of 27 December 2026 are answered (decision 95). The answer about the glow at dusk, darker and smaller, no longer holds: decisions 99, 101 and 104 replace it.
