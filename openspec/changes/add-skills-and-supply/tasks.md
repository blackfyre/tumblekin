# Tasks

The boss approved this change on 23 December 2026. Do not start before `add-sandbox-level` is archived. Do not archive this change before `refine-lantern-falls-art` and then `repaint-quiet-valley` are archived: see "Archive order" in `proposal.md`. Each section ends with something to play, and the next one starts after the boss has played it or has said to go on. "Pictures in all sets" means the states of that step from `design.md` in all four walker sets, added to `assets/contract.toml` and `docs/asset-inventory.md`. From section 3 on, the Shiba pictures are drawn after round 6 of `repaint-quiet-valley`: see "Pictures" in `design.md`.

## 1. Swim, with tiring

- [x] 1.1 Try in a test whether a swimming body holds 15 cells per second in calm liquid and gets out at a bank 4 cells high; verify with 10 starting places, and stop and report if fewer than 9 succeed. Done on 23 December 2026: 10 of 10. The code is a trial outside the project, so nothing of Swim is built. Results: "The Swim trial" in `design.md`
- [ ] 1.2 Add learnt skills and Swim; verify with tests for every scenario of "Skill assignment" and "Swim". Swim is built. Scenarios that need another new skill wait for it. Both scenarios of "Swimmers and liquid" in `liquid-dynamics` have tests
- [ ] 1.3 Add tiring; verify with tests for every scenario of "Tiring", "Drowning", "Sandbox contents" and "The catapult always winds itself again". Built. "Drop from the ledge" is tested with Soft landing too, since 31 December 2026
- [x] 1.4 Play the recorded solution of the practice level; verify that at least 10 walkers are rescued, or record it again. Done on 23 December 2026: it rescues 15, so it was not recorded again
- [x] 1.5 Draw the pictures in all sets, the icon and the sign for Swim; verify with `build`, `check` and `preview` of the asset tool. Drawn on 23 December 2026
- [ ] 1.6 Add the button, the key, the help line, the picture of tiring and the sign; verify with tests for every scenario of "Learnt skills can be seen" and "Tiring can be seen". Built. "Highlighted walker" is tested with Swim alone and waits for Climb. Since 31 December 2026 it is tested with Swim and Soft landing
- [x] 1.7 Add the start option and `trial-swim`, first without numbers; verify with tests for every scenario of "Trial levels" that does not need the supply. Done on 23 December 2026. The game does not keep to the supply yet: that is task 2.1
- [ ] 1.8 Get the line on tiring for `docs/story/shiba.md` from the story writer; verify that it contradicts no rule here
- [x] 1.9 (boss) Play `trial-swim` and the practice pool, and judge the 10 seconds; verify that the answer and its date are recorded. The boss answered on 31 December 2026: 10 seconds feel right (decision 155)

## 2. Supply, Clear all and the strip

- [x] 2.1 Add the supply to levels, the state hash and refusals; verify with tests for every scenario of "Supply of a level" and "What uses one up". Also end the staying in the bucket when no shot is left, in `Catapult::keeps`: verify with a test for the scenario "No shot left" of `launch-mechanics`, which `rebuild-catapult` handed over on 27 December 2026. Done on 31 December 2026. Recorded games of the practice level and the reference scene keep every state hash. Those of `trial-swim` have new hashes and the same course: see "Supply and Clear all" in `docs/sandbox-results.md`
- [x] 2.2 Show the numbers; verify with tests for every scenario of "Numbers can be seen", and with a greyscale screenshot. Done on 31 December 2026. `crates/game/examples/strip_pictures.rs` writes the pictures, also in grey
- [x] 2.3 Add Clear all with its icon; verify with tests for every scenario of `clear-all`. Done on 31 December 2026, with a requirement and three scenarios more: see "Clear all" in `design.md`
- [x] 2.4 Lay out the strip, after section 2 of `add-game-menu` and round 2 of `repaint-quiet-valley`; verify with tests for every scenario of "Controls stay in view" and "Rows of the tool strip", with 21 controls at 960 and 1,720 art pixels. Done on 31 December 2026: one row at both widths, which ends at 955 of 960
- [x] 2.5 Hand the section "Stepping with a gamepad" to whoever carries `add-gamepad-controls`; verify that its specification has the additions, or that the producer has recorded why not. Done on 31 December 2026: the additions are in the specification and the design of `add-gamepad-controls`
- [x] 2.6 (boss) Play `trial-swim` with its numbers, and end it with Clear all; verify that the answer and its date are recorded. The boss played it on 31 December 2026: Clear all feels right (decision 154), and the number left has to be larger than the key (decision 153). That was built on the same day: see "Room in the tool strip" in `design.md`

