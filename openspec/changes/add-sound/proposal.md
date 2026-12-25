# Proposal

## Why

After playing the practice level on 23 December 2026, the boss noted: "no sfx or any kind of audio, I would expect an 80s appropiate midi for setting the ambiance". The game is silent, and no OpenSpec change covers sound yet.

**Depends on** `add-sandbox-level`, which must be complete before the game itself changes. It does not reopen that change. The first piece of music needs no game code, so it can be made and judged earlier.

**Status:** approved by the boss on 23 December 2026. The boss has accepted the first sketch of the music and the effects for skill, rescue and loss.

## What Changes

- Lantern Falls gets one original piece of music that repeats, in the manner of 1980s MIDI music.
- Eleven short effects accompany what the player does and what happens: skills, refusals, spawning, crates, water, removed ground, the catapult, rescues and losses.
- The player can set the volume to full, quiet or off, and can switch off the music alone, by keyboard. The mouse gets both through `add-game-menu`, which is built next. `--mute` starts the game without sound.
- Everything that a sound says can also be seen, so the game loses nothing without sound.
- Without a working sound device the game plays on, and says so once and in the options (decision 78, 24 December 2026).
- Notes and effects are text files. The project's own asset tool turns them into sound files with a small synthesiser. The game only plays those files.
- **The boss hears a short sketch and three effects first**, before the rest is composed and before any code of the game changes.

Out of scope: music for the other three themes, for menus, the opening or the ending; music that follows what happens in the level; sounds of steps, digging and bridge building; sounds for crates that hit something; sound that comes from the left or right; speech; reading or writing `.mid` files; remembering the volume after the game is closed; sound for the necromancer mode; and playing sound on the TrimUI Smart Pro itself, which belongs to its feasibility test.

## Capabilities

### New Capabilities

- `sound-sources`: how music and effects are written down, turned into files and checked.
- `game-sound`: when the game plays what, how the player controls it, and what sound must never affect.

### Modified Capabilities

None.

## Impact

- `assets/`: note files for one piece and eleven effects, with records of their author and licence.
- `tools/assets/`: a synthesiser and checks for sound. No new dependency.
- `crates/game`: a module that decides which sounds to play, playback through Bevy, two keys, the help page and `--mute`.
- `crates/sim`: nothing changes, and neither does the replay format.
- **Dependencies:** Bevy's own feature `bevy_audio`, which brings in `rodio`, `cpal` and, on Linux, `alsa`. Building on Linux then needs the ALSA development files. They are not installed on the boss's machine.
- The release build needs the same files on its Linux runner, and its packages grow by up to 20 MB before compression.
- `docs/dependency-inventory.md`, `README.md`, `assets/README.md` and `tools/assets/README.md`.
- `add-gamepad-controls` is approved and wants a button for every command. Whichever of the two changes is built second adds the two new commands to the gamepad's layout.

## Decisions for the boss

1. **May an agent compose the music, with the boss judging a short sketch first?** This is the proposal. An agent cannot hear what it writes, so the boss's ear is the only real check. The other way is a person who composes, for whose work the licence has to be agreed.
2. **May the system package `alsa-lib-devel` be installed on the boss's machine?** Without it the game cannot be built with sound. The sketch does not need it.
