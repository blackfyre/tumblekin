# Tasks

The boss approved this change on 27 December 2026. Everything stays off `main` until round 5 is accepted. Do not start a round before the boss has answered the one before it. No source is regenerated from an old paint script, and no script of the trial is copied in: see "How the new sources come about" in `design.md`.

## 1. Round 1: colours

- [x] 1.1 Draw the views that `design.md` names from the game as it is; verify that the values under "Today" can be repeated within 2 steps, or correct `design.md`. Edge, pool and the picture behind the crowd differed, so "Measured" in `design.md` is corrected
- [x] 1.2 Add a command to `tools/assets/pixels.mjs` that puts the reference colours into every PNG of the theme; verify with a test that no pixel's number changes, and that a file with another order of entries is refused
- [x] 1.3 Add the measurements of "Order of lightness" and "Background darker than play" to `check`; verify with one passing and one failing sample for each of its four limits
- [x] 1.4 Set the colours for dusk and moonlight, and add the three paper entries at the end; verify that `check` reports 213 entries, that every contrast and flash rule passes, and that no range changed
- [x] 1.5 Repaint one area of 512 × 512 art pixels of the ground and mark out the sky and the cliff in flat areas; verify that the ramps are enough, or stop and give the boss the choice. They are enough: see "Result of round 1" in `design.md`
- [x] 1.6 Set colours in the middle between the old ones and the first set, after the boss's verdict of 27 December 2026: "new colors are too muted, wou should the middleground between the old and the new color sets"; verify that `check` passes with unchanged limits, and that `design.md` lists every place that is not at the exact middle
- [x] 1.7 (boss) Judge the middle set and compare it with both others. The answer of 27 December 2026: "Let's keep the most vibrant one the muted versions don't look as good". The old colours stay, both muted sets are rejected
- [x] 1.8 Set both colourways back to the old colours, and keep the muted sets in `colours/` as history; verify that every colour of the old set is the same as before this change, and list in `design.md` which limits it misses
- [ ] 1.9 (boss) Judge shapes and layout of the quiet valley in the vibrant colours, in a trial scene outside the repository, and decide on the limits that vibrant colours cannot meet; verify that both answers are recorded, that the specification and `check` follow them, and that `check` and the tests of the asset tool pass again. Then tell whoever carries `rebuild-catapult` that the colours are settled

## 2. Round 2: tool strip

- [ ] 2.1 Hand the table "Relations to other changes" to the producer; verify that round 3 of `refine-lantern-falls-art` is closed there and that each row is adopted or answered
- [ ] 2.2 Change the contract for icons, tags, blocks, plates and the card; and let `check` measure ink against the ground of each kind and state; verify with one passing and one failing sample, and that the old sizes fail
- [ ] 2.3 Change the layout in `crates/game/src/strip.rs` with flat shapes; verify with a test for every scenario of "Controls stay in view", "Messages stand on paper" and "Word for the lost count", with 14 and with 21 controls, at 640, 860, 960 and 1,720 art pixels
- [ ] 2.4 Draw every icon again in ink, and add the measurement of "Tool icons" to `check`; verify with one passing and one failing sample, and at least 3:1 against its ground in every state
- [ ] 2.5 Paint tags, blocks, plates, card and board; verify in a grey picture that the four states can be told apart, with a limit reached and with the pointer on a selected control
- [ ] 2.6 (boss) Name each icon without its label from the grey picture, then judge the strip in the game, and a picture with all 21 controls; verify that the answer and anything to redraw are recorded

## 3. Round 3: ground

- [ ] 3.1 Repaint `terrain.diggable` and `terrain.detail`; verify that the rules for seams, repeats and "Quiet ground" pass
- [ ] 3.2 Repaint the grown, cut and solid edges, the masonry and the bridge; verify the scenarios of "Terrain edges", and that both ground materials differ in grey
- [ ] 3.3 Look at hollows, far rims, deadly holes and mist in the new colours; verify that their tests pass and that the deadly gap can be told from the others in both colourways
- [ ] 3.4 (boss) Judge the ground, and decide whether to look for a person who draws pixel art; verify that the answers and anything to redraw are recorded

## 4. Round 4: background

- [ ] 4.1 Get the story writer's text for the tower, the cliff houses and the shore lamps, and the game designer's check that nothing looks like ground, danger or an exit; verify that every finding is resolved or listed for the boss
- [ ] 4.2 Repaint sky, glow, hills and lake in `background.backdrop`; verify that "Background darker than play" passes over the whole file, not only in the view of the practice level
- [ ] 4.3 Repaint tower, cliff and falls in `background.distant`; verify the rules "Background stays behind" and the flash limit
- [ ] 4.4 Repaint `background.near` with its openings; verify that no pixel cycles, and in pictures from three camera positions at both sizes that falls and pool stay free
- [ ] 4.5 (boss) Judge the background, also while scrolling in the game; verify that the answer and anything to redraw are recorded

## 5. Round 5: tree, props, water and crowd

- [ ] 5.1 Repaint the great tree, its branch and canopy, and the other scenery; verify every scenario of `lantern-falls-props` that `check` or a test decides
- [ ] 5.2 Repaint water, crates, hatch and exit; verify "Liquid inputs", "Outline of wooden crates" and that the exit is still the clearest moving light
- [ ] 5.3 Draw the crowd in two rows in `crates/game/src/painter.rs`; verify with a test for every scenario of "Crowd in two rows" and "Walkers with an order stand in front" that a test can decide, and that both recordings of the practice level and of `trial-swim` give the same state hashes
- [ ] 5.4 Get the game designer's check of the whole picture; verify that each finding is resolved or listed for the boss
- [ ] 5.5 (boss) Judge it in play: 100 Shibas, a single Shiba of the back row, and both colourways; verify that the answer and its date are recorded

## 6. Completion

- [ ] 6.1 Run the checks in `AGENTS.md` in the root and in `tools/assets/`, then `build`, `check` and `preview`; verify that all pass and that the previews were looked at
- [ ] 6.2 Measure the time for a picture with `crates/game/examples/frame_times.rs` before and after, at 3440 × 1440 and for a view of 1280 × 720, at least twice each; verify that the median grows by at most 10%, or report the miss with its cause
- [ ] 6.3 Measure drawing on the Smart Pro with `tools/stress/` when the device is at hand; verify that the numbers, or that they are missing, stand in `docs/builds.md`. This does not hold up the change
- [ ] 6.4 Update the documents that the proposal names, and take the screenshots again; verify that `docs/asset-inventory.md` and the records list every changed asset, and that no document still describes the old strip or background as the present one
