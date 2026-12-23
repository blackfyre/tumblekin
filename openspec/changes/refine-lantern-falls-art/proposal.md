# Proposal

## Why

After playing the practice level on 23 December 2026 the boss said that the art "could use a couple rounds of refinement", and: "shibas are good, toolbar could use improvements, but most noticeable was the landscape". Decision 38 in `docs/game-brief.md` places a round of art for the landscape and the tool strip after `add-sandbox-level`. This change plans it.

**Status:** approved by the boss on 23 December 2026, with both recommendations. The direction of the first sample of the earth is accepted.

**Depends on** `add-sandbox-level`, which must be archived first, because this change modifies two of its requirements for the tool strip.

**Archive order:** archive this change before `add-skills-and-supply`. Both replace the whole requirement "Controls stay in view", and the other change has the later text.

## What Changes

The work has three rounds. Each ends with pictures that the boss judges, and the next round starts only after the answer.

1. **Ground.** Calmer earth with visible layers, better edges, a wall at the back of hollows, and masonry that sits in the earth. After the boss's judgement also a look of its own for holes with a deadly fall, and a lighter border for wooden crates.
2. **Depth.** A background that stays behind the play area, a finished lower part, and something to look at on the empty stretch of ground. After the boss's answer of 23 December 2026 also a third background layer: a few near trees that move faster than the rest of the background when the player scrolls.
3. **Tool strip.** Clearer icons, a clearer selected button, and room for more tools without a taller strip.

`design.md` lists the weaknesses with the picture and the place where each shows.

Out of scope:

- the Shibas and every other walker set, the catapult, the crates, the hatch, the exit, and the four story props that the boss accepted. One exception came from the boss's judgement of round 1: the border of the wooden crate gets lighter;
- icons for skills that nobody has chosen yet. `docs/skill-catalogue.md` is undecided, and each new skill brings its icon with its own change;
- the other three themes, story levels, sound, menus and a zoom for small screens;
- the shape of the level, collision outlines, and every rule of play.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `asset-presentation`: new requirements for quiet ground, the back of hollows, the far rim, deadly holes and their mist, the outline of wooden crates, a background that stays behind, near background layers, and tool icons.
- `level-view`: the counts share a row with the message where one row is too narrow, so that the controls get a row of their own.

## Impact

- `assets/themes/lantern-falls/`: terrain patterns and edges, `background.distant`, some scenery, `hud.strip` and `hud.slot`, three new values and one layer in `theme.toml`, and the dressing of the sandbox.
- `assets/shared/`: some of the 14 icons. They are the same in every theme.
- `tools/assets/`: the rule for the back of hollows in `draw/`, which the game uses too, and new measurements in `check`.
- `crates/game`: the layout in `strip.rs`, its tests, and loading the new values.
- `crates/sim`: one constant becomes readable, nothing else. State hashes and replays stay the same.
- `assets/contract.toml`: one new asset, `background.near`. It is optional, so a theme without it stays valid.
- No new dependency and no new palette entry.

## Decisions for the boss

1. **How far may the ground change?** The boss approved the art of Lantern Falls on 22 December 2026, and round 1 changes its largest surface. Recommended: repaint the earth into calm layers in the same colours. The smaller option keeps today's earth and repairs only edges, hollows and masonry.
2. **The strip on a 1920 × 1080 screen.** Recommended: the three counts move up beside the message, and all buttons share the lower row. That gives room for 7 more buttons at today's height. The other option keeps the counts where they are, and the next new tool adds a third row.