## 3. Soft landing

- [x] 3.1 Add the skill and `trial-soft-landing`; verify with tests for every scenario of "Soft landing" and with the solution of the level. Before that, measure how far a shot carries walkers with Soft landing, and put the result into "Shot over level ground" in place of 75 to 260 cells, which was the old catapult. Without Soft landing the new one throws them 148 to 205 cells: see `docs/tools.md`. Done on 31 December 2026: 161 to 226 cells, so the scenario says 160 to 230. See "Soft landing" in `docs/sandbox-results.md`
- [x] 3.2 Draw the pictures in all sets, the icon and the sign; verify with `build`, `check` and `preview`. Done on 31 December 2026, after the boss had chosen the scarf (decision 156). The hoppers have a striped beach cloth, the newts a bell-flower and the travellers their own cloak. The contract requires the picture in every set
- [x] 3.3 (boss) Play it; verify that the answer and its date are recorded. The boss answered on 31 December 2026 (decisions 156 to 159)

## 4. Tunnel

- [x] 4.1 Add the skill and `trial-tunnel`; verify with tests for every scenario of "Tunnel" and with the solution of the level. Done on 31 December 2026. See "Tunnel" in `docs/sandbox-results.md`
- [x] 4.2 Draw the pictures in all sets and the icon; verify with `build`, `check` and `preview`. Done on 31 December 2026, after the boss had confirmed the paws (decision 160). The icon was drawn again, and the boss chose the Shiba at a wall (decisions 161 and 164), and the sign for a walker on its way was added. The contract requires the picture in every set
- [x] 4.3 (boss) Play it; verify that the answer and its date are recorded. The boss answered on 31 December 2026 (decisions 160 to 164)

## 5. Climb

- [ ] 5.1 Add the skill and `trial-climb`; verify with tests for every scenario of "Climb" and with the solution of the level
- [ ] 5.2 Draw the icon and the sign, and check `walker.climb` of step 1 on a high wall; verify with `build`, `check` and `preview`
- [ ] 5.3 (boss) Play it, also with Swim in the practice pool; verify that the answer and its date are recorded

## 6. Jump

- [ ] 6.1 Add the skill and `trial-jump`; verify with tests for every scenario of "Jump" and "Jumping walker in the air", and with the solution of the level. Add a scenario for a walker that jumps out of the bucket, which is a wanted way out without a shot
- [ ] 6.2 Draw the pictures in all sets and the icon; verify with `build`, `check` and `preview`
- [ ] 6.3 (boss) Play it, and judge whether the walker should wait for the edge; verify that the answer and its date are recorded

## 7. Gather

- [ ] 7.0 (game designer) Design `trial-gather` without a catapult, for the table "Trial levels" in `design.md`; verify that the level cannot be solved without Gather, and that the boss has seen the design before 7.1 starts
- [ ] 7.1 Add the skill and `trial-gather`; verify with tests for every scenario of "Gather" and "End of a gathering", and with the solution of the level
- [ ] 7.2 Draw the pictures in all sets and the icon; verify with `build`, `check` and `preview`, and with a picture of 100 walkers, 30 of them held
- [ ] 7.3 (boss) Play it; verify that the answer and its date are recorded

## 8. Push

- [ ] 8.1 Add the skill and `trial-push`; verify with tests for every scenario of "Push" and "What a push does", and with the solution of the level. Add a scenario for a walker that is pushed out of the bucket, which is a wanted way out without a shot
- [ ] 8.2 Draw the pictures in all sets and the icon; verify with `build`, `check` and `preview`
- [ ] 8.3 (boss) Play it; verify that the answer and its date are recorded

## 9. Completion

- [ ] 9.1 Prove exact playback with all ten skills, supply and Clear all; verify with the repeatability test, with 1 and 16 threads
- [ ] 9.2 Measure the tick with 100 walkers that use all skills, 30 crates and 5,000 particles; verify that the limits of `simulation-timestep` hold, and record the values in `docs/sandbox-results.md`
- [ ] 9.3 Change the sheets in `docs/tools.md` from proposed to built, with the numbers as built; verify that each agrees with its constant
- [ ] 9.4 Run the checks in `AGENTS.md`, and have the change reviewed, because it changes walker states and the replay; verify that all pass and that no blocking finding is open
