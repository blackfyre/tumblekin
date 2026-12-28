# Tasks

The boss approved this change on 23 December 2026. Nothing enters the project before `add-sandbox-level` is archived. The sample of 1.2 may be made earlier, outside the repository. Do not start a round before the boss has answered the round before it.

## 1. Round 1: ground

- [x] 1.1 Draw the pictures of the practice level as they are, with `crates/game/examples/pictures.rs`, outside the repository, and repeat the measurements in `design.md`; verify that each differs from the stated value by at most 0.005, or correct `design.md`
- [x] 1.2 Repaint one area of 512 × 512 px of `terrain.diggable` with its stones and roots, starting from the current PNG files; verify with `node tools/assets/pixels.mjs compare HEAD` that nothing else changed, and that `check` passes
- [x] 1.3 (boss) Judge the sample in the level at real size, in both colourways; verify that the answer and its date are recorded in `docs/game-brief.md`
- [x] 1.4 Finish `terrain.diggable` and `terrain.detail` in the accepted direction, and add the measurement of "Quiet ground" to `check`; verify with one passing and one failing sample, and that the rules for seams and repeats pass
- [x] 1.5 Add the back of hollows to `tools/assets/draw` with its distance in `theme.toml`, and load it in the game; verify with a test for each scenario of "Back of a hollow" and "Far rim", and that the recorded solution of the sandbox still plays with the same state hashes
- [x] 1.6 Repaint the side edges and the borders of the masonry; verify that the scenarios of "Terrain edges" pass and that both ground materials differ in the grey picture
- [x] 1.7 Move the great tree until no root hangs over the hollow, and set its neighbours clear of its door; verify in the picture, and with the tests for "Scenery goes with its ground"
- [x] 1.8 Find the cause of the dotted frame round the water at the start; verify with a test of the first picture if the drawing causes it, or report the cause to the producer if the level does
- [x] 1.9 Get the game designer's judgement of hollow, gap and masonry; verify that nothing new looks solid, diggable, dangerous or like an exit, and that each finding is resolved or listed for the boss
- [x] 1.10 (boss) Judge round 1 from the views before and after that `design.md` names; verify that the answer, its date and anything to redraw are recorded in `docs/game-brief.md`. The boss answered on 23 December 2026: "1, 2, 3: yes". The questions: (1) accept the new earth; (2) a look of its own for the bottomless gap; (3) slightly lighter edges for wooden crates. The packed queue stays as it is
- [x] 1.11 Draw deadly holes and the border of wooden crates as the boss chose; verify with a test for each scenario of "Deadly hole", "Still mist" and "Outline of wooden crates", with a test that the drawing and the simulation agree on the depth from which a fall kills, and in pictures at dusk, by moonlight and in grey

## 2. Round 2: depth

- [x] 2.1 Repaint cliff, falls, forest and the lower part of `background.distant`, starting from the current PNG; verify that `check` passes with the flash limit, that no cycle range changed, and that the cliff's spread of brightness is below that of the mountains in both colourways
- [x] 2.2 Agree the places on the empty stretch with the game designer, then add two or three existing pieces to the dressing; verify that none is higher than 12 cells and that a waiting crowd of 100 can be read in the grey picture. The designer had mushrooms and flowers swapped, and then accepted all three places on 23 December 2026 (see `design.md`)
- [x] 2.4 Add the marks `optional` and `still` to the contract and the asset tool, with `background.near` as the first asset that has them; verify with a test for each scenario of "Optional near layer" and "Near layer stays quiet" that `check` can decide, and that a theme without the layer passes
- [x] 2.5 Paint `background.near` for Lantern Falls and place it at 0.7 sideways; verify that it has no cycling entry, that two pictures of the same camera position have equal layers, and in pictures from three camera positions that it moves between `distant` and the level
- [x] 2.6 Measure the time for a picture with `frame_times --hidden` with and without the round, each at least twice, and note the load of the machine; verify that the numbers are in the report to the boss
- [x] 2.3 (boss) Judge round 2 from the same views; verify that the answer, its date and anything to redraw are recorded in `docs/game-brief.md`. The boss answered "Yes" on 23 December 2026 (decision 72). Nothing has to be redrawn

## 3. Round 3: tool strip

Starts after section 2 of `add-game-menu`, which changes the buttons: see "Room" in `design.md`.

**Waits:** on 27 December 2026 the boss accepted the quiet valley as the new direction for the pictures (decision 91 in `docs/game-brief.md`). This round does not start until a plan for that direction is approved. It is being written as `repaint-quiet-valley` (decision 94).

- [ ] 3.1 Read what the boss has decided about `docs/skill-catalogue.md` by then; verify that the number of tools fits the layout, or tell the producer before drawing
- [ ] 3.2 Redraw the icons that `design.md` names, and add the measurement of "Tool icons" to `check`; verify with one passing and one failing sample, and that icons still have at least 3:1 against their slot
- [ ] 3.3 Repaint `hud.slot` and `hud.strip`; verify that the four states can be told apart in a grey picture, with the pointer on a button and with a limit reached
- [ ] 3.4 Change the layout in `crates/game/src/strip.rs` and draw the lines between groups; verify with tests for every scenario of "Controls stay in view", including 21 controls at 960 px, and for both scenarios of "Word for the lost count"
- [ ] 3.5 (boss) Name each icon without its label from the grey picture, then judge round 3 at 3440 × 1440 and 1920 × 1080; verify that the answer, its date and anything to redraw are recorded in `docs/game-brief.md`

## 4. Completion

- [ ] 4.1 Run the four commands under "Checks" in `AGENTS.md` in the root and in `tools/assets/`, then `build`, `check` and `preview`; verify that all pass and that the previews were looked at
- [ ] 4.2 Measure the time for a picture with `crates/game/examples/frame_times.rs` before and after; verify that the display gate of `add-sandbox-level` still passes
- [ ] 4.3 Update the records beside the changed assets, the measurements in `assets/README.md`, `docs/asset-inventory.md` and `docs/screenshots/`; verify that every changed asset is listed and that no walker source differs from the start of this change
