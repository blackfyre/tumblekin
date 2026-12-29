# Proposal

## Why

On 23 December 2026 the boss thought of an alternative toolset around necromancy, with the feel of a person who has two sides, and decided: "By default the player is the one with 2 sides", and "The necromancer mode gets implemented".

Later that day the boss added: "One can turn to necromancy due to kindness and a necromancer is never careless", and "Necromancer mode is to be harmonized with the new tools" (decisions 52 and 54 in `docs/game-brief.md`).

The idea in one sentence: **a loss leaves something that can still help the others**, but whoever takes on too much of that work cannot put it down for a while.

**Depends on** `add-skills-and-supply`, which must be archived first, and through it on `add-sandbox-level`. This change uses the ten skills, tiring, supply, Clear all and the rows of the tool strip as they are defined there. It changes none of them.

**Status:** approved by the boss on 23 December 2026, "Approved, we'll tweak when necessary" (decisions 55 to 57 in `docs/game-brief.md`). The rules are a first version, and their numbers are tuned by playing. Not started. The pictures still wait for the boss's judgement.

## What Changes

- The practice level can also be started in a second mode, in which the player has two sides. The first mode stays exactly as it is.
- The light side has all ten skills for living walkers: Dig, Bridge, Block, Swim, Soft landing, Tunnel, Climb, Jump, Gather and Push. The dark side has three skills of its own: raise, burst and wall. The tools of the level and Clear all work on both sides.
- A walker that is lost to an impact, by drowning or by tiring leaves remains in the level. The dark skills use them.
- A raised walker walks along the bottom of water. It never counts as rescued. It is not the lost Shiba, but an echo of it.
- The player changes sides at will. Each dark skill fills a meter, and a full meter holds the player on the dark side for a while. Dark skills used during that time make it longer.
- Before a dark skill is used, the game shows what it will do and what it adds to the meter.
- Dusk and moonlight show which side is active, together with signs that do not need colour.

Out of scope: levels for the second walk, which the boss has not approved, other story levels, puzzle levels made for this mode, a goal or a score, menus, sound, the mode in trial levels, walkers with two sides of their own, a party of heroes, dice, and gamepad controls, which `add-gamepad-controls` brings.

## Capabilities

### New Capabilities

- `two-sided-player`: how the mode is started, which skills each side has, how the player changes sides, the meter, and how all of it is shown.
- `raised-walkers`: remains, the three dark skills, how a raised walker differs from a living one, and what Clear all does to both.

### Modified Capabilities

None. In the first mode every requirement of `add-sandbox-level` and `add-skills-and-supply` keeps its meaning. The new requirements apply only in the second mode.

## Impact

- `crates/sim`: remains, raised walkers, three skills, the two sides and the meter. All of them are part of the state hash and of replays.
- `crates/game`: the second mode, the changed skill buttons, a button for the side, the meter, the preview, the colours that follow the side, the help page and messages.
- `assets/`: pictures of a raised walker, of remains, of the three skills, of the button for the side and of the meter. They need the boss's judgement, like all new art.
- `docs/story/necromancer.md`: the approved story and words.
- `docs/tools.md`: sheets for the three dark skills, when they are built.
- No new dependency.

## Decisions by the boss

Given on 23 December 2026:

1. **The rules and numbers in `design.md`** are the first version, to be tuned by playing.
2. **A raised walker walks past the exit**, as those rules say. The alternative in "Only the living count" in `design.md` is kept for a playtest and is not approved.
3. **The story and the words** are those of `docs/story/necromancer.md`: the second walk.
4. **The place in the order of the work** was after the feasibility test on the TrimUI Smart Pro. On 27 December 2026 the boss moved it: "move the necromancer mode up, right after the skills" (decision 96). It now comes after `add-skills-and-supply` and before `add-gamepad-controls`, the feasibility test and `add-story-presentation`.

Still open: the pictures, which the boss judges in task 1.2.
