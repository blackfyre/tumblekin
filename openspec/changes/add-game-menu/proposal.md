# Proposal

## Why

On 23 December 2026 the boss said: "A game menu with an options screen is in order as well" (decision 59 in `docs/game-brief.md`). On the same day the boss added: "Save/load could easily go into the game menu" (decision 60).

Today the game opens straight in the practice level. Every setting has only a key or a start option, and nothing is remembered. Approved changes will add volumes, seven trial levels and a second mode, and the tool strip has no room left for controls that are not play.

**Status:** approved by the boss on 23 December 2026 (decisions 63 to 67 and 68). On 24 December 2026 the boss approved that the game itself shows its state (decision 78). The state of the work is in `tasks.md`. Saved games are added only if a trial proves that loading is fast and exact, so the menu and the options come first. The trial passed on 29 December 2026, and saved games are built after the rules of `add-skills-and-supply` (decision 117). Numbers and wording that no decision names are first values, to be judged by playing.

**Depends on** `add-sound`, which must be archived first, because this change modifies its requirement "Volume and mute".

## What Changes

- One menu serves as title screen and as pause menu. At the start it stands over the practice level, which waits at tick 0.
- Its entries: play or go back, start again, levels, options, controls, save a replay, play the newest replay, quit.
- A page with the levels that exist: the practice level, and each trial level as it is built.
- An options page with six settings: sound, music volume, effects volume, screen, moving colours, and dusk or moonlight. They are saved in one local file.
- Escape opens the menu when there is nothing else to close, stop or put away. A new button in the tool strip does the same for the mouse.
- **The tool strip loses the two buttons for replays**, and `add-sound` adds none for sound and music. The keys stay, and the menu has all four.
- V switches the sound on or off instead of going through full, quiet and off. The volumes in the menu replace "quiet".
- A start option for a level or a replay goes past the menu.
- **Saved games**, as a section of its own: 8 slots that keep the level in play. They are built only if a trial passes. The trial compares playing the recorded actions again with storing the whole state. Recommended is storing the state, because only that can load in a later version, as decision 68 asks from the first beta on. The trial passed, and storing the state is built after the rules of `add-skills-and-supply` (decision 117).
- **The game shows its state** (decision 78): a loading page from the first picture on, a page that says what to do when files are missing or damaged, and the words "Running slow" when play cannot keep full speed. The approval covers these three. Their wording and numbers are a **proposal**.

Out of scope: changing the keys, a campaign, progress or scores, saving by itself, a key for saving a game, a level editor, profiles, a list of all replays, other languages, a reader for blind players, a choice of theme, walker set, zoom or picture rate, music made for the menu, a drawn title picture, the story's cards and pictures, the gamepad itself, and anything that runs on the TrimUI Smart Pro.

## Capabilities

### New Capabilities

- `game-menu`: when the menu appears, what it offers, how it is used, and why it never affects play.
- `player-settings`: which settings there are, their defaults, and how they are saved.
- `game-status`: what the game shows while it loads, when it cannot start, and when it runs slowly.
- `saved-games`: how the player keeps a level in play and goes on with it later.

### Modified Capabilities

- `level-view`: missing art gives a page in the window, where the game used to exit with a build command.
- `game-sound`: two volumes and one switch for all sound, in the menu instead of on the tool strip.

## Impact

- `crates/game`: a module for the menu and one for the settings file, the Escape key, the button in the strip, the help page and the start options. For the menu and the options, `crates/sim` does not change. For "Running slow", its pacer also has to tell how many ticks it dropped, or the game counts them itself. The replay format never changes. Saved games add writing and reading the whole state in `crates/sim`, and a file format of their own.
- `assets/`: one new icon for the menu button. `add-sound` needs no icons any more.
- `README.md`: the menu, the keys and the place of the settings file.
- No new dependency for the menu and the options: `serde_json` is already used. Saved games probably need `serde` in `crates/sim`, a feature of `rapier2d` and a binary format. The trial names them.
- Other changes: see "Effects on other changes" in `design.md`.

## Decisions by the boss

Given on 23 December 2026, 1 to 5 with "Yes to all":

1. One menu serves for the start and for Escape.
2. The buttons for replays and sound move from the tool strip into the menu. Their keys stay.
3. The menu is built right after the sound, before the new tool strip and the gamepads.
4. Changing the keys is left out for now.
5. Saved games are added only if a trial proves that loading is fast and exact. The menu and the options come first.
6. A saved game that works only in the version that made it: "Save games: acceptable for now, but from the beta it's unacceptable" (decision 68).

Given on 30 December 2026, after the trial:

7. Saved games are built later: "After the rules of the new skills are built, so their saved data is written once" (decision 117).

**Open point for the boss:** confirm the draft of what the beta contains, in `docs/game-brief.md`. Decision 70 adds the TrimUI Smart Pro and the necromancer mode to it.
