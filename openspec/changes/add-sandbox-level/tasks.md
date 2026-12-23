# Tasks

The boss accepted the physics spike with limits on 23 December 2026: see `docs/physics-spike/decision.md`. Group 4 needs the packed files of the asset library, which `tools/assets/README.md` says how to build.

## 1. Workspace

- [x] 1.1 Create the root Cargo workspace with `crates/sim` and `crates/game`, the toolchain pin, a committed lockfile and the 7-day release-age setting; verify that the four commands under "Checks" in `AGENTS.md` pass and that `cargo tree -p sim` lists no engine crate
- [x] 1.2 Add `deny.toml` and `docs/dependency-inventory.md`; verify that `cargo deny --locked check` passes and that every direct dependency is listed
- [x] 1.3 Answer the ADR 0140 checklist in `docs/assumptions.md`; verify that each item has evidence or a reason why it does not apply

## 2. Simulation base

- [x] 2.1 Implement the tick, actions, terrain, bodies, liquid and catapult in `crates/sim`; offer the two crates and refuse a placement that is not free; verify that tests for every scenario in the four specs in `openspec/specs/` pass, except the display scenarios, and tests for every scenario of "Crates on offer"
- [x] 2.2 Implement recording, exact playback and refusal of unsuitable files; verify with tests for every `input-replay` scenario except the automated level check

## 3. Walkers and skills

- [x] 3.1 Implement walking, turning, falling, impact death and rescue; verify with tests for those `walker-behaviour` scenarios, including the count at every tick
- [x] 3.2 Implement floating and drowning, with separate thresholds for entering and leaving the water; verify with the remaining `walker-behaviour` tests and a test at the waterline
- [x] 3.3 Implement dig, bridge and block; verify with tests for every `walker-skills` scenario that does not need a display

## 4. Sandbox level

- [x] 4.1 Build the level, population limits and reset in `crates/sim`; verify with tests for contents, limits and the reset hash
- [x] 4.2 Draw one walker, one piece of terrain with a dug edge, and the liquid from palette numbers in Bevy, with both palettes and cycling; verify by comparing screenshots with the previews of the asset tool on the boss's machine
- [x] 4.3 Implement the camera; verify with tests for every `level-view` scenario that does not need a display, and by scrolling to all four corners with keys and with the pointer
- [ ] 4.4 Implement display, pointer and keyboard input, tools and time controls in `crates/game`; verify by using each command once with the mouse and once with the keyboard
- [x] 4.5 Show walker highlighting, refusals, limits and counts without relying on colour alone; verify with a greyscale screenshot of each state
- [x] 4.6 Load the packed Lantern Falls library and the walker set that the game uses, show the catapult's angle and tension, name the build command when it is missing, and take the collision outlines from `assets/collision/`; verify with a test for the missing library, with pictures of the four catapult poses, and with the library's own `check`
- [x] 4.7 Remove a piece of scenery from the picture when the ground that carries it is dug away; verify with tests for both scenarios of "Scenery goes with its ground", for a hanging lantern, which stays, and for a boat afloat, which stays, in a small test scene of its own, because the boat of the sandbox lies on land
- [ ] 4.8 Keep the picture of a lost walker for its 75 ticks, fade it out and take it away; verify with a test for "Picture of a loss ends" for each of the two losses, and by looking at both fades on the boss's machine
- [x] 4.9 Show the word "Stopped" on the plate of the lost count; verify with tests for both scenarios of "Word for the lost count", and with a screenshot of the strip at real size in both colourways

## 5. Completion

- [ ] 5.1 Record a solution and add the automated level check; verify that it rescues at least 10 walkers and fails when the exit is enclosed
- [ ] 5.2 Rerun the repeatability, tick cost and display gates on the boss's machine with 100 active walkers, 20 of them digging; verify that `docs/sandbox-results.md` records each limit and result
- [ ] 5.3 Update `README.md` and `AGENTS.md` with the status and how to start the game; verify that the documented command starts it
- [ ] 5.4 (boss) Play the sandbox and state whether to continue, change direction or stop; verify that the answer and its date are recorded in `docs/sandbox-results.md`
