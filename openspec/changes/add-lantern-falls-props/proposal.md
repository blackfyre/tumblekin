# Proposal

## Why

On 22 December 2026 the boss approved four new props for Lantern Falls. They let a player work out, without reading, that somebody passed a moment ago. No change holds them yet. The game designer checked them on the same day and set conditions, so that none of them looks like an obstacle, a tool or a danger.

**Depends on** `add-asset-library`, which gives the theme, the checks and the previews. It does not depend on the game: the props can be drawn, checked and judged from previews.

**Players will not see them yet.** They belong to story levels, and no change adds those so far. The sandbox has no story and gets none of these props.

## What Changes

- A steaming mug on a tree stump.
- The cottage with the toymaker's shadow in its round window. The window is larger than before, in `scenery.cottage` too, so that both cottages stay the same outside it. Without the toymaker its glass is dim, so that nobody takes it for the exit.
- A teal ribbon, on a lantern post and on the catapult's roof pole.
- An open work bag with a spanner and an oil can.
- Rules for where these props, the boat and the jetty may stand in a story level. The boat has no ribbon and lies on the bank. The rule for the boat and the jetty also holds for the sandbox level.
- A proof scene that shows all of them with walkers in front.

These are five pieces of scenery, because the ribbon needs two. Sizes and distances are the designer's proposals until the boss accepts this change.

Out of scope: new art for the boat or the jetty; the pictures of a lost walker and the symbol of the lost count, which `add-asset-library` holds; the word for that count, which `add-sandbox-level` holds; story pictures, which `add-story-presentation` holds; story levels and their dressing files; props of the other three worlds; and any other change to the sandbox level, the catapult's own art or the walkers.

## Capabilities

### New Capabilities

- `lantern-falls-props`: how the four props look, and where they, the boat and the jetty may stand, so that they tell the story and never mislead the player.

### Modified Capabilities

None. The requirements of `add-asset-library` for scenery apply to these props unchanged.

## Impact

- `assets/themes/lantern-falls/`: five entries in `theme.toml`, with their sources and records.
- `assets/proof/` and `tools/assets/`: one more proof scene and its preview.
- `docs/asset-inventory.md`: the scenery of Lantern Falls grows from 15 to 20 pieces, and the totals with it.
- No new dependency, no simulation change and no change to the asset contract.
