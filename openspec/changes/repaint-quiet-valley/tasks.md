# Tasks

The boss approved this change on 27 December 2026. The boss approved its changes of 29 December 2026 on that day (decision 107). Everything stays off `main` until rounds 5 and 6 are accepted. Do not start a round before the boss has answered the one before it. Round 6 is the exception: it starts after round 2, may run beside rounds 3 and 4, and ends before round 5 is judged. No source is regenerated from an old paint script, and no script of the trial is copied in: see "How the new sources come about" in `design.md`.

## 1. Round 1: colours

- [x] 1.1 Draw the views that `design.md` names from the game as it is; verify that the values under "Today" can be repeated within 2 steps, or correct `design.md`. Edge, pool and the picture behind the crowd differed, so "Measured" in `design.md` is corrected
- [x] 1.2 Add a command to `tools/assets/pixels.mjs` that puts the reference colours into every PNG of the theme; verify with a test that no pixel's number changes, and that a file with another order of entries is refused
- [x] 1.3 Add the measurements of "Order of lightness" and "Background darker than play" to `check`; verify with one passing and one failing sample for each of its four limits
- [x] 1.4 Set the colours for dusk and moonlight, and add the three paper entries at the end; verify that `check` reports 213 entries, that every contrast and flash rule passes, and that no range changed
- [x] 1.5 Repaint one area of 512 × 512 art pixels of the ground and mark out the sky and the cliff in flat areas; verify that the ramps are enough, or stop and give the boss the choice. They are enough: see "Result of round 1" in `design.md`
- [x] 1.6 Set colours in the middle between the old ones and the first set, after the boss's verdict of 27 December 2026: "new colors are too muted, wou should the middleground between the old and the new color sets"; verify that `check` passes with unchanged limits, and that `design.md` lists every place that is not at the exact middle
- [x] 1.7 (boss) Judge the middle set and compare it with both others. The answer of 27 December 2026: "Let's keep the most vibrant one the muted versions don't look as good". The old colours stay, both muted sets are rejected
- [x] 1.8 Set both colourways back to the old colours, and keep the muted sets in `colours/` as history; verify that every colour of the old set is the same as before this change, and list in `design.md` which limits it misses
- [x] 1.9 (boss) Judge the new drawings and the strip in the vibrant colours, and decide on the limits that vibrant colours cannot meet. The answer of 29 December 2026: "Yes to all four" (decisions 103 and 104). The drawings and the strip are accepted, and the sky may be brighter than the Shibas
- [x] 1.10 Rewrite the brightness check as "What stays clearest" in `design.md` says: remove both limits on the background, add "Back row stands out", and report the edge over the ground as a notice until task 3.1; verify with one passing and one failing sample for each limit, that a sky of lightness 98 passes, and that `check` and all tests of the asset tool pass again
- [x] 1.11 Keep the last three free palette entries for the red wheels, and hand the two lists of text in `design.md` to whoever carries `rebuild-catapult` and `add-necromancer-mode`; verify that each point is adopted there or answered. Both lists were adopted on 29 December 2026, that for `rebuild-catapult` on its own branch

## 2. Round 2: tool strip

