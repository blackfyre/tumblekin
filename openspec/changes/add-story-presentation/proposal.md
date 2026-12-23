# Proposal

## Why

On 22 December 2026 the boss chose the story "Back by Morning" and approved that the game shows level names, short texts, three opening pictures and four ending pictures. On the same day the boss approved this plan, with two more pictures for a player who lost nobody. No other specification says when they appear, how the player closes them, or what keeps them from getting in the way of play.

**Depends on** `add-sandbox-level`, which must be complete first. It also builds on the finished asset library. It does not change or enlarge either of them.

**Without story levels, players will not see this yet.** The sandbox has no story, by design, and no change adds story levels so far. This change can be built and judged before that, with two small test levels and a start option. Planning story levels needs the boss's request.

## What Changes

- A card with the level's name, and for some levels a short text, before a story level starts.
- The same name and text at the top of the view while the game is paused.
- Three opening pictures before the first story level, and four ending pictures after the last.
- Controls to go on, go back and skip, and a way to see the pictures again.
- Two variants of ending pictures, 2b and 3b, for a player who brought everyone home, so that no picture claims that somebody was lost.
- A place for names, texts and the order of the story in the asset library, with checks for length, characters and the props that a text mentions.
- Nine original pictures, drawn as indexed pixel art, and three shared icons.
- A start option that shows each card and picture, so that the boss can judge them.

Out of scope: story levels and their rules for winning, saving the player's results, menus and a title screen, the four new props of Lantern Falls, the new pictures of a lost walker, the counter's symbol, languages other than English, a reader for blind players, sound, the texts of the other three worlds, and any change to the sandbox level.

## Capabilities

### New Capabilities

- `story-content`: what a card, the story's order and a story picture contain, and which faults the checks stop.
- `story-presentation`: when cards and pictures appear, how the player controls them, and why they never affect play.

### Modified Capabilities

None. The capabilities of `add-sandbox-level` and of the asset library keep their requirements.

## Impact

- `assets/`: a card in a level's dressing file, a new folder `assets/story/`, three shared icons, and their entries in `docs/asset-inventory.md`.
- `tools/assets/`: reads, checks, packs and previews cards and story pictures.
- `crates/game`: cards, pictures, input for them, and one small local file. `crates/sim` does not change.
- No new dependency is expected.
- The later change that adds story levels must supply the results that the ending reads. See the design.

## Decisions by the boss

Given on 22 December 2026:

1. This change is approved as planned.
2. A player who lost nobody sees ending pictures 1, 2b, 3b and 4.
3. In ending picture 3 the waiting Shiba lies with its chin on its paws, as in play.
