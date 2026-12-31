# Design

## Context

- `Simulation::step` returns a `Report` with refused actions, rescued walkers, losses and broken crates. `Game::tick` in `crates/game/src/play.rs` reads it for messages and for the pictures of lost walkers. It also knows the actions of the tick and can compare the walkers and the catapult before and after it. That is enough for every effect below, so `crates/sim` stays as it is.
- The game loads its art from `assets/build/`, which the asset tool makes from sources. It does not use Bevy's asset files.
- When this change was proposed, Bevy 0.20.1 was built without its audio feature. Since task 3.2, `crates/game/Cargo.toml` switches `bevy_audio` on.
- On the TrimUI Smart Pro a median tick of a light scene took 11.67 ms with 4 threads, and a picture has at most 38 ms. A median tick at full load took 69 ms (`docs/builds.md`). Bevy's window cannot draw there, so a port probably needs another shell, and with it another way to play sound.

## Goals / Non-Goals

**Goals:** set a mood with one piece of music; answer the player's actions with short effects; stay fully playable without sound; keep the processor free; let the boss judge early.

**Non-Goals:** everything that the proposal lists as out of scope.

## Decisions

### Files made from notes, before the game starts

| Way | For | Against |
|---|---|---|
| **A. Files made by the asset tool from notes (chosen)** | The game only adds samples together. The same files work with any shell and any device. The boss can listen in an ordinary player, without the game. Fits the library, which already turns sources into files | Larger files: 90 s of music take 17.3 MB |
| B. Notes played by a synthesiser inside the game | Very small files. Music could change with the level | Costs processor time during play, on every device, where little is left. A fault is heard as crackling. Needs a synthesiser that keeps up in real time |
| C. A MIDI player with a SoundFont, such as `rustysynth` (MIT) | Closest to a real MIDI file | The costs of B, a further dependency, and a collection of instrument samples made by others, whose licence and origin need checking |
| D. Compressed files, such as Ogg Vorbis | Much smaller files | Decoding costs time during play. Bevy uses `lewton` for it, whose last release was in January 2021. The asset tool would need an encoder as well |

A is chosen because the processor is scarcer than storage. If 20 MB prove too much, a lower sampling rate for the music halves the size and suits the style.

### What Bevy offers

Checked in the source of the published crates `bevy_audio` 0.20.1, `rodio` 0.22.2 and `cpal` 0.17.3, on Context7 and on crates.io, on 23 December 2026. Context7 had no page for exactly 0.20.1.

- `bevy_audio` plays sources, mixes them, and pauses them or changes their volume while they play. A change of `GlobalVolume` does not affect a sound that already plays, so the volume is set on each playing sound.
- Without a sound device it logs a warning and plays nothing. The game goes on.
- It has no synthesiser and reads no MIDI.
- `AudioSource` panics on data that it cannot decode. Its `wav` feature adds `hound`, whose last release was in September 2023. A small source type of our own, through Bevy's `Decodable`, avoids both: the loader checks the file first and then hands over plain samples.
- Bevy's looping mode keeps a second copy of all samples in memory. Our source type starts again by itself instead.

| Library | Licence | State | Decision |
|---|---|---|---|
| `bevy_audio` 0.20.1, with `rodio` 0.22.2 and `cpal` 0.17.3 | MIT OR Apache-2.0, `cpal` Apache-2.0 | `bevy_audio` released on 28 October and `rodio` on 5 March 2026. `cpal` is maintained: 0.18.2 came out on 16 August 2026, but `rodio` 0.22.2 still uses 0.17 | **Chosen.** It comes with the pinned Bevy |
| `kira` 0.12.6 | MIT OR Apache-2.0 | Released on 28 October 2026 | Not needed. Its strengths are music that changes in time with the beat, and effects on tracks |
| `fundsp` 0.23.0, for the synthesiser in the asset tool | MIT OR Apache-2.0 | Released on 7 January 2026 | Not needed. The synthesiser below is small |

In a copy of the workspace, switching on `bevy_audio` passed `cargo deny check licenses bans advisories`, which covers Linux on x86-64 only. All versions are older than 7 days. `cargo tree -p sim` listed neither `cpal` nor `rodio`. Nothing was compiled at that time, because the ALSA development files were missing. Tasks 3.1 and 3.2 have added them and switched the feature on.

The dependency is justified under ADR 0044 (Accepted): reaching the sound devices of Linux and Windows needs deep knowledge of both, and the synthesiser, which does not, is our own code. The lockfile and the 7-day release age follow ADR 0061 (Proposed, adopted here as a project choice). The VeryADR gateway could not be reached on 23 December 2026, so both ADRs are cited as the project's own documents quote them, and no other ADR was searched.

### No sound device

Approved by the boss on 24 December 2026 (decision 78). The texts are a **proposal**:

| Place | Text |
|---|---|
| Message, once | "No sound device was found. The game goes on without sound." |
| Options page, beside Sound | "No sound device found" |

**How the game notices it** (24 December 2026, Bevy 0.20.1): Bevy looks for a device once, while the program starts, and waits for the answer. A device cannot turn up later in the session. After that Bevy connects the music with the device within one picture, also while the sound is off. When the music has no connection (`AudioSink`) after 3 pictures, there is no device. So a slow device is not taken for a missing one. It delays the window instead: see `add-game-menu`.

**A device that disappears during play is not noticed.** From Bevy's code, a sound keeps its connection then, so the sign above does not change. Whether the position in the music stands still in that case was not tried, because it needs a real device to be unplugged. The options page therefore speaks only of what was found at the start.

