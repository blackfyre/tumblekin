# Proposal

## Why

After playing the practice level on 23 December 2026 the boss found the tools "limited", missed swimming, a supply and a way to clear the remaining walkers, and said that the Shibas "don't really die". On the same day the boss adopted seven skills and the rule that a walker which cannot swim tires (decisions 42 and 43 in `docs/game-brief.md`), and expects a proposal for the other two.

**Status:** approved by the boss on 23 December 2026, with both recommendations.

| Part | State |
|---|---|
| Swim, Soft landing, Tunnel, Climb, Jump, Gather, Push | Adopted by the boss. Names are working names |
| A walker that cannot swim tires after about 10 seconds afloat and is lost | Adopted by the boss |
| A swimmer turns round only when something solid is directly ahead. At least 9 of 10 swimmers get out of the full practice pool within 30 seconds | Decided by the boss after the Swim trial (decision 51) |
| A swimmer does not push water aside | Decided by the boss (decision 73) |
| How each of them works in detail otherwise, and every other number | **Proposal** |
| A number for each skill in main levels | Asked for by the boss. Its rules are a **proposal** |
| A tool that clears all walkers | Asked for by the boss. Its rules are a **proposal** |
| Trial levels, keys, and the new order of the tool strip | **Proposal** |

**Depends on** `add-sandbox-level`, which must be archived first, because this change modifies its requirements. From step 2 it also depends on round 2 of `repaint-quiet-valley`.

**Archive order:** `refine-lantern-falls-art` first, then `repaint-quiet-valley`, then this change. The last two replace the whole requirement "Controls stay in view", and the text here is the later one. It keeps the scenario "Room for new tools".

## What Changes

- Seven new skills beside Dig, Bridge and Block. Three are learnt and kept (Swim, Soft landing, Climb), four are done once (Tunnel, Jump, Gather, Push).
- A walker that floats in deep water without Swim is lost after 10 seconds. The rule for a head under water stays.
- A level can give a number for each skill and tool. The practice level stays without limits.
- Clear all: after two presses and a countdown, all remaining walkers wind down.
- Seven small trial levels, one for each new skill, opened with a start option.
- On a 1920 × 1080 screen all 21 controls stand in one row, in the strip of `repaint-quiet-valley`. Messages stand on the line above it. Replays and sound are in the menu of `add-game-menu`, which is built before the strip.

Out of scope: the other 42 skills of the catalogue, main levels and their order, a win screen, automatic entry of walkers, menus, new sounds, the necromancer mode, the gamepad itself, changing the shape of the practice level, and names in the story's voice.

## Capabilities

### New Capabilities

- `skill-supply`: how many uses of each skill and tool a level offers, and how that is shown.
- `clear-all`: how the player ends a level that is decided.
- `trial-levels`: small levels that show one new skill each.

### Modified Capabilities

- `walker-skills`: seven skills, and learnt skills that go to a walker in any state.
- `walker-behaviour`: tiring, and what it changes in the rule for drowning.
- `liquid-dynamics`: swimmers are an exception to the rule that solid bodies displace liquid.
- `launch-mechanics`: a crowd that floats round the catapult can tire.
- `sandbox-level`: walkers that a shot drops into the pool tire, and Clear all joins the tools.
- `level-view`: the tool strip holds 21 controls, and signs show learnt skills and tiring.

## Impact

- `crates/sim`: states and rules of the skills, tiring, supply, Clear all, trial levels. New actions in the replay. Everything new is part of the state hash.
- `crates/game`: buttons, keys, strip layout, numbers, signs, messages, help page, and a start option.
- `assets/`: 9 walker states in each of the 4 walker sets, 8 icons and 3 signs. `assets/contract.toml` and `docs/asset-inventory.md` grow with them.
- `docs/story/shiba.md`: a line on tiring, from the story writer. `docs/tools.md`: the sheets.
- The recorded solution of the practice level may have to be recorded again. No new dependency.

## Decisions for the boss

1. **Approve the rules, with supply and Clear all as proposed.** Recommended: Clear all destroys no ground, and everybody it ends counts as "Stopped".
2. **The tool strip at 1920 × 1080.** Recommended: time, replays and sound move up beside the message, so that all skills stay visible in two rows. The other option is a third row, which takes 48 of 540 art pixels from the view. *Decision 64 of the boss moves replays and sound into the menu instead. Decision 95 replaces the two rows by one, with the strip of `repaint-quiet-valley`.*
