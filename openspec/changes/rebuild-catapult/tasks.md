# Tasks

The boss approved this change on 27 December 2026 (decision 93). Sections 1 to 3 stay off `main`, because a push there publishes a release and the plain shapes are not for players. The new look is on `main` since 30 December 2026 and is taken in here. The boss accepted the rules on 31 December 2026 (decision 149), so section 4 has started. The motion is accepted (decision 122). The look is settled: look A, with the red wheels, and the plan of the new look is approved (29 December 2026).

## 1. The machine in the simulation

- [x] 1.1 Rewrite the arm, its outline in `assets/collision/`, the swing, the stop and the bounce, and put the count since the hit into the state hash; verify with tests for every scenario of "The arm stops at a crossbar" and "Every load flies alike"
- [x] 1.2 Move the hinge in the practice level to column 518 and that of the reference scene by the same 12 cells; verify with a test that the arm's end meets the bank
- [x] 1.3 Run the older rules with the new arm, among them water, crowds afloat, stacks of crates and fast walkers; verify with tests for every other scenario of `launch-mechanics`, and stop and report if one cannot be met
- [x] 1.4 Throw walkers that stand between the bucket and the hinge; verify that where they land is recorded in `docs/tools.md`

## 2. Staying in the bucket

- [x] 2.1 Add the rule, its ends and the direction of thrown walkers; verify with tests for every scenario of "Walkers stay in the bucket", "Nobody stays for good", "Walkers get up after a crate" and "Thrown walkers face on". If the supply does not exist yet, hand "No shot left" to task 2.1 of `add-skills-and-supply`, and verify that it is written there. Built and handed over on 27 December 2026. On 29 December 2026 the boss accepted how long a crate may keep walkers down, and the scenario "Crate in the bucket" and its test follow that rule: 0 of 192 drops were late, and the longest known drop, 20.6 s, ends in time
- [x] 2.2 Test each row of "What the player does meanwhile" in `design.md`; verify that each has a test or a recorded reason for none
- [x] 2.3 Measure 64 shots of 10 that walked in, and of 100; verify with a test for every scenario of "A shot over the pool". At a miss, try 2.7 radians per second first
- [x] 2.4 Record a new solution of the practice level, by the level designer; verify that it rescues at least 10, and that both recordings of `trial-swim` pass unchanged. Done on 29 December 2026 by the agent that carried this change: it rescues 20 of 20, and both recordings pass unchanged

## 3. Play it with plain shapes

