# Proposal

## Why

On 22 December 2026 the boss chose the story "Back by Morning" and approved that the game shows level names, short texts, three opening pictures and four ending pictures. No specification says when they appear, how the player closes them, or what keeps them from getting in the way of play.

**Depends on** `add-sandbox-level`, which must be complete first, and through it on `add-asset-library`. It does not change or enlarge either of them.

**Without story levels, players will not see this yet.** The sandbox has no story, by design, and no change adds story levels so far. This change can be built and judged before that, with two small test levels and a start option. Planning story levels needs the boss's request.

## What Changes

- A card with the level's name, and for some levels a short text, before a story level starts.
- The same name and text at the top of the view while the game is paused.
- Three opening pictures before the first story level, and up to four ending pictures after the last.
- Controls to go on, go back and skip, and a way to see the pictures again.
- A rule for a player who brought everyone home: no picture claims that somebody was lost.
- A place for names, texts and the order of the story in the asset library, with checks for length, characters and the props that a text mentions.
- Seven original pictures, drawn as indexed pixel art, and three shared icons.
- A start option that shows each card and picture, so that the boss can judge them.

How and when these things appear is a proposal until the boss accepts this change.

Out of scope: story levels and their rules for winning, saving the player's results, menus and a title screen, the four new props of Lantern Falls, the new pictures of a lost walker, the counter's symbol, languages other than English, a reader for blind players, sound, the texts of the other three worlds, and any change to the sandbox level.

## Capabilities

### New Capabilities

- `story-content`: what a card, the story's order and a story picture contain, and which faults the checks stop.
- `story-presentation`: when cards and pictures appear, how the player controls them, and why they never affect play.

### Modified Capabilities

None. The capabilities of `add-sandbox-level` and `add-asset-library` keep their requirements.

## Impact

- `assets/`: a card in a level's dressing file, a new folder `assets/story/`, three shared icons, and their entries in `docs/asset-inventory.md`.
- `tools/assets/`: reads, checks, packs and previews cards and story pictures.
- `crates/game`: cards, pictures, input for them, and one small local file. `crates/sim` does not change.
- No new dependency is expected.
- The later change that adds story levels must supply the results that the ending reads. See the design.

## Decisions for the boss

1. **The ending for a player who lost nobody.** Pictures 2 and 3 are not true for this player. This change shows only 1 and 4. Two variants, 2b and 3b in `docs/story/pictures.md`, would complete the set. They are more art than was approved. Recommended: approve them. The spec would then change before group 3 starts.
2. **The pose in ending picture 3.** Approved: the waiting Shiba sits. Recommended: it lies as it does in play.