- [ ] 2.1 Take in `main`, then hand the table "Relations to other changes" to the producer; verify that round 3 of `refine-lantern-falls-art` is closed there and that each row is adopted or answered. `main` was taken in on 29 December 2026, after round 2 was built. Round 3 is closed there, and the rows of `add-game-menu`, `add-skills-and-supply`, `rebuild-catapult` and `add-necromancer-mode` are adopted, as is the point for `add-gamepad-controls`. Still open: section 4 of `refine-lantern-falls-art`
- [x] 2.2 Change the contract for icons, tags, blocks, plates and the card; and let `check` measure ink against the ground of each kind and state; verify with one passing and one failing sample, and that the old sizes fail
- [x] 2.3 Change the layout in `crates/game/src/strip.rs` with flat shapes; verify with a test for every scenario of "Controls stay in view", "Messages stand on paper" and "Word for the lost count", with 14 and with 21 controls, at 640, 860, 960 and 1,720 art pixels
- [x] 2.4 Draw every icon again in ink, and add the measurement of "Tool icons" to `check`; verify with one passing and one failing sample, at least 3:1 against its ground in every state, and that Dig shows a spade and Remove a pickaxe
- [x] 2.5 Paint tags, blocks, plates, card and board; verify in a grey picture that the four states can be told apart, with a limit reached and with the pointer on a selected control
- [x] 2.6 (boss) Name each icon without its label from the grey picture, then judge the strip in the game, and a picture with all 21 controls; verify that the answer and anything to redraw are recorded. On 30 December 2026 the boss accepted the strip and kept dark ink (decisions 112 and 113), and named the icons: "a leaky bucket, dig, restart, catapult, swim, play, stop, stairs, hamburger menu, dunno, stop, home, pause". The producer reads this, 13 names for 14 icons, as one tick passed over: see "Names of the icons" in `docs/game-brief.md`. Crate, Remove and Spawn were drawn again, and the boss chose between two versions of each on the same day (decision 114). The icon for one tick got no name from the boss and stays as it is

## 3. Round 3: ground

- [x] 3.1 Repaint `terrain.diggable` and `terrain.detail`, and let `check` fail again when the edge is less than 15 lighter than the ground; verify that this rule and those for seams, repeats and "Quiet ground" pass in both colourways. The edge is 19.2 lighter at dusk and 19.2 by moonlight, and the ground spreads by 0.074 and 0.063
- [x] 3.2 Repaint the grown, cut and solid edges, the masonry and the bridge; verify the scenarios of "Terrain edges", and that both ground materials differ in grey
- [x] 3.3 Look at hollows, far rims, deadly holes and mist in the new colours; verify that their tests pass and that the deadly gap can be told from the others in both colourways
- [x] 3.4 (boss) Judge the ground, and decide whether to look for a person who draws pixel art; verify that the answers and anything to redraw are recorded. On 30 December 2026 the boss accepted the ground and its calm, with few roots and buried finds, and decided not to look for a person (decisions 118 to 120). Nothing is to be redrawn

## 4. Round 4: background

- [x] 4.1 Get the story writer's text for the tower, the cliff houses and the shore lamps, and the game designer's check that nothing looks like ground, danger or an exit; verify that every finding is resolved or listed for the boss. Every finding is resolved. The boss accepted three points of the story and left one open (decisions 131 and 132): see "Result of round 4" in `design.md`
- [x] 4.2 Repaint sky, sun, moon, hills and lake in `background.backdrop`; verify that "Contrast" and "Back row stands out" pass, and in a grey picture of 100 walkers in front of the sun and of the moon that nobody who is uncovered is lost. Walkers have at least 3.9:1 and the back row 3.3:1. The picture has the old Shibas in one row
- [x] 4.3 Repaint tower, cliff and falls in `background.distant`; verify the rules "Background stays behind" and the flash limit. Rock, bushes and buildings spread by 0.053 at dusk and 0.049 by moonlight, less than the ground with 0.059 and 0.051
- [x] 4.4 Repaint `background.near` with its openings; verify that no pixel cycles, and in pictures from three camera positions at both sizes that falls and pool stay free
- [x] 4.5 (boss) Judge the background, also while scrolling in the game; verify that the answer and anything to redraw are recorded. The boss accepted it on 30 December 2026 (decisions 129 to 132). Nothing is to be redrawn

## 5. Round 5: tree, props, water and crowd

