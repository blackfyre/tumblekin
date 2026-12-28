# Proposal

## Why

The boss found that the graphics "feel too generic" (26 December 2026). A trial scene outside the game then tried another direction, the quiet valley: a dark, plain background, pale edges where walkers can walk, calm ground and one low light. The boss accepted it as the direction, with some warmth back at dusk, and accepted a lower, broader cliff and a wooden tool strip with paper tags (decisions 91 and 92 in `docs/game-brief.md`). Decision 94 asks for this plan.

**Status:** approved by the boss on 27 December 2026: "Yes" to the plan and its five recommendations. (1) The new pictures replace rounds 1 and 2 of `refine-lantern-falls-art`, and the strip moves here. (2) The glow at dusk becomes darker and smaller, but stays orange. (3) No gap beside the tags of the skills. (4) The strip comes before the ground. (5) Whether to look for a person who draws pixel art is decided after round 3.

Round 1 is not accepted yet. The boss played it on 27 December 2026 and said: "new colors are too muted, wou should the middleground between the old and the new color sets". A middle set followed: see "Result of round 1" in `design.md`.

The boss then compared the old colours, the first set and the middle set, and said on the same day: "Let's keep the most vibrant one the muted versions don't look as good". **The colours of the game stay as they were.** Both muted sets are rejected. Shapes and layout of the quiet valley were only ever shown in muted colours. They are shown again in the vibrant ones, and round 2 starts only after the boss has judged that. Where this proposal speaks of new or darker colours, the verdict wins.

| Part | State |
|---|---|
| The quiet valley, warmth at dusk, a lower and broader cliff, a strip of paper tags, wooden blocks and brass plates | Agreed by the boss from a trial scene |
| The back row of the crowd, one cell higher and a little darker | The producer's reading of the boss's answer (decision 94). The boss then saw it and raised no objection |
| Limits for lightness, sizes, layout, order of rounds, everything outside the one view that the trial shows | **Proposal** |

## What Changes

- **Colours.** New colours for both colourways of Lantern Falls, dusk and moonlight. There is no third. The order and number of the palette's entries stay. Three entries for paper are added at the end.
- **Order of lightness.** Walkers are clearest, then the edges on which they walk, then everything else. The asset tool measures this and fails if it does not hold.
- **Ground.** Broad, calm layers with a pale walkable edge.
- **Background.** A dark sky with a small warm glow, an island tower, a low, broad cliff, and dark bushes. The three layers and their speeds stay.
- **Great tree, props, water and crates** in the same light.
- **Crowd.** Every second walker is drawn one cell higher and a little darker, behind the others. Only the picture changes.
- **Tool strip.** Skills are paper tags, tools are wooden blocks, time and menu are brass plates, and the counts stand on one paper card. It needs one row at 1920 × 1080 with all 21 planned controls. Today it needs two with 14.
- **Every icon is drawn again,** larger, in dark ink on a light ground.

**Replaced:** the pictures of round 1 (ground) and round 2 (background) of `refine-lantern-falls-art`, which the boss accepted on 23 December 2026 (decisions 69 and 72). Their rules stay: quiet ground, backs of hollows, far rims, deadly holes, still mist, crate borders, and the near layer. Round 3 of that change, the tool strip, is not built there. It moves here.

Out of scope:

- the pictures of the catapult. They belong to `rebuild-catapult`, which waits only for round 1 of this change;
- the Shibas themselves, other walker sets and other themes;
- the menu pages, except that the interface colours they share may shift;
- any rule of play, skill, supply, level geometry or collision outline;
- speed on the TrimUI Smart Pro.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `asset-presentation`: the order of lightness, and tool icons (moved here from `refine-lantern-falls-art`).
- `level-view`: the crowd in two rows, the materials and states of the strip, where messages stand, "Controls stay in view" and "Word for the lost count".

## Impact

- `assets/themes/lantern-falls/`: palette, both colourways, terrain, background, scenery, liquid, bodies, portal and hud, with their records and the dressing.
- `assets/shared/`: icons. `assets/contract.toml`: larger skill and tool icons, and three assets in place of `hud.slot`. Lantern Falls is the only theme with files, so no other theme breaks.
- `tools/assets/`: the new checks, and a command that changes colours inside PNG files without touching a pixel.
- `crates/game`: `strip.rs` and the drawing of walkers in `painter.rs`. `crates/sim` does not change, and neither do state hashes or replays.
- `README.md`, `assets/README.md`, `tools/assets/README.md`, `docs/asset-inventory.md`, `docs/assets.md`, `docs/theme-directions/README.md`, `docs/tools.md` and `docs/screenshots/`.
- No new dependency and no new file format.

**Archive order:** `refine-lantern-falls-art` first, then this change, then `add-skills-and-supply`. `design.md` says why and lists the text that other changes need.

## Decisions for the boss

Asked with the plan. All five recommendations are approved: see "Status".

1. **May the new pictures replace rounds 1 and 2,** and may the strip move here? Recommended: yes. Both cannot stand side by side.
2. **How bright may the glow at dusk be?** In the trial it is lighter than the Shibas of the back row. Recommended: keep its warm colour, but make it darker and smaller, so that walkers stay clearest.
3. **Free wood beside the tags, or closed up?** Recommended: closed up, as `add-skills-and-supply` already says. The free wood in the trial only showed that ten tags fit.
4. **Which round comes second, the strip or the ground?** Recommended: the strip, because the numbers and buttons of `add-skills-and-supply` wait for it.
5. **A person who draws pixel art, for three pieces?** The crown of the great tree, the cliff and the small icons would gain most. Recommended: decide after round 3, when the pieces can be seen in the game. Nothing here waits for it.
