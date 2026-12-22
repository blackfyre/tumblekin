# Tasks

Groups 2 and 3 do not depend on the visual direction. Do not start group 4 or 5 before task 1.2 is done.

## 1. Direction

- [ ] 1.1 Read the design system and build the options page with at least three directions; verify that every control works in Chrome and Firefox without a console error
- [ ] 1.2 (boss) Choose a direction, its settings and the first colourways; verify that the choice and its date are recorded in `docs/game-brief.md`
- [ ] 1.3 Revise this change to match the choice, including the art form if it is pixel art; verify with `openspec validate --all --strict --no-interactive`

## 2. Tool

- [ ] 2.1 Create the `tools/assets/` workspace with the toolchain pin, committed lockfile, 7-day release-age setting and a README that justifies each direct dependency; verify that the four commands under "Checks" in `AGENTS.md` pass
- [ ] 2.2 Read records, roles, colourways, outlines and the inventory, and refuse faulty ones; verify with one passing and one failing sample for each `asset-sources` scenario except the review of originality
- [ ] 2.3 Draw sources at each density and pack them; verify with tests for padding, page limits, equal layout across colourways, and a build in two processes with equal bytes
- [ ] 2.4 Write the metadata, `runtime.json` and `docs/assets.md`, and replace old output only after success; verify with tests for metadata lookup and for a faulty source that leaves the old output unchanged

## 3. Checks and previews

- [ ] 3.1 Check pivots, agreement with outlines, and contrast, including walkers under liquid; verify with one passing and one failing sample for each
- [ ] 3.2 Check silhouettes, texture seams and the liquid disc at rest; verify with one passing and one failing sample for each
- [ ] 3.3 Draw the asset sheet and the crowd preview; verify with a test that counts 100 walkers and finds every state

## 4. First assets

- [ ] 4.1 Fill `roles.toml` and the chosen colourways from the design system, and mark each extension with its reason; verify that `check` passes and that every token named exists in the design system
- [ ] 4.2 Draw `walker.walk`, `walker.dig`, `walker.block` and `walker.thrown`, the three terrain textures and the liquid inputs; verify that `check` passes for these assets
- [ ] 4.3 Compare the measured silhouette differences with the 15% limit; verify that the values are recorded in `assets/README.md`
- [ ] 4.4 (boss) Judge the crowd preview at real size; verify that the answer, its date and any states to redraw are recorded in `docs/game-brief.md`

## 5. Complete library

- [ ] 5.1 Draw the remaining walkers, the catapult, the entrance and exit, the crates, the background and the effect; verify that `check` passes for these groups
- [ ] 5.2 Draw the icons, HUD, cursors and marker, and record any reuse from the Blackfyre icon pack with its hash and licence; verify that `check` passes for these groups
- [ ] 5.3 Compare every group with the originality rule and record the date; verify that no record lacks it
- [ ] 5.4 Run the completeness check and time `build` and `check` on the boss's machine; verify that all inventory entries exist and that each command takes at most 10 seconds
- [ ] 5.5 Update `README.md` and `AGENTS.md` with the library, its commands and its status; verify that each documented command runs

## Workflow follow-up

- Ask the boss whether `add-sandbox-level` should show this library or keep placeholder art. If it should, revise that change to load the files, draw terrain and liquid from the inputs in design.md, and take its sizes from the outline files. That revision verifies the scenarios about pausing, change of walker state and state hashes, which need a running game.