The words "Sound: on." do not appear when the message about the missing device takes their place, so the message comes at once.

A player who has switched the sound off gets no message, because nothing is missing for them.

### The sound of the 1980s

This is a proposal for the ear, and the sketch tests it.

- Tones come from frequency modulation with two oscillators, from simple waves and from noise. Synthesisers and sound cards of that time worked in this way.
- At most 9 notes sound at once in the music, and at most 6 instruments are used: for example bells, a soft lead, a pad, a bass, plucked strings and light percussion.
- The mood of Lantern Falls is a river valley at dusk, lit by lamps: calm, a little wistful, never sad and never urgent, because the player thinks while it plays. About 80 beats per minute.
- The piece lasts 60 to 90 s and repeats without a gap. Notes that still ring at the end are mixed into the beginning.
- A loss is a spring that winds down and stops, not a cry or a crash. This follows `docs/story/story.md`.

### Sources and files

Music and effects are TOML files with instruments and notes, like the other data files of the library. The music of a theme lies in its theme's folder, effects lie in `assets/shared/`. A text file can be compared, reviewed and changed by hand. Standard MIDI files were rejected as sources: they are binary, and what they sound like depends on the player. If a person composes in a MIDI program, that change has to add an import.

The tool writes WAV files with 16 bits and 48,000 samples per second, music in stereo and effects in mono. The packed metadata lists them and gets a new version.

### Which sound when

The game decides after each tick, from the actions, the `Report` and the state before and after. The module gives a list of effects and knows neither Bevy nor a sound device. `shell.rs` plays the list. Tests read the list and need no device.

| Effect | When | What the player also sees |
|---|---|---|
| Skill | A skill is given or ended | The walker's picture |
| Refusal | Something is refused | The message with its sign |
| Spawn | A walker enters | The walker, and the count of active walkers |
| Crate | A crate is placed | The crate |
| Pour | Water is added | The water |
| Remove | The player removes ground | The hole |
| Splash | A walker starts to float | The paddling walker |
| Throw | The catapult fires | The arm, and the lamps |
| Break | The arm breaks a crate | The pieces, and a message |
| Rescue | A walker is rescued | Its picture, and the count |
| Loss | A walker is lost, whatever the cause | Its picture unless it left the level, and the count |

A walker that bobs at the surface would splash again and again. It therefore splashes once, and again only after it has stood on ground. The same effect starts at most once in 0.1 s, and at most 8 effects sound at once. Further ones are left out, because each has its picture.

**Rank.** Rescue, loss and refusal are heard first (decision 62). When 8 effects sound, one of these three replaces the oldest of lower rank. The replaced one should end without a click, for example with a fade of a few milliseconds. How is the programmer's choice.

### Controls

| Control | Key until the menu is built | Key afterwards |
|---|---|---|
| Sound | V: full, quiet, off, and full again | V: on or off. The volumes in the menu replace "quiet" |
| Music | B: on or off | B: volume 0, and back to the last one |

There are no buttons on the tool strip and no icons (decision 64). `add-game-menu` is built right after this change and brings control by mouse and separate volumes. Until then only the keys and `--mute` change the sound.

The two keys cover volume, mute and effects without music. Each change is named in the message. Both keys are free, also in the open changes: F2 belongs to `add-necromancer-mode` and P to `add-story-presentation`.

The game starts with full sound. The files are made so that full is comfortable at the desktop's normal volume, and the music stays well below the effects. While the player pauses or reads the help, music goes on. Effects follow ticks and refusals, so none starts by itself in a pause.

`--mute` starts with the sound off, in the same way as `--still` holds the colours. The volume is not kept after closing, because the game has no file for settings yet. `add-game-menu` adds one.

### Who does what

The `sound-designer` owns music, effects, mix, loudness, which sound plays when, and the synthesiser in the asset tool. The `gameplay-programmer` owns the playback in the game. `docs/studio.md` lists the files of both. The role of the sound designer did not exist yet when this change was proposed. The boss judges by ear, twice:

1. **The sketch:** 20 to 30 s of music and the effects for skill, rescue and loss, as WAV files.
2. **In the game:** the whole piece and all effects while playing.

The sketch gets at most two rounds. If the boss is still not content, composing stops and the question of a person who composes returns to the boss.

## Risks / Trade-offs

- **The composer cannot hear.** Checks find silence, clipping, a click at the repeat and wrong lengths, but not whether music is good. The sketch limits what is lost.
- **Originality cannot be proven by a tool.** The record names the author and states that no melody was taken from elsewhere. Whoever hears a likeness says so, and the passage is changed.
- **A piece that repeats can tire.** 60 to 90 s are a compromise with file size. The boss judges it over at least 10 minutes of play.
- **Cost on the TrimUI Smart Pro is not measured.** Adding up to 9 sounds together should be cheap, but which sound output the device offers a program is unknown. Its feasibility test has to show both.
- **ALSA becomes a system requirement on Linux.** The library `libasound.so.2` is needed to run, and its development files to build. The README must name both.
- **Desktop only.** The release build will include sound on Windows, but nobody has started the game on a real Windows yet.

## Open Questions

- **Does the hit on the crossbar need a sound?** For the sound designer. Since `rebuild-catapult` the arm hits a crossbar about half a second after Fire, and only the throw has a sound. Listen to the throw together with the final pictures of the catapult. A new effect needs an addition to the table "Which sound when" and to the specification.
