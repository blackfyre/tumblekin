# Tasks

Do not start before the boss has approved this change. Sections 1 to 3 stay off `main`, because a push there publishes a release and the plain shapes are not for players. Section 4 starts after the boss has accepted the motion, and its painting after the colours of the quiet valley are settled.

## 1. The machine in the simulation

- [ ] 1.1 Rewrite the arm, its outline in `assets/collision/`, the swing, the stop and the bounce, and put the count since the hit into the state hash; verify with tests for every scenario of "The arm stops at a crossbar" and "Every load flies alike"
- [ ] 1.2 Move the hinge in the practice level to column 518 and that of the reference scene by the same 12 cells; verify with a test that the arm's end meets the bank
- [ ] 1.3 Run the older rules with the new arm, among them water, crowds afloat, stacks of crates and fast walkers; verify with tests for every other scenario of `launch-mechanics`, and stop and report if one cannot be met
- [ ] 1.4 Throw walkers that stand between the bucket and the hinge; verify that where they land is recorded in `docs/tools.md`

## 2. Staying in the bucket

- [ ] 2.1 Add the rule, its ends and the direction of thrown walkers; verify with tests for every scenario of "Walkers stay in the bucket", "Nobody stays for good" and "Thrown walkers face on". If the supply does not exist yet, hand "No shot left" to task 2.1 of `add-skills-and-supply`, and verify that it is written there
- [ ] 2.2 Test each row of "What the player does meanwhile" in `design.md`; verify that each has a test or a recorded reason for none
- [ ] 2.3 Measure 64 shots of 10 that walked in, and of 100; verify with a test for every scenario of "A shot over the pool". At a miss, try 2.7 radians per second first
- [ ] 2.4 Record a new solution of the practice level, by the level designer; verify that it rescues at least 10, and that both recordings of `trial-swim` pass unchanged

## 3. Play it with plain shapes

- [ ] 3.1 Draw the five assets as flat shapes with a command, marked as placeholders, and adapt `assets/contract.toml` and the proof scenes; verify with `build`, `check` and `preview` of the asset tool
- [ ] 3.2 Draw them in the game; verify in pictures at rest, in the swing, at the crossbar, in the bounce, on the way down and wound
- [ ] 3.3 Measure the reference scene without a window, 5 runs each of the version before and the new one; verify at most 8.0 ms at the 99th percentile and 16.0 ms for the longest tick in every run, or record the miss with its cause
- [ ] 3.4 Prove repeatability with staying, crates, water and shots; verify equal hashes at every tick in 10 processes and with 1, 4 and 16 threads
- [ ] 3.5 Have sections 1 and 2 reviewed, because they change simulation state; verify that no blocking finding is open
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
