# Proposal

## Why

The boss found that the graphics "feel too generic" (26 December 2026). A trial scene then tried the quiet valley, and the boss accepted its direction, a lower, broader cliff and a wooden tool strip (decisions 91 and 92 in `docs/game-brief.md`). The boss approved this plan on 27 December 2026 (decision 95) and kept the vibrant colours (decision 99).

On 29 December 2026 the boss chose the pictures that the look follows: "A", and "Yes, plan the game around it" (decisions 101 and 102). The boss also accepted the new drawings and the strip in the vibrant colours, and a sky brighter than the Shibas (decisions 103 and 104). This version of the plan follows those answers.

**Status:** the plan of 27 December 2026 and its changes of 29 December 2026 are approved (decisions 95 and 107). "What stays valid" in `design.md` lists both.

| Part | State |
|---|---|
| Pixel art, the vibrant colours, the new drawings, the strip of paper tags, wooden blocks and brass plates, a sky that may be brighter than the Shibas | Decided by the boss |
| A lower, broader cliff | Decided by the boss, and shown again in the chosen picture |
| The back row of the crowd, one cell higher and a little darker | The producer's reading (decision 94). The boss saw it and raised no objection. The chosen picture does not show it |
| Everything that the boss was told would be fixed, among it Shibas at the game's real size and one digging tool | Announced to the boss, and approved with this plan (decision 107) |
| New limits for brightness, the redrawn Shibas as a round of their own, every size and number | Approved with this plan (decision 107). The boss still judges the pictures of each round |

The chosen pictures are concepts from an image generator. They do not sit on the game's pixels or palette and have no moving colours. So they are a guide only, and every picture is drawn again for the game (decision 108).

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

## Decisions of the boss

Answered on 29 December 2026, in `docs/game-brief.md`:

1. **The changed plan** for Lantern Falls, the strip and the Shibas: "Yes, start" (decision 107).
2. **Generated pictures:** "As a guide only: every picture is drawn again for the game" (decision 108).
3. **Where the Shibas come out:** "From the small hanging house, as in the story and the level now" (decision 109). The great tree keeps its door as decoration.
4. **The strip in the other worlds:** "Yes, one strip everywhere" (decision 110).

The five questions of 27 December 2026 are answered (decision 95). The answer about the glow at dusk, darker and smaller, no longer holds: decisions 99, 101 and 104 replace it.
