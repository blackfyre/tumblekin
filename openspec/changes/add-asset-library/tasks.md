# Tasks

## 1. Direction

- [x] 1.1 Build options pages with at least three directions in indexed pixel art; verify that every control works in Chrome and Firefox without a console error
- [x] 1.2 (boss) Choose the themes, the first one and its colourways; verify that the choice and its date are recorded in `docs/game-brief.md`
- [x] 1.3 Revise this change to match the choice, with the theme contract, scales, reserved numbers and ranges; verify with `openspec validate --all --strict --no-interactive`

## 2. Tool

- [ ] 2.1 Create the `tools/assets/` workspace with the toolchain pin, committed lockfile, 7-day release-age setting and a README that justifies each direct dependency; verify that the four commands under "Checks" in `AGENTS.md` pass
- [ ] 2.2 Add the palette crate, copied from `palette-wallpapers` with its MIT notice and commit; verify with tests for forward, reverse, step, smooth and driven ranges, and for a cycle time of 30 days
- [ ] 2.3 Read the contract, records, palettes, colourways, outlines and the inventory, and refuse faulty ones; verify with one passing and one failing sample for each `asset-sources` and `asset-themes` scenario that needs no running game, except the review of originality
- [ ] 2.4 Pack the shared assets and each theme, write palettes, metadata and `docs/assets.md`, and replace old output only after success; verify with tests for unchanged indices, page limits, a build in two processes with equal bytes, and a faulty source that leaves the old output unchanged

## 3. Checks and previews

- [ ] 3.1 Check pivots, agreement with outlines, contrast over a whole cycle, and flashes; verify with one passing and one failing sample for each
- [ ] 3.2 Check silhouettes, terrain seams, repeats and edges, and the liquid disc at rest; verify with one passing and one failing sample for each
- [ ] 3.3 Draw the asset sheet, the palette sheet, the crowd, the whole level, one screen and the cycling page from the packed files; verify with a test that counts 100 walkers and finds every state

## 4. Shared assets and Lantern Falls

- [ ] 4.1 Fill the contract, the collision outlines, and the palette with dusk and moonlight, and merge ramps until at least 40 entries are free; verify that `check` passes and that a side-by-side picture with the options page's palette is recorded
- [ ] 4.2 Draw the 27 shared assets; verify that `check` passes for them
- [ ] 4.3 Draw the 12 walker states; verify that `check` passes and that the measured silhouette differences are recorded in `assets/README.md`
- [ ] 4.4 Draw the terrain patterns, detail and edges, and set the liquid; verify that `check` passes and that a preview shows a dug hole of irregular shape
- [ ] 4.5 Draw the catapult, crates, hatch, exit, spout, tool strip, background and effect; verify that `check` passes for them
- [ ] 4.6 Draw the 15 pieces of scenery and dress the sandbox scene; verify that `check` passes and that the level preview shows each piece

## 5. Completion

- [ ] 5.1 Compare every group with the originality rule and record the date; verify that no record lacks it
- [ ] 5.2 Run the completeness check and time `build` and `check` on the boss's machine; verify that all inventory entries exist and that each command takes at most 10 seconds
- [ ] 5.3 Get one independent review of the format, the checks and the proof pictures, and resolve its valid findings; verify that `check` and all tests pass afterwards
- [ ] 5.4 Update `README.md` and `AGENTS.md` with the library, its commands and its status; verify that each documented command runs
- [ ] 5.5 (boss) Judge the level, the crowd at real size and the cycling page; verify that the answer, its date and any art to redraw are recorded in `docs/game-brief.md`

The scenarios about pausing, the cycle clock, change of walker state, reduced motion at start and state hashes need a running game. `add-sandbox-level` verifies them.