- [x] 5.1 Repaint the great tree, its branch and canopy, and the other scenery; verify in pictures of the practice level that the tree hides neither the hatch nor the ledge, and every scenario of `lantern-falls-props` that `check` or a test decides
- [x] 5.2 Repaint water, crates, hatch and exit; verify "Liquid inputs", "Outline of wooden crates" and that the exit is still the clearest moving light
- [x] 5.3 Draw the crowd in two rows in `crates/game/src/painter.rs`; verify with a test for every scenario of "Crowd in two rows" and "Walkers with an order stand in front" that a test can decide, and that both recordings of the practice level and of `trial-swim` give the same state hashes. A digging Shiba in front and in full light is what the smaller face and belly of `walker.dig` rely on ("What stays clearest" in `design.md`)
- [x] 5.4 Get the game designer's check of the whole picture; verify that each finding is resolved or listed for the boss
- [ ] 5.5 (boss) Judge it in play: 100 Shibas, a single Shiba of the back row, and both colourways; verify that the answer and its date are recorded

## 6. Round 6: Shibas

- [x] 6.1 Draw `walker.walk`, `walker.dig` and `walker.block` at the game's size; verify with `check`, and with a picture at real size of 100 walkers in both lights, in colour and in grey. Drawn on 30 December 2026. Two of the set's own colours, `walker-main` and `walker-shade`, moved towards orange in both lights, so the 13 old states have the new coat too
- [x] 6.2 (boss) Judge these three before the rest is drawn; verify that the answer and its date are recorded. Accepted on 30 December 2026, with a blocking Shiba that holds no boards (decisions 115 and 116)
- [x] 6.3 Draw the other 13 states; verify with `check` that every frame count, pivot, outline, rim and the 15% between states hold, and that no contract value and no collision outline changed. Drawn on 30 December 2026. The closest two states, `walker.stand` and `walker.walk`, are 20% apart
- [x] 6.4 Get the story writer's check of loss, water and scarf against `docs/story/shiba.md`; verify that each finding is resolved or listed for the boss. Checked twice on 30 December 2026: everything that broke the text is drawn again, and "collar" may stay in the texts. Two matters of taste are for the boss: a tired Shiba can look cross, and a Shiba lost in the water has a flat underside
- [x] 6.5 Play both recordings of the practice level and of `trial-swim`; verify that every state hash is unchanged. On 30 December 2026 every tick had the same hash with the old and the new pictures
- [ ] 6.6 (boss) Name each state from a picture at real size without words, then judge the crowd in play; verify that the answer and anything to redraw are recorded. On 30 December 2026 the boss accepted the new Shibas with changes, and named the states from still pictures (decisions 126 to 128). Open: the boss names `walker.rescued`, `walker.drown`, `walker.walk`, `walker.fall`, `walker.recover`, `walker.tired`, `walker.thrown` and `walker.float` again, and `walker.swim`, `walker.block`, `walker.climb` and `walker.lost-in-water` after their correction, all in motion and in their real place. Corrected on the same day, with a new check by the story writer and the same state hashes: the face of `walker.tired`, the underside of `walker.lost-in-water`, the neck of `walker.swim`, the arms of `walker.block`, `walker.climb`, `walker.drown`, `walker.float` and `walker.thrown`, and the flat key of `walker.walk`, `walker.dig` and `walker.block`. Before the boss names them, `walker.drown`, `walker.float`, `walker.recover`, `walker.thrown`, `walker.fall`, `walker.rescued` and `walker.tired` were drawn again, because the producer expected them to fail. A reader who knew nothing about the states then named all 12 from frames of the game. After that the story writer had `walker.drown` and `walker.recover` corrected, and a second reader named both. The crowd in play is also still to be judged

## 7. Completion

- [ ] 7.1 Run the checks in `AGENTS.md` in the root and in `tools/assets/`, then `build`, `check` and `preview`; verify that all pass and that the previews were looked at
- [ ] 7.2 Measure the time for a picture with `crates/game/examples/frame_times.rs` before and after, at 3440 × 1440 and for a view of 1280 × 720, at least twice each; verify that the median grows by at most 10%, or report the miss with its cause
- [ ] 7.3 Measure drawing on the Smart Pro with `tools/stress/` when the device is at hand; verify that the numbers, or that they are missing, stand in `docs/builds.md`. This does not hold up the change
- [ ] 7.4 Update the documents that the proposal names, and take the screenshots again; verify that `docs/asset-inventory.md` and the records list every changed asset, and that no document still describes the old strip or background as the present one