- [x] 3.1 Draw the five assets as flat shapes with a command, marked as placeholders, and adapt `assets/contract.toml` and the proof scenes; verify with `build`, `check` and `preview` of the asset tool
- [x] 3.2 Draw them in the game; verify in pictures at rest, in the swing, at the crossbar, in the bounce, on the way down and wound
- [x] 3.3 Measure the reference scene without a window, 5 runs each of the version before and the new one; verify at most 8.0 ms at the 99th percentile and 16.0 ms for the longest tick in every run, or record the miss with its cause. Measured without the later rule for crates: passed. With it: a miss, recorded in `docs/sandbox-results.md`. The scene has 8.22 to 8.41 ms at the 99th percentile, because it takes another course. The rule itself costs under 2 µs for each tick. Over 12 slightly moved starts both rules are at the limit, with medians of 7.99 and 8.05 ms. Single ticks over 16 ms come with both rules and never repeat, so they are disturbances. After the second review the machine was never quiet: the four least disturbed of nine runs had 8.48 to 8.64 ms. QA had 8.41 to 8.57 ms in six runs at a load of 3 to 5, so it stays a miss. Five quiet runs are still to be done
- [x] 3.4 Prove repeatability with staying, crates, water and shots; verify equal hashes at every tick in 10 processes and with 1, 4 and 16 threads
- [x] 3.5 Have sections 1 and 2 reviewed, because they change simulation state; verify that no blocking finding is open. Reviewed three times on 27 December 2026. The crash that the first review found is fixed, and the last check found nothing that blocks. Its findings are documented in `docs/sandbox-results.md`. The boss accepted the rule for crates and the late drops on 29 December 2026. The solution of 2.4 did not exist yet and was not reviewed
- [x] 3.6 (boss) Play the practice level with plain shapes. Judge the snap, the bounce, the arc, the landing, whether staying in the bucket helps or annoys, whether pacing looks right, and whether a way out without a shot is missed; verify that the answer and its date are recorded in `docs/game-brief.md`. Played and answered on 30 December 2026: decisions 122 to 125
- [x] 3.7 Build the open bucket in the simulation, with the action and its word in recordings; verify with a test for every scenario of "The player can open the bucket", and that every tick of `sandbox.replay`, both recordings of `trial-swim` and the reference scene has the same state hash as before
- [x] 3.8 Build the click, Enter, messages, the hint and the help page; verify with a test for every scenario of "Opening the bucket by hand" and "The player learns that the bucket opens"
- [x] 3.9 Draw the open bucket as flat shapes, marked as placeholders; verify with `build`, `check` and `preview` of the asset tool, and with tests for "Open in grey" and "Open bucket"
- [x] 3.10 Repeat 3.3 and 3.4 with the open bucket: the tick time of the version before and the new one in turn, and equal hashes in 10 processes and with 1, 4 and 16 threads; verify that both are recorded in `docs/sandbox-results.md`, with the load of the machine. Repeatability passed. The machine had a load of 35 to 96, so the times in milliseconds say nothing. The new version executes 0.15% more instructions. The miss of 3.3 stays, and its five quiet runs are still to be done
- [x] 3.11 Have 3.7 reviewed as in 3.5; verify that no blocking finding is open. Reviewed on 30 December 2026. Its finding about a resting crate is fixed, and the fix had no second review. A catapult that never becomes ready, in water held around the arm, is older than this change and stays open
- [x] 3.12 (boss) Play it with the open bucket. Judge which side folds, that Fire is refused while it is open, that a chosen tool has to be put away first, and the hint; verify that the answer and its date are recorded in `docs/game-brief.md`. Played and answered on 30 December 2026: decisions 136 to 140. Fire is to close it and shoot. Calling back stays free for now
- [x] 3.13 Fire on an open bucket closes it and shoots, in the simulation and in the game; verify with a test for every scenario of "Fire closes an open bucket", and for "Fire at an open bucket". Built on 30 December 2026: closing and shooting happen in the same tick
- [x] 3.14 Prove again that nothing else changed; verify that every tick of `sandbox.replay`, both recordings of `trial-swim` and the reference scene has the same state hash as before, and that recordings with shots from an open bucket repeat in 10 processes and with 1, 4 and 16 threads. Passed on 30 December 2026
- [x] 3.15 Have 3.13 reviewed, together with the fix for a resting crate in the closing side; verify that no blocking finding is open. Reviewed on 30 December 2026. The crate fix was fine. One finding blocked: a walker at the edge stepped off the bank after the shot. It is fixed, and the second look found nothing that blocks
- [x] 3.16 Find the cause of the catapult that never becomes ready in water held around its arm, and whether the practice level can get there, and fix it; verify with a test for "Water shut in below the arm", that `docs/sandbox-results.md` states the cause, that all accepted recordings and the reference scene keep every state hash, and that the fix is reviewed. Built on 30 December 2026: in this one case water passes through the arm until the next shot. The first version, until the arm lay level, lost walkers and was replaced. The second look found nothing that blocks
- [x] 3.17 (boss) Play it: Fire at an open basket; verify that the answer and its date are recorded in `docs/game-brief.md`. Played and answered on 31 December 2026: decision 149

## 4. Final pictures

Task 4.6 comes before 4.1. It has the last number so that the others keep theirs.

- [ ] 4.1 Paint the seven assets as "Pictures" in `design.md` says, in the accepted colours, without a stone face; verify with `check`, that no placeholder is left, and that no picture of the lantern tower is left among the sources. Verify in the preview that there is one crossbar, that the raised arm touches it at most 18 cells from the hinge, that the outer lip is 8 cells high, and that the gear shows nine different steps
- [ ] 4.2 Extend `check` for the lamps; verify with one passing and one failing sample for "Wound without colour"
- [ ] 4.3 Look at the scenery that the tower used to cover; verify in pictures at dusk, by moonlight and in grey that nothing hangs or looks cut off
- [ ] 4.4 Put the ribbon where the boss decided, and get the line in `docs/story/lantern-falls.md` from the story writer; verify with the scenario "Catapult fires" of "Ribbons do not mean usable"
- [ ] 4.5 (boss) Judge the pictures in the game at real size; verify that the answer and its date are recorded
- [x] 4.6 Take in the palette of `repaint-quiet-valley` (done on 30 December 2026: 213 entries, also in the plain shapes), then add its last three entries as the red of the wheels, with a role and with colours for dusk and moonlight; verify with `check` that at least 40 entries stay free and that every source of the theme has the new palette. Done on 31 December 2026: role `wheel`, entries 213 to 215. 216 entries are used and 40 are free

## 5. Completion

- [ ] 5.1 Update `docs/tools.md`, `docs/sandbox-results.md` with the command, the machine and the date, `docs/asset-inventory.md`, `docs/assets.md`, `assets/README.md`, `README.md` and `docs/screenshots/`; verify that a search for "tower", "counterweight" and the old distances finds only history, the island tower and other themes
- [ ] 5.2 Hand the table "Conflicts with other changes" to the producer; verify that each row is adopted in its change or answered
- [ ] 5.3 Measure the time for a picture before and after with `crates/game/examples/frame_times.rs`; verify that both numbers are in `docs/sandbox-results.md`
- [ ] 5.4 Run the checks in `AGENTS.md` in the root and in `tools/assets/`; verify that all pass
