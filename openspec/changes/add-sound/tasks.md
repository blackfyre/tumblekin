# Tasks

The boss approved this change on 23 December 2026. Section 1 needs no code of the game and can start. Do not start section 3 before `add-sandbox-level` is complete.

## 1. The sketch first

- [x] 1.1 Add the synthesiser and the note format to the asset tool, with the checks for form and clean sound; verify with tests for every scenario of `sound-sources`
- [x] 1.2 Compose a sketch of 20 to 30 s for Lantern Falls and the effects for skill, rescue and loss. The sketch may be shorter than the limit for music until 2.1; verify that the build writes them and that every other check passes
- [x] 1.3 (boss) Listen to the sketch and the three effects in an ordinary player, and judge the mood, the sound of the 1980s and the loss; verify that the answer and its date are recorded. After two rounds without a yes, stop and ask who composes

## 2. The whole set

- [x] 2.1 Compose the whole piece and the other eight effects, with their records; verify with `build` and `check` of the asset tool, and that all sound files together take at most 20 MB
2.2 Dropped on 23 December 2026 (decision 64): the sound has no buttons on the strip, so it needs no icons

## 3. Game

- [x] 3.1 (boss) Allow the system package `alsa-lib-devel`; verify that `pkg-config --modversion alsa` prints a version
- [x] 3.2 Switch on `bevy_audio`, add its reason to `docs/dependency-inventory.md` and `libasound2-dev` to the Linux job of the release build; verify that `cargo deny --locked check` passes and that `cargo tree -p sim` lists no crate for sound
- [x] 3.3 Load and check the packed sound files; verify with tests for a missing, a damaged and an oversized file
- [x] 3.4 Decide the effects of each tick in a module without Bevy; verify with tests for every scenario of "Effects" and "No flood of effects"
- [ ] 3.5 Play music and effects in the shell; verify with tests for "Music" that need no device, by starting the game without a sound device, and by ear that the repeat has no gap
- [ ] 3.6 Add the keys V and B, their messages and `--mute`, without buttons on the strip; verify with tests for every scenario of "Volume and mute", and by using each key once. Control by mouse comes with `add-game-menu`
- [x] 3.7 Prove that sound does not affect the simulation; verify with a test for "Same inputs with and without sound"
- [x] 3.8 Give rescue, loss and refusal their rank; verify with tests for every scenario of "Important effects first"
- [x] 3.9 Say when there is no working sound device, once and on the options page, which `add-game-menu` has built; verify with tests for every scenario of "Missing sound is said" and "Sound may be missing", and by starting the game once without a device. Record in `design.md` whether a device that disappears during play can be noticed

## 4. Completion

- [x] 4.1 Describe the controls on the help page and in `README.md`, with what ALSA needs to build and to run; verify that both name the same keys
- [ ] 4.2 Measure the processor time of the sound thread and the cost of a tick with sound; verify that both limits hold, and record the values in `docs/sandbox-results.md`
- [ ] 4.3 Run the checks in `AGENTS.md`; verify that all pass
- [ ] 4.4 Go through the table of effects with the sound off; verify that each of the eleven events can be seen
- [ ] 4.5 (boss) Play for at least 10 minutes with sound, then with effects only and with the sound off, and judge the music, the effects and their loudness; verify that the answer and its date are recorded
