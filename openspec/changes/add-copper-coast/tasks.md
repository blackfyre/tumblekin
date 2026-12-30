# Tasks

The boss approved this change on 29 December 2026 (decision 111). Do not start before its place in the build order of `AGENTS.md` is reached, and before the changes that `proposal.md` names are archived. Do not start a round before the boss has answered the one before it. Work stays off `main` until section 5 is done.

## 1. Trial

- [ ] 1.1 Get the story writer's check of the toymaker and the props, and the game designer's check of everything that could look like ground, danger, a find or an exit; verify that each finding is resolved or listed for the boss
- [ ] 1.2 Set the palette and the first colourway, and paint one piece of ground of 512 × 512 art pixels with its edge; verify that "Quiet ground", "Order of lightness", "Contrast", "Back row stands out" and the flash limit pass
- [ ] 1.3 Add `--theme` to the game and remove what still expects one theme, also a theme without music; verify with a test for every scenario of "Theme art"
- [ ] 1.4 Mark out one view and draw what the picture got wrong, as `design.md` lists it; verify with a picture at real size with 100 Shibas, in colour and in grey
- [ ] 1.5 (boss) Judge the trial; verify that the answer and its date are recorded in `docs/game-brief.md`

## 2. Play

- [ ] 2.1 Paint ground, detail, edges, bridge and the ground that cannot be removed; verify the scenarios of "Terrain patterns" and "Terrain edges"
- [ ] 2.2 Paint liquid, spout and crates; verify "Liquid inputs" and "Outline of wooden crates"
- [ ] 2.3 Paint the way in and the way out; verify that both fit the contract and that the exit is the clearest moving light
- [ ] 2.4 Bring catapult and strip into this palette; verify every rule for their poses, lamps and states with `check`
- [ ] 2.5 (boss) Play the practice level in this theme; verify that the answer and anything to redraw are recorded

## 3. Background and props

- [ ] 3.1 Paint the background layers over their whole size; verify "Background stays behind" and pictures from three camera positions
- [ ] 3.2 Paint the scenery and place it in the dressing of the practice level. The toymaker is shown in a preview only, because that level has no story; verify every scenario of `copper-coast` that `check` or a test decides
- [ ] 3.3 (boss) Judge the world while scrolling, and the props at real size; verify that the answers and anything to redraw are recorded

## 4. Second colourway

- [ ] 4.1 Set the colours for Neon night; verify that no pixel changes and that every limit passes in both colourways and with moving colours off
- [ ] 4.2 (boss) Judge it; verify that the answer and its date are recorded

## 5. Completion

- [ ] 5.1 Run the checks in `AGENTS.md` in the root and in `tools/assets/`, then `build`, `check` and `preview`; verify that all pass, that each command stays within 10 seconds, and that the size it adds to a release is recorded in `docs/builds.md`
- [ ] 5.2 Play both recordings of the practice level and of `trial-swim` in this theme; verify that every state hash equals the one in Lantern Falls
- [ ] 5.3 Update the documents that the proposal names; verify that the inventory and the records list every asset, and that no document still says that this world is only drawn as a picture
