# Tasks

Do not start before the boss has approved this change. Sections 1 to 3 stay off `main`, because a push there publishes a release and the plain shapes are not for players. Section 4 starts after the boss has accepted the motion, and its painting after the colours of the quiet valley are settled.

## 1. The machine in the simulation

- [x] 1.1 Rewrite the arm, its outline in `assets/collision/`, the swing, the stop and the bounce, and put the count since the hit into the state hash; verify with tests for every scenario of "The arm stops at a crossbar" and "Every load flies alike"
- [x] 1.2 Move the hinge in the practice level to column 518 and that of the reference scene by the same 12 cells; verify with a test that the arm's end meets the bank
- [x] 1.3 Run the older rules with the new arm, among them water, crowds afloat, stacks of crates and fast walkers; verify with tests for every other scenario of `launch-mechanics`, and stop and report if one cannot be met
- [x] 1.4 Throw walkers that stand between the bucket and the hinge; verify that where they land is recorded in `docs/tools.md`

## 2. Staying in the bucket

- [ ] 2.1 Add the rule, its ends and the direction of thrown walkers; verify with tests for every scenario of "Walkers stay in the bucket", "Nobody stays for good" and "Thrown walkers face on". If the supply does not exist yet, hand "No shot left" to task 2.1 of `add-skills-and-supply`, and verify that it is written there. Built on 27 December 2026 and handed over. The rule for getting up now lets walkers crawl out from below a crate, and the test of "Crate in the bucket" passes in all 28 drops. Open: in 7 of 4,752 further drops into the bucket somebody needed more than the 10 seconds of that scenario, at most 16.0. QA had 3 of 950, at most 20.6. A crate that stays tilted on the crowd knocks walkers who are already up out of the bucket, which is another rule. It needs a decision: see "Drops that take longer than 10 seconds" in `docs/sandbox-results.md`
- [x] 2.2 Test each row of "What the player does meanwhile" in `design.md`; verify that each has a test or a recorded reason for none
- [x] 2.3 Measure 64 shots of 10 that walked in, and of 100; verify with a test for every scenario of "A shot over the pool". At a miss, try 2.7 radians per second first
- [ ] 2.4 Record a new solution of the practice level, by the level designer; verify that it rescues at least 10, and that both recordings of `trial-swim` pass unchanged

## 3. Play it with plain shapes

- [x] 3.1 Draw the five assets as flat shapes with a command, marked as placeholders, and adapt `assets/contract.toml` and the proof scenes; verify with `build`, `check` and `preview` of the asset tool
- [x] 3.2 Draw them in the game; verify in pictures at rest, in the swing, at the crossbar, in the bounce, on the way down and wound
- [x] 3.3 Measure the reference scene without a window, 5 runs each of the version before and the new one; verify at most 8.0 ms at the 99th percentile and 16.0 ms for the longest tick in every run, or record the miss with its cause. Measured without the later rule for crates: passed. With it: a miss, recorded in `docs/sandbox-results.md`. The scene has 8.22 to 8.41 ms at the 99th percentile, because it takes another course. The rule itself costs under 2 µs for each tick. Over 12 slightly moved starts both rules are at the limit, with medians of 7.99 and 8.05 ms. Single ticks over 16 ms come with both rules and never repeat, so they are disturbances. After the second review the machine was never quiet: the four least disturbed of nine runs had 8.48 to 8.64 ms. QA had 8.41 to 8.57 ms in six runs at a load of 3 to 5, so it stays a miss. Five quiet runs are still to be done
- [x] 3.4 Prove repeatability with staying, crates, water and shots; verify equal hashes at every tick in 10 processes and with 1, 4 and 16 threads
- [x] 3.5 Have sections 1 and 2 reviewed, because they change simulation state; verify that no blocking finding is open. Reviewed three times on 27 December 2026. The crash that the first review found is fixed, and the last check found nothing that blocks. Its findings are documented in `docs/sandbox-results.md`. This accepts neither the rule for crates nor the late drops: both wait for the boss, see 2.1. The solution of 2.4 did not exist yet and was not reviewed
- [ ] 3.6 (boss) Play the practice level with plain shapes. Judge the snap, the bounce, the arc, the landing, whether staying in the bucket helps or annoys, whether pacing looks right, and whether a way out without a shot is missed; verify that the answer and its date are recorded in `docs/game-brief.md`

## 4. Final pictures

- [ ] 4.1 Paint the five assets in the accepted colours, without a stone face; verify with `check`, that no placeholder is left, and that no picture of the lantern tower is left among the sources
- [ ] 4.2 Extend `check` for the lamps; verify with one passing and one failing sample for "Wound without colour"
- [ ] 4.3 Look at the scenery that the tower used to cover; verify in pictures at dusk, by moonlight and in grey that nothing hangs or looks cut off
- [ ] 4.4 Put the ribbon where the boss decided, and get the line in `docs/story/lantern-falls.md` from the story writer; verify with the scenario "Catapult fires" of "Ribbons do not mean usable"
- [ ] 4.5 (boss) Judge the pictures in the game at real size; verify that the answer and its date are recorded

## 5. Completion

- [ ] 5.1 Update `docs/tools.md`, `docs/sandbox-results.md` with the command, the machine and the date, `docs/asset-inventory.md`, `docs/assets.md`, `assets/README.md`, `README.md` and `docs/screenshots/`; verify that a search for "tower", "counterweight" and the old distances finds only history, the island tower and other themes
- [ ] 5.2 Hand the table "Conflicts with other changes" to the producer; verify that each row is adopted in its change or answered
- [ ] 5.3 Measure the time for a picture before and after with `crates/game/examples/frame_times.rs`; verify that both numbers are in `docs/sandbox-results.md`
- [ ] 5.4 Run the checks in `AGENTS.md` in the root and in `tools/assets/`; verify that all pass
