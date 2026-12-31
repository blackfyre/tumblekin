# Results of the practice level

Belongs to the OpenSpec change `add-sandbox-level`, archived in `openspec/changes/archive/2026-12-23-add-sandbox-level/`. The gates of task 5.2 are measured: tick cost and repeatability pass, and the display misses its limit.
## Playtest, 23 December 2026

Build: not noted. The command given to the boss builds the main folder, which stood at `ba99ed2`. Level and theme: the practice level, Lantern Falls. Input: not noted. Length: not noted.

**The boss's verdict:** "gameplay was good". Asked whether that means "continue", the boss answered on the same day: "yes, continue".

| # | What the boss said | Kind | Reading | Goes to |
|---|---|---|---|---|
| 1 | "gameplay was good" | liked | Keep how it plays | `game-designer` |
| 2 | "water/crate physics behaved as expected" | liked | Keep. The recorded misses F3 and F4 were not mentioned | `simulation-programmer` |
| 3 | "art assets could use a couple rounds of refinement" | look | Unclear which assets, and what is wrong with them | `pixel-artist` |
| 4 | "no sfx or any kind of audio, I would expect an 80s appropiate midi for setting the ambiance" | look (sound) | Two wishes: sound effects, and music in the style of 1980s MIDI. Sound is out of scope for this change | No role owns sound yet |
| 5 | "tools feel limited compared to the original Lemmings 2" | rule | More tools are wanted. Unclear which, beyond number 9 | `game-designer` |
| 6 | "we'll need to create a spec sheet for every tool, what it does, what kind of effects it has and how to deal with it" | rule | Written: `docs/tools.md` | `game-designer` |
| 7 | "lemmings 2 main levels had tool use limits" | rule | Main levels need a supply for each tool. The practice level can stay without one | `game-designer` |
| 8 | "lemmings 2 had a nuke all walkers tool that cleared all remanings walkers, usually the blockers" | rule | A tool that ends all remaining walkers at once is missing | `game-designer` |
| 9 | "swimming knowledge tool is missing" | rule | A skill that lets a walker swim is missing. It would also give the pool a way out | `game-designer` |
| 10 | "shiba's don't really die" | rule or story | Unclear. Either the hazards take too few Shibas, or the gentle picture of a loss does not read as a death. The first is true in the water: a Shiba that can reach the surface floats there without end | `game-designer`, `story-writer` |

Asked about four of the notes, the boss added on the same day:

- About number 3: "shibas are good, toolbar could use improvements, but most noticeable was the landscape".
- About number 5: "let's catalogue all of them 1st, then we'll decide what to adopt". The catalogue is `docs/skill-catalogue.md`.
- About number 10: "no fall damage, the playtest level has at least 2 areas where fall damage should kill them", and "it's not the fall that kills you, but the impact".

**Checked for number 10:** in a test, the gap before the exit killed 26 of 26 walkers, but the drop from the ledge killed 0 of 80. The limit for a deadly impact is now lower and the drop from the ledge deeper, so both kill. The boss has not played this yet.

**Review of this change on the same day:** no fault in the impact rule. Water in the hollow does not save every walker of a larger crowd, so the specification no longer promises it.

**Not covered:** the feel of mouse and keyboard, smoothness of the picture, the 3 seconds between two shots, the fades of a lost Shiba, a blocking crate that breaks, the crowd that holds up a bridge builder, and that nothing in the level needs digging.

## A walker that did not drown, 23 December 2026

**The boss:** "had a shiba go into the water and tried to drown it with crates, shiba got stuck under the crates and didn't drown at the bottom of the well".

**Cause:** a walker counted as under water only while liquid was directly over its head. A crate on the head pushes the liquid away, and moving liquid has gaps. Each such tick set the count of 300 back to 0.

**Result:** crates and small gaps no longer count as air. Trials in the pool of the practice level, 68 burials of one walker under crates for 2,400 ticks each:

| | Before | Now |
|---|---|---|
| Walkers that drowned | 9 | 39 |
| Trials with more than 330 ticks in a row clearly below the surface | 21 | 6 |
| Longest such time | 2,112 ticks | 611 ticks |

The walkers in the 6 trials drowned later. Larger gaps in the liquid still set the count back.

**Air:** a separate check looked for a way of air to the head of each walker that drowned. In none was there one for more than 12 of the last 300 ticks. This covers burials, a pool churned by crates and the reference scene. Nobody drowned while floating in a calm pool or below poured water, in a tunnel below a pool, beside a wall with water behind it, or below a crate on dry ground. The first version of the fix did drown walkers in a tunnel with a roof 1 cell thick, beside a wall 1 cell thick and in a thin stream. Tests now cover these cases.

**Tick cost:** the first version of the fix raised the 99th percentile from about 7.0 to 8.2 ms, over the limit. The search for air was not the cause: it takes about 0.03 ms for each tick. In that version walkers also paddled when liquid was only near the head, which changed how the scene ran. Such scenes cost 7.1 to 8.2 ms, depending on tiny changes of the paddling speed. Walkers now paddle only with liquid directly over the head, as before.

The boss has not played this yet.

## Second playtest, 23 December 2026

Build: the boss was asked to play `30e2e63` or later, and did not state the build. Level and theme: the practice level, Lantern Falls. Input and length: not noted.

**Asked of the boss:** bury a walker under crates in the water, watch one walker fade after a fall and one after drowning, and use each command once by mouse and once by keyboard.

**The boss's verdict:** "game seems fine".

This is one general verdict. The boss did not list the checks one by one, so it does not show which of them were carried out. The coordinator accepts it as the check on the real screen for tasks 4.4 and 4.8.

**Automated part:** all tests passed for `30e2e63` on Linux, in the [release run](https://github.com/blackfyre/tumblekin/actions/runs/51382736892). They include every command by mouse and by keyboard, and the picture of a loss for a hard landing and in water.

The display measurement of task 5.2 is not part of this playtest. It is under "Gates" below.

## Gates, 23 December 2026

On the boss's machine, a Ryzen 7 7800X3D, with the uncommitted work after `ba99ed2`. The load is the reference scene: 5,000 particles, 30 crates and 100 walkers, 20 of them digging.

### Tick cost: passed

Limits: 99% of ticks within 8 ms, and every tick within 16 ms. Six runs of the reference scene, as it was before Swim, with 4 threads on a quiet machine, on the same day:

| Run | Median | 99th percentile | Maximum | Result |
|---|---|---|---|---|
| 1 | 5.50 ms | 6.92 ms | 8.44 ms | pass |
| 2 | 5.53 ms | 6.93 ms | 9.58 ms | pass |
| 3 | 5.52 ms | 6.95 ms | 13.94 ms | pass |
| 4 | 5.56 ms | 7.16 ms | 9.05 ms | pass |
| 5 | 5.56 ms | 7.33 ms | 12.38 ms | pass |
| 6 | 5.53 ms | 6.93 ms | 8.11 ms | pass |

The practice level's own scene, with 25 walkers and 905 particles, is much lighter: at most about 1.0 ms at the median, 1.8 ms at the 99th percentile and 2.4 ms at the maximum.

**Earlier runs, replaced by those above.** Six runs of `measure cost 4` on the final code of this day, after the fix above, while other programs ran:

| Run | Median | 99th percentile | Maximum | Result |
|---|---|---|---|---|
| 1 | 5.56 ms | 6.98 ms | 8.83 ms | pass |
| 2 | 5.55 ms | 7.05 ms | 11.34 ms | pass |
| 3 | 5.55 ms | 6.94 ms | 8.22 ms | pass |
| 4 | 5.56 ms | 7.05 ms | 8.58 ms | pass |
| 5 | 5.57 ms | 7.19 ms | 21.42 ms | miss |
| 6 | 5.57 ms | 7.10 ms | 8.26 ms | pass |

The 99th percentile passes in all six runs. The maximum misses in run 5. The rules before the fix, measured in turn with these runs, had 6.88 to 7.24 ms at the 99th percentile, medians of 5.30 to 5.39 ms, and maxima of 8.15 to 11.47 ms.

The slow ticks probably come from other programs, because they fall in ticks that change from run to run. Which program interferes is not known. An earlier version of this day also missed the maximum, in 2 of 6 runs. The gate was therefore repeated on a quiet machine: see the first table.

**After Swim and tiring, on the evening of the same day.** A walker that tires is lost, so the old scene ran empty: in the last 900 ticks it had 0.2 bodies instead of 33.4. The scene now starts with 40 walkers on the plateau, 20 on the bank and 40 in the pool. Those in the pool learn to swim in the first tick, and lost walkers are replaced as before. In the last 900 ticks it has 39.4 bodies, 36.9 of them afloat. The old scene had 14.3 afloat before walkers tired. The test `reference_scene_is_loaded_to_the_end` fails if the load falls below the old one. Six runs of `measure cost 4`, with no build running:

| Run | Median | 99th percentile | Maximum | Result |
|---|---|---|---|---|
| 1 | 5.54 ms | 7.16 ms | 8.39 ms | pass |
| 2 | 5.55 ms | 7.18 ms | 15.23 ms | pass |
| 3 | 5.53 ms | 7.24 ms | 8.85 ms | pass |
| 4 | 5.53 ms | 7.15 ms | 8.26 ms | pass |
| 5 | 5.53 ms | 7.26 ms | 9.06 ms | pass |
| 6 | 5.56 ms | 7.11 ms | 8.29 ms | pass |

A heavier start, with 60 walkers in the pool, had 7.92 to 8.01 ms at the 99th percentile in three runs. That is at the limit.

### Many swimmers: missed in one of six runs

100 swimmers with 5,000 particles and 30 crates in a lake, 3,600 ticks, 4 threads, with no build running: `measure cost 4 lake 100`.

| Rule for the liquid | Runs | Median | 99th percentile | Maximum | Tests of Swim |
|---|---:|---|---|---|---|
| As built: a swimmer does not displace it | 6 | 5.82 to 5.86 ms | 7.23 to 7.47 ms | 8.03 to 17.53 ms | pass |
| It displaces it, and the liquid pushes back | 6 | 6.07 to 6.13 ms | 7.36 to 7.50 ms | 8.40 to 11.67 ms | 3 fail: a long swim, the highest bank, a current |
| It displaces it, and the liquid does not push back | 3 | 6.72 ms | 8.37 to 8.39 ms | 9.53 to 11.52 ms | 2 fail: a long swim, the highest bank |
| No walkers at all | 2 | 4.16 to 4.18 ms | 5.19 to 5.55 ms | 6.61 to 11.36 ms | |

`liquid-dynamics` says that solid bodies displace liquid. As built, a swimmer is an exception, and the boss decided on 23 December 2026 to keep it so (decision 73). The reason is in the design of `add-skills-and-supply`.

**Verdict on the rule as built:** the 99th percentile keeps its limit of 8 ms in all six runs. The limit of 16 ms for every tick is missed: one run of six went over it, with 17.53 ms in tick 3414 and 16.57 ms in tick 3418. An independent tester's series also had one run over it, with 16.14 ms.

**Slow ticks:** the simulation does the same work in each run, so a slow tick of its own has to repeat. All ticks above 8.3 ms in the run that missed lie in the seven ticks 3414 to 3420, and none of these is among the ten slowest of another run. So the cause is most likely outside the simulation. Which program it was is not known, and the slow ticks of the tester's run were not recorded. Tick 69 is among the ten slowest in five of the six runs, at 7.7 to 8.4 ms, so that one is ours.

### Repeatability: passed

10 processes and 1, 4 and 16 threads gave the same state in all 3,600 ticks. Repeated after the fix above, and again with Swim, tiring and the new scene.

### Display: missed

The boss's own run in full screen at 18:41 on 23 December 2026, at 3440 × 1440, with 100 walkers and 4,916 particles, at tick 2839. How many walkers were digging was not noted.

| 300 frames each | Median | 99th percentile | Longest | Over 25 ms |
|---|---|---|---|---|
| Still view, between frames | 16.67 ms | 30.65 ms | 31.01 ms | 11 |
| Still view, the game's work | 10.33 ms | 12.80 ms | 16.75 ms | none |
| Scrolling, between frames | 16.68 ms | 30.76 ms | 30.87 ms | 14 |
| Scrolling, the game's work | 10.35 ms | 17.25 ms | 18.11 ms | none |

**Verdict:** a miss against F3, whose limit is 18 of 3,600 frame intervals over 25 ms. Here it was 25 of 600, or 4.2%. The spike had 120 of 3,600, or 3.3%. This run has only 600 frames, not 3,600.

**The boss's impression:** "It ran without issues".

**Cause: not proven.** In the still view, the measured work does not explain most of the late frames. When scrolling, the work of at least 3 frames took more than 16.67 ms, so it may contribute. The cause found in the spike, late signals of the compositor, fits: see F3 in `docs/physics-spike/results.md`. Nobody has shown that it is the cause here.

**Still due:** another measurement after the next COSMIC or Mesa update.

An earlier run without a window, at 3440 × 1440 with 100 walkers and 4,926 particles, had a longest frame of 16.42 ms in 600.

### Starting a level

Measured on 24 December 2026 on the development machine, with a release build and without a window, for task 6.3 of `add-game-menu`. Each value is the time from the choice until the first tick can run.

| Start | Runs | Time |
|---|---|---|
| Practice level, from another level | 5 | 125 to 128 ms |
| Trial: Swim, from another level | 5 | 59 to 60 ms |
| Practice level again | 5 | 34 to 35 ms |
| Trial: Swim again | 5 | 21 to 22 ms |

All stay below the 300 ms after which the game shows its loading page. With 20% of one processor core, the first start of the practice level took 0.6 s. Reading all art took 8 ms and all sound 13 ms, from the memory of the system and not from the disk.

## The torsion catapult, 27 December 2026

Sections 1 to 3 of `rebuild-catapult`, on the branch of that name: a shorter arm that hits a crossbar and bounces, and walkers that stay in the bucket. On the boss's machine, a Ryzen 7 7800X3D, with uncommitted work after `aa09c5c`. The pictures are placeholders. Nobody has played it yet.

### Throws

`cargo test --locked --release -p sim --lib -- --nocapture bucket catapult` prints these numbers.

| Gate | Measured | Limit |
|---|---|---|
| Crossbar reached after | 31 ticks | 25 to 35 |
| Bounce back | 0.12 rad | 0.08 to 0.14 |
| Ready again | 200 ticks | 210 |
| 1, 5, 10 and 20 walkers placed in the bucket land, from the hinge | 148 to 205 cells | 120 to 215 |
| 64 shots of 10 that walked in: between 10% and 90% | 154 to 189, so 35 cells | 45 cells |
| Practice level, 64 shots of 10 that walked in | 638 of 640 over the pool, 2 lost | 628, 6 lost |
| Practice level, 64 shots of 100 | 6,274 of 6,400 over, none lost | 95%, 1% lost |

### Tick cost: passed before the rule for crates changed

The rule for getting up below a crate came later: see "Tick cost with the rule for crates" below. `measure cost 4`, the version before and the new one in turn, with no build running:

| Run | Before: median, 99%, maximum | New: median, 99%, maximum |
|---|---|---|
| 1 | 5.61, 7.29, 9.41 ms | 5.54, 7.47, 8.47 ms |
| 2 | 5.62, 7.51, **18.41** ms | 5.53, 7.38, 9.21 ms |
| 3 | 5.61, 7.20, 8.59 ms | 5.56, 7.40, 11.43 ms |
| 4 | 5.60, 7.36, 9.16 ms | 5.51, 7.47, 8.70 ms |
| 5 | 5.55, 7.33, **37.41** ms | 5.51, 7.47, 8.90 ms |

**The tick of 42.68 ms** of the trial did not come again with the new arm. The version before has such ticks too, 18.41 ms in tick 2306 and 37.41 ms in tick 1815, and neither is among the ten slowest ticks of another run. A slow tick of the simulation's own would repeat. So the cause is most likely outside the simulation and not the new arm. Which program it is remains unknown. The new arm's own slowest ticks are 1209 to 1218. They come in every run, at 8.0 to 9.2 ms.

### Repeatability: passed

`cargo test --locked --release -p sim --test repeatability -- --ignored`: 12 further processes, with 1, 4 and 16 threads, gave the same state in all 3,600 ticks as the first. The scene has crates, water, shots, and up to 16 walkers in the bucket at a shot.

The arm and its rules changed, so the state after the last tick was then `df1af45c07584e33`. Before that it was `912b888004d87d21`.

### A crate on walkers: most get up, but not in a pit that is hardly wider than the crate

**Fault:** a crate could rest on walkers that lay in the bucket. They got up below it, and a walker on its feet holds nothing up. The crate sank by about half a cell in 5 ticks, reached into them and knocked them down again, all at once. This repeated every 35 ticks. It happened without a catapult too, so the cause was the rule for getting up.

**Rule now:** below a crate that rests on it, a walker has no room to get up. It crawls out, first by the shorter way, and slides without friction so that it does not drag the crate along. It gets up as soon as its feet have a place clear of the crate, at most within its own outline. The other rules for getting up are as before.

Ten walkers and one crate for each drop. "Late" means that somebody still lay there after 10 seconds. "Now" is the first version of the rule, before the review: see "Found in the review" below.

| Drops | Before: late | Now: late | Still down later, before | Still down later, now |
|---|---|---|---|---|
| Bucket, the 28 drops of the test | 4 | 0 | | |
| Bucket, as a player can place crates, 3 series of 594 | 249 | 9 | 29 after 50 s | 0, the longest took 19.7 s |
| Bucket, also with turned crates | 62 of 390 | 1 of 390 | 56 after 20 s | 0 |
| Between walls 30 cells apart | 109 of 390 | 0 of 390 | 71 after 20 s | 0 |
| Between walls 40 cells apart | 99 of 390 | 0 of 390 | 62 after 20 s | 0 |
| Between walls 24 cells apart | 175 of 390 | 26 of 390 | 150 after 20 s | 0 |
| Open ground | 0 of 390 | 0 of 390 | 0 | 0 |

The zeros after 20 seconds hold for these series only. In a later one a drop into the bucket took 20.6 s: see "Drops that take longer than 10 seconds".

The tests `crate_in_the_bucket_lets_everybody_get_up` and `crate_on_a_crowd_lets_everybody_get_up` cover it. With the old rule the second one fails in 21 of 42 drops. The larger series were run once with a temporary program.

**Throws and repeatability:** all numbers under "Throws" are the same with the new rule, both recordings of `trial-swim` pass unchanged, and the 12 further processes again agree in all 3,600 ticks. The state after the last tick was then `7ebf6a50f98a60c5`.

### Found in the review, and fixed

- **The game could stop with "No element at index".** When the arm on its way back breaks a crate, the physics world keeps the contacts of that crate until its next step. A walker below it asked in the same tick what lies on it, and the crate was gone. Only the new rule for crates asked for that. The arm's own search for what stops it could in theory do the same, with a crate that leaves the level in the same tick. Both now see only what is still there, and so does the question whether something holds a walker up. Test: `crate_breaks_on_a_walker`.
- **The state hash did not cover that a walker slides without friction.** It does now.
- **Fire turned a builder on its own bridge below the arm, without throwing it.** Now it turns only who is on the arm, also lying, falling or on a crate.
- **Below a crate, walkers did not look beside it.** The rule said that a walker gets up as soon as its feet have a place clear of the crate. But when the crate also covered the place where its feet were, it never looked for another. So in pits of 16 and 17 cells somebody stayed down in nearly every drop, although 2 columns beside the crate were free in 72 to 92% of the ticks. Now it looks. Test: `gets_up_beside_a_crate_in_a_narrow_pit`.

**Random sessions:** 240 sessions in the practice level, with 25 more walkers at the start and then player actions only, each 3,600 ticks: shots, crates, digging, skills and new walkers for 2,400 ticks, with poured water in every second session, then 1,200 ticks without actions. All ran to their end. In none did Fire turn a walker near the arm that was not thrown. Before the fix 3 of 40 sessions of the review stopped with the error, for example number 63 in tick 875. The same kind of sessions ran 200 times each with the published version, `aa09c5c`, and with the version before the rule for crates: none stopped. Those two do not ask what lies on a walker.

These fixes changed the course of the reference scene from tick 240. The state after its last tick was then `2aa546d3ce8178ed`, equal in 12 further processes with 1, 4 and 16 threads in all 3,600 ticks. All numbers under "Throws" are unchanged, and both recordings of `trial-swim` pass.

The fixes after the second review change the course again, also from tick 240. The state after its last tick is now `6ad4dca0d6fc67dd`, again equal in 12 further processes in all 3,600 ticks. 120 further random sessions, half of them with water, ran to their end. All numbers under "Throws" are unchanged, and both recordings of `trial-swim` pass.

### Pits: some can stay down for good

**One crate: only in a pit less than 20 cells wide.**

One crate, 12 cells wide, falls into a pit with walkers, at every column and from 4 heights, light and heavy. "Down" means that somebody still lay there after 60 seconds. Measured on 27 December 2026 with a temporary program.

The four values are the old rule, the first version of the new one, the version after the first review, and now.

| Width of the pit | Drops | 1 walker | 10 walkers |
|---|---:|---|---|
| 14 | 24 | 24, 24, 24, **24** | 23, 24, 24, **24** |
| 15 | 32 | 27, 32, 4, **1** | 31, 32, 19, **29** |
| 16 | 40 | 31, 35, 0, **0** | 29, 40, 18, **25** |
| 17 | 48 | 48, 46, 0, **0** | 44, 46, 12, **18** |
| 18 | 56 | 37, 28, 0, **0** | 50, 1, 2, **3** |
| 20 | 72 | 15, 4, 0, **0** | 42, 0, 0, **0** |
| 24 | 104 | 3, 0, 0, **0** | 38, 0, 0, **0** |
| 30 | 152 | 4, 0, 0, **0** | 33, 0, 0, **0** |
| 40 | 232 | 4, 0, 0, **0** | 73, 0, 0, **0** |

- **13 and 14 cells: there is no room.** A walker's feet need 2 free columns beside the crate. In 13 cells there never are any, and in 14 only when the crate lies flat against a wall, which was so in fewer than 1 of 100 ticks. A narrower pit does not let the crate in.
- **15 to 17 cells: there is room, but not always within reach.** The crate rests on lying walkers, and it takes a pit of 18 cells before a body fits between the crate and the wall. A walker gets up only within its own outline, up to 4 cells away. With one walker that is enough from 16 cells. In a crowd the others keep the crate tilted and moving, and it knocks down some who are up. **The fixes for several crates made this worse for 10 walkers.** In a second series somebody was down after 60 seconds at 15, 16, 17 and 18 cells in 36 of 64, 37 of 80, 25 of 96 and 5 of 112 drops before them, and in 58, 50, 30 and 6 now. Four other versions of the fixes gave no better balance: what helps in these pits costs more in the wide ones.
- **19 cells** were measured with 16 drops only. In one of them a single walker stayed down.
- **Why 16 cells got worse with the first version:** the old rule let walkers get up below the crate, where it knocked them down again. Probably that sometimes moved the crate off them. The first version only let them lie.
- **What frees them:** without the crate, everybody was up within 10 seconds in every case. Removing the floor below them (radius 32) or one wall (radius 12) freed nearly all, but not in every case within 10 seconds. The player has no tool that removes a crate.

Two ways to go further, neither of them built or tried in a pit: let a walker get up on the nearest free place in the pit, even outside its outline, which would show as a jump of up to about 9 cells; or let a standing walker step aside from a crate, as in the last line of the next table. At 13 cells neither helps.

**Several crates: also in wide pits, but rarely.** 40 drops of 1, 2 or 3 random crates for each of 8 widths from 20 to 70 cells, with 1, 3 and 10 walkers, so 960 drops for each line. The numbers are the drops with somebody down after 60 and after 180 seconds.

| Crates | Old rule | After the first review | Now |
|---|---|---|---|
| 1 | 136, 57 | 1, 0 | **0, 0** |
| 2 | 248, 194 | 14, 14 | **4, 4** |
| 3 | 316, 254 | 37, 34 | **8, 5** |

Two further series of the same size, only for the rule as it is now, had 0, 0 and 4, 2 with two crates, and 7, 4 and 5, 5 with three.

The second review found this. There were three causes, all inside the rule for crates, and all are fixed. Test: `several_crates_hold_nobody_down`.

- **A crate beside a walker counted as lying on it,** because any contact that pointed upwards at all counted. The walker then pushed against it without end, although the ground at its feet was free, and shoved it into others. Now a crate lies on a walker only when it presses from at least 30 degrees above the side.
- **A crate just above a walker did not count at all when it did not touch it.** It took the room to stand, and the walker did not look beside it. Now it does.
- **Some pushed one way for good.** A walker turned only after half a second at rest, and others who were knocked about kept jolting it. Now it also turns when it has not got on for 2 seconds.

**What is left:** all 4 drops with two crates are the same picture, in a pit of 30 cells. One crate lies on the ground, the other bridges the gap between it and the wall, and walkers are below that bridge. Two crates and the 6 cells beside them fill the pit, so those below have no room to stand and cannot get out. They push the lower crate to and fro. It knocks down those who stand on its other side. The three drops with three crates that were followed show the same, in two of them between two crates on the ground. Those on the other side would need another rule, such as stepping aside. In these series only pits of 30, 36 and 40 cells had somebody down after 180 seconds. On uneven ground it also happened once each in a pit of 42 and one of 68 cells, as the next series shows.

**Uneven ground:** 1,200 random pits of 20 to 79 cells, most with an uneven floor, with 1 to 12 walkers and 1 to 4 crates. The drops with somebody down after 60 and after 180 seconds were 313, 260 with the old rule, 70, 58 with the first version, 51, 43 after the first review, and 14, 12 now.

**Digging usually frees them, but not always.** Two series of 20 differ:

- Our own, on 20 of the drops above with two or three crates: one removed circle of ground with radius 32 below a lying walker got everybody up within 10 seconds, and they stayed up. A circle with radius 12 did so in 18 of the 20.
- The later check by QA: in 4 of 20 digs one walker was still down after 150 seconds. Example: a pit 30 cells wide with 3 walkers, a heavy crate at (114, 101), a light one at (120, 108) and a heavy one at (119, 145), then a circle of radius 32 removed at (120, 64).

Removing the crates always freed them in the check by QA, but the player has no tool for that.

### Drops that take longer than 10 seconds: accepted

**The boss accepted this on 29 December 2026:** when one crate lands in the bucket, everyone is up within 10 seconds in at least 99% of drops, with rare cases of about 20 seconds. Elsewhere some Shibas may stay trapped in narrow pits or under several crates. Removing the crate frees them, and digging usually does. The specification has this rule now, and nothing in the simulation was changed for it.

The test `crate_in_the_bucket_lets_everybody_get_up` drops a crate 192 times and allows 1 late drop. It had none. `late_drop_in_the_bucket_ends` repeats the longest drop that is known, and it ends after 1,237 ticks, 20.6 s. Both take "about 20 seconds" as at most 22. `walkers_in_a_narrow_pit_get_up_without_the_crate` takes the crate out of a pit of 14 cells. What follows is the record from before the decision.

A second, larger series: 4,752 drops into the bucket, with a crate at every column from 194 to 226, from 9 heights, light and heavy, at 8 moments, each followed for 50 seconds. It ran with a temporary program. **Now somebody is down after 10 seconds in 7 of them (0.1%), and the longest takes 16.0 s.** After the first review it was 6 and at most 11.5 s, and with the first version of the rule 18 and at most 19.3 s. The 7 are other drops than the 6, so the difference between these two is chance rather than a trend. In all of these drops everybody was up in the end. The check by QA, with drops of its own, had 3 of 950 late, and the longest took 20.6 s: a heavy crate at (210, 120) in tick 138. So 16.0 s is the longest of one series and not an upper limit.

**The longest one:** the crate stands on the floor in the middle of the bucket, and three walkers on both sides of it are up again and again. Each time the crate moves a little and knocks them down. That is the rule for a crate that moves into a standing walker. The scenario as it was then, without an exception, is missed.

What follows was measured with the first version of the rule, before the fix.

**What the 18 had in common:** the crate, heavy in 14 of the 18, stays tilted on the crowd in the bucket. At the median it was tilted for 412 ticks of the first 600, against 0 in the other drops. When walkers get up it moves, and a crate that moves into a walker on its feet knocks it down again. That happened 23 times for each late drop at the median, against 0 in the others. The crate that moves into a standing walker is therefore one cause. The review showed that the rule for getting up was another: the fix removed 12 of the 18.

| Tried in a copy, same 4,752 drops | Late | Longest | Falls in all drops |
|---|---|---|---|
| First version | 18 | 19.3 s | 18,923 |
| After the first review, looks beside the crate | 6 | 11.5 s | 19,456 |
| **As built, after the second review** | **7** | 16.0 s | 20,209 |
| Get up only 1 cell clear of the crate | 24 | 15.0 s | not counted |
| Below a crate, decide after 10 ticks at rest and not 30 | 16 | 19.8 s | not counted |
| The same after 5 ticks | 9 | 12.8 s | 19,752 |
| After 5 ticks and 1 cell clear | 9 | 12.0 s | not counted |
| A standing walker steps up to 2 cells aside when a crate moves into it, and falls only if there is no room | **0** | 9.7 s | 7,502 |

None of these small changes to the rule for getting up is enough. The last line would meet the scenario as it was then. It was tried without the fix. It changes what every crate does to every standing walker, in all levels, and the test `walkers_and_crates` fails with it, because a crate at 150 cells per second then no longer knocks a walker over. It is not built, because the boss accepted the rare late drops.

### A new solution, 29 December 2026

The arm throws elsewhere now, so the old recording rescued nobody. The practice level can still be solved, and staying in the bucket makes it simpler. The new recording, `crates/sim/tests/sandbox.replay`, **rescues all 20 Shibas that enter**, and the test needs 10. It takes 3,402 ticks, 57 seconds of play:

1. The first Shiba enters and digs through the ledge at tick 115, so that nobody dies of the drop. The other 19 enter from tick 240, every half second.
2. It walks into the bucket. Fire at tick 1135 throws it over the pool alone.
3. It bridges the gap from tick 1589, and walks to the exit.
4. The other 19 gather in the bucket meanwhile. Fire at tick 2418 throws them all over the pool, and they walk over the bridge.

**How exact it has to be:** 12 variants had other times for digging, entering and firing, and started the bridge between columns 786 and 802. 11 rescued all 20. In the other one the first Shiba rolled about 130 cells after its landing and fell into the gap before it could build. That variant had no second builder and no blocker, so nobody was rescued. A player can give the bridge to another Shiba, or hold the others with Block. It was run once with a temporary program.

`cargo test --locked --release -p sim --test solution` replays it. Both recordings of `trial-swim` pass unchanged. The solution was found and recorded by a program that plays through the same actions as a player, not by hand.

### Tick cost with the rule for crates: at the limit, with and without the rule

Five earlier runs of `measure cost 4` had 7.59 to 7.93 ms at the 99th percentile with the old rule and 8.26 to 8.39 ms with the new one. One scene says little here, so both rules ran in 12 scenes: the reference scene with all walkers moved by 0 to 0.55 cells at the start. Three runs of each, the rules in turn, 4 threads, no build and no game running, 72 runs in all.

| 99th percentile of a run | Old rule | New rule |
|---|---|---|
| Lowest, median, highest of 36 runs | 7.58, **7.99**, 8.76 ms | 7.51, **8.05**, 8.64 ms |
| Runs over 8.0 ms | 17 | 19 |
| Unmoved scene, 3 runs | 7.60, 7.69, 8.07 ms | 8.22, 8.31, 8.41 ms |

**The rule itself costs no time that matters.** Its own lines take 1.3 to 1.8 µs for each tick on average, of about 5,700. In 7 of the 12 scenes both rules give the same state in every tick, so they do the same work, and their 99th percentiles still differ by up to 0.5 ms from run to run. In the other 5 the scene takes another course. In the unmoved scene it does so from tick 274, and the liquid then takes 0.10 ms more for each tick on average. In the other four the liquid takes less time than with the old rule. The number of neighbouring particles, which most of the liquid's work follows, differs by less than 1%, so what makes one course dearer than another is not known.

**Verdict:** the unmoved reference scene misses the limit of 8.0 ms with the new rule. That is the course of the scene and not the cost of the rule. The larger finding is that the limit has no reserve: moving the walkers by a fraction of a cell is enough to miss it, with either rule. The limits, the scene and its start were not changed, and nothing was changed for speed.

**After the fixes of the review: not judged.** Other programs kept the machine busy, so ten runs of each version in turn do not settle the limit. The medians were 5.91 to 6.98 ms after the fixes and 5.91 to 7.23 ms before. The best 99th percentiles were 8.04 and 8.24 ms, so there is no sign that the fixes cost time, and none that the limit is met. Measure again on a quiet machine.

**Second review:** the machine had a load of 3 to 6 while it was measured. The unmoved scene ran five times with each version, in turn.

| 99th percentile | Old rule | First version | After the first review |
|---|---|---|---|
| Unmoved scene | 7.45 to 7.80 ms | 8.15 to 8.39 ms | 7.93 to 8.12 ms |
| Median of the moved starts | 7.93 ms | 7.89 ms | 7.99 ms |

In two of the five unmoved runs after the first review a tick took over 16 ms.

**After the fixes of the second review: over 8 ms, but not measured on a quiet machine.** Other programs worked on it for the whole hour of trying. The unmoved scene ran nine times, and something else ran during each. The four least disturbed runs had medians of 6.12 to 6.26 ms and 8.48, 8.49, 8.56 and 8.64 ms at the 99th percentile. None of the nine was at or below 8.0 ms. Two runs of the version before, between them, had 8.24 and 8.96 ms. Whether the fixes cost time is therefore open. Five runs on a quiet machine are still to be done.

**Check by QA of those fixes: again a miss.** The machine had a load of 3 to 5.

| 99th percentile | Old rule | Before the fixes | Now |
|---|---|---|---|
| Unmoved scene, 6 timed runs | 7.79 to 8.11 ms | 8.18 to 8.73 ms | 8.41 to 8.57 ms |
| Median of 12 moved starts | 8.26 ms | 8.08 ms | 8.30 ms |

Where both versions take the same course, the rules for walkers cost the same: 244 and 245 µs. A separate series of five runs with `measure` was partly disturbed. It had 8.25 to 8.71 ms, and a tick over 16 ms in 3 of the runs. The limit of 8.0 ms stays a recorded miss.

**The tick of 20.07 ms was a disturbance.** In the 72 runs 29 ticks took more than 16 ms, 22 with the old rule and 7 with the new, up to 68.6 ms. None was over 16 ms in another run of the same scene: there the same ticks took 5.1 to 7.1 ms. The simulation does the same work each time, so the cause lies outside it. Which program it is remains unknown. The limit of 16 ms for every tick is therefore missed in single runs, with both rules.

## The basket that opens, 30 December 2026

The boss played the catapult with plain shapes on 30 December 2026. The throw is accepted, staying in the basket helps, and a way out without firing was missed (decisions 122 to 125). A click on the basket now folds down the side where Shibas come in, and all walk out. The code calls the basket the bucket. The boss played it on the same day and accepted it (decisions 136 and 138).

### The rest of the game is unchanged: passed

Every tick of these has the same state hash as before the change: `sandbox.replay` with 3,402 ticks, both recordings of `trial-swim` with 2,400 each, and the reference scene with 3,600. The shots of the table under "Throws" give the same numbers again. A bucket that was opened and closed again throws exactly as one that never was, also tick by tick.

A recording has one more word, `bucket`. The format keeps its number, as it did when `swim` was added. The game refuses recordings of another build in any case.

### Repeatability: passed

`cargo test --locked --release -p sim --test repeatability -- --ignored`: a session that opens and closes the bucket with walkers, crates and shots gave equal hashes at every tick in 10 processes, with 1, 4 and 16 threads. So did the reference scene.

### Tick cost: not judged in milliseconds, practically the same work

Other programs kept the machine at a load of 35 to 96, so five runs of `measure cost 4` for each version in turn say nothing about the limits. The medians were 10.0 to 24.9 ms before and 8.7 to 26.9 ms after. The 99th percentiles were 50 to 74 ms and 56 to 67 ms.

The number of instructions does not depend on the load. Both versions ran the reference scene twice with one thread: 717.3 billion before and 718.4 billion after, **0.15% more**, with less than 0.001% between two runs of the same version. The scene does not open the bucket. The recorded miss of 8.0 ms at the 99th percentile stays a miss, and the five runs on a quiet machine are still to be done.

### Review

An independent review of the simulation found no crash, no lost walker and nothing that breaks repeatability.

- **Fixed:** a crate that had come to rest across the folded side stayed there when the side closed, with the side inside it. Everything slept, and nothing woke it. Now both opening and closing wake what is there. In the test, all 22 crates are pushed away.
- **Fixed:** four rules had no test that would fail without them. Three of them have one now. The fourth, waking what sleeps when the side opens, made no difference in the review's trial: such a crate falls anyway.
- **Older than this change:** in a test level where walls hold shallow water around the arm, random play with crates and shots left the arm 0.011 to 0.036 radians above level, just more than the 0.01 that counts as level. The catapult then never became ready, in 3 of 120 runs without any opening. Its cause was found later on the same day: see "A catapult that never became ready again".

### Fire on an open basket

The boss decided that Fire closes an open basket and shoots (decision 137). Both happen in the same tick, so no shot waits.

- **Who is thrown:** in 210 shots, at every moment of walking out and with 1, 10 and 30 walkers, everyone past the middle of the side flew more than 100 cells. Everyone else stayed on its feet on the bank.
- **Something in the way:** with a light or heavy crate at 10 places across the side, falling, lying or asleep, and with lying walkers at 13 places, the arm always reached the crossbar within 35 ticks. Nobody was lost, and the catapult became ready again.
- **Fixed after the review:** when a blocking Shiba, a crate or a wall on the bank turned round those who walked out, one at the edge stepped into the empty place of the arm and was lost. Now nobody steps off the edge there while the arm is away. In 27 places and kinds with 100 shots each, and in 130 shots in the practice level, nobody left the bank.
- **Fixed after the review:** the shot turned those at the side to the left, so a bridge builder built backwards. It no longer turns them.
- **Unchanged:** all accepted recordings and the reference scene keep the state hash of every tick.

### A catapult that never became ready again: fixed

**Cause:** a step of a bridge below the arm shuts in the water between itself and the bank. That water has no way out and cannot be pressed together, so it held the arm up, however hard the winch pulled. Without walkers or crates it stayed so. Without the water the arm came down at once. Water that can flow away never did this, in any amount.

**The practice level can get there.** The gap below the arm is 4 cells high there, too low for a bridge. The player has to dig at least 2 cells deep below the arm, build a bridge there, and fill the pool until the water stands round the catapult. In a trial of 20 such places and depths it happened in 6.

**Fix:** when the winch pulls as hard as it can, nothing is left to break and the arm still does not move, the water passes through the arm until the next shot. In every other case it acts on the arm as before. Letting the winch pull up to 32 times harder still was tried first. It left 31 of 60 scenes stuck. The accepted recordings and the reference scene never get into this case, so all their state hashes stay the same.

**A first version was too short.** The arm ignored the water only until it lay level. The review found that the water then lifted the ready arm again, by 0.016 to 0.053 radians. Such an arm carries nobody, so in two scenes 10 and 8 of 10 walkers went past the bank below it and drowned. In the version that is built, the arm stays level in the same scenes, all 10 come aboard and nobody is lost.

**Filled or drained afterwards.** Digging away the ground on either side of the step lost nobody in any run. Water that was poured in at 5 places, in 4 amounts and at 2 moments washed some walkers over the basket into deep water, where they tired. Of 400 walkers this took 27. Without a step, where the water always acts on the arm, it took 230. None of the 27 was lost below the arm.

**Second look.** The same reviewer found nothing that blocks. In 73 random scenes with swimmers, crates, pouring and digging, 124 walkers were lost with the fix, 499 with the first version and 337 without a step. All 124 tired in deep water, and none drowned below the arm. In 5 of the scenes the fix lost 1 or 2 more than the scene without a step: water or a crate knocked them over the hinge. The next Fire always ended the case, the shot landed as others in water, and the state hashes were equal with 1, 4 and 16 threads. In about 900 dry scenes and 35 in open water the case never began.

- **Fixed:** one exactly at the side was thrown when the edge of the bank has a low step. That fix was reviewed on 31 December 2026: see "Before the change goes to main".
- **Accepted as ordinary loss in water** by the producer on 30 December 2026: the 1 or 2 more Shibas that were lost in 5 of the 73 scenes.
- **Open, probably older:** in one random scene in open water, with 5 crates and water poured in while the arm came back, the catapult needed between 1,600 and 1,660 ticks to be ready. The limit of 1,500 ticks is written for other scenes. This case never began there. Older versions were not tried. It stays an open point in `design.md` of the change.
- **Not checked:** this case in the practice level itself, and what it costs per tick.

**What remains:** in this rare case water passes through the arm while the catapult is ready. Whether that looks odd has not been judged.

### With the new look of Lantern Falls, 30 December 2026

The look of `main` at `d382d31` is taken into the branch. It changes no rule: all ticks of `sandbox.replay`, both recordings of `trial-swim` and the reference scene, 11,802 together, have the same state hash as before.

The plain shapes of the catapult and the new Shibas were looked at together, at dusk and by moonlight: in the closed and the open basket, in the swing, at the crossbar, in flight, landing, and in the water round and below the arm. They fit. While the basket is open, the painter now leaves out the outer side when it keeps water away from the arm.

- **To watch in the final pictures:** Shibas are drawn in front of the arm. One that floats just below it covers a part of the arm with its head and key, because its picture is larger than its body.
- **Twelve in the closed basket look like about four,** because many stand at the same place.

## Before the change goes to main, 31 December 2026

The boss accepted the final pictures of the catapult (decision 150).

### Drawing time: practically unchanged

No limit is set for this change. The measure is the 10% that `repaint-quiet-valley` used.

**Painting alone,** in a temporary program that called the game's painter: medians of four runs of 200 pictures each, `main` at `d382d31` and this branch in turn, the simulation one tick further for each picture. On the development machine, a Ryzen 7 7800X3D, with release builds and no build beside them.

| Practice level | View | Camera | `main` | This branch | |
|---|---|---|---:|---:|---:|
| 905 particles, up to 5 walkers | 3440 × 1440 | At the start | 0.84 ms | 0.84 ms | 0% |
| | | At the catapult | 0.84 ms | 0.83 ms | 0% |
| | | Scrolling | 1.22 ms | 1.24 ms | +1% |
| | 1280 × 720 | At the start | 0.86 ms | 0.83 ms | -3% |
| | | At the catapult | 0.85 ms | 0.84 ms | -1% |
| | | Scrolling | 1.23 ms | 1.21 ms | -2% |
| 4,504 particles, 27 to 33 walkers | 3440 × 1440 | At the start | 3.16 ms | 3.18 ms | 0% |
| | | At the catapult | 3.16 ms | 3.21 ms | +2% |
| | | Scrolling | 3.56 ms | 3.57 ms | 0% |
| | 1280 × 720 | At the start | 3.19 ms | 3.15 ms | -1% |
| | | At the catapult | 3.15 ms | 3.15 ms | 0% |
| | | Scrolling | 3.59 ms | 3.52 ms | -2% |

**The whole work for a frame,** `cargo run --release -p game --example frame_times -- --hidden`, at 3440 × 1440 with 22 walkers and 4,920 particles, 300 frames each, both builds in turn. Medians of the game's work:

| Run | `main`, still | This branch, still | `main`, scrolling | This branch, scrolling |
|---|---:|---:|---:|---:|
| 1 | 9.83 ms | 10.13 ms | 9.75 ms | 9.92 ms |
| 2 | 9.82 ms | 9.67 ms | 9.80 ms | 10.31 ms |

There is no clear difference: most of this time is the simulation. In a third run another program used most of the processor. Both builds then took 24 to 26 ms, so it is not used.

These builds were made before the corrections below. Those only choose another of the arm's pictures.

### Review of what had not been reviewed

An independent reviewer read the step at the edge, the water at the open basket and the scenery that is tied to the catapult. The step and the tied scenery have no fault. Two faults were found, and both are corrected:

- **A bridge builder on a crate at the edge of the bank was turned round** by Fire on an open basket, and lost its skill. Now it goes on, as on plain ground.
- **The open arm was always drawn level.** Water that flows in can lift it for about 5 seconds, by up to 1.6 of the 23 steps of the picture. Its end was then drawn up to 5 cells too low, while the bowl moved. It has two more pictures now, made from those of the closed arm without the outer lip.

Both have a test that fails without the correction.

## Supply and Clear all, 31 December 2026

### Recorded games run as before: passed

Every tick has the same state hash as before the change for `sandbox.replay` with 3,402 ticks and the reference scene with 3,600. Both levels have no limits, and what a level without limits offers is not part of the hash.

`trial-swim` has a supply now, so its hashes are new. The course of the game is the same: with the limits taken off, both recordings give the old hash at each of their 2,400 ticks. With the limits, no action is refused, and as many walkers are rescued as before: 10 with the solution and none with the wrong attempt.

A recording has one more word, `clear`, for the start and for calling off. The format keeps its number, as it did for `swim` and `bucket`.

### Repeatability: passed

The solution of `trial-swim`, with a Spawn too many, one Clear all that is called off and one that ends, gives equal hashes at every tick with 1, 4 and 16 threads, each in its own process.

### Review: corrected

An independent reviewer read the simulation part and tried it with programs of its own. The old hashes, the order of the last use, the 180 ticks and the limit of 600 ticks held. Three faults were found and corrected, each with a test:

- **Lost too high up:** on a cliff with small ledges, walkers flying against it were lost high on the wall in 18 of 240 cases. What carries a walker now has to be under its middle. Test: `against_a_rough_cliff`.
- **Rescued too late:** a walker in the air could still reach the exit up to 47 ticks after the countdown. Test: `too_late_for_the_exit`.
- **No mixed supply:** a level could not give numbers to some controls and leave others without a limit. Test: `limits_of_each_kind_in_one_level`.

### Second review: corrected

Another independent reviewer read those corrections and the part of the game crate, and tried both with programs of their own. More than 3,000 walkers in 254 random runs were all lost within 217 ticks of the countdown, and nobody was rescued after it. In every strip that a level can have, at every width, each button is hit where it stands. No sequence starts Clear all with fewer than two uses. Six faults were found and corrected, each with a test:

- **Lost while tipping off a ledge:** 27 of 2,876 walkers on rough walls and heaps of crates were lost high up, because rolling slowly over an edge counted as lying still. Now only one that has found no room to get up counts as stuck. In the same runs 3 are left, and they had landed on their feet or were getting up. Test: `tipping_off_a_ledge`.
- **A skill without a button:** a skill stayed selected when the next level does not offer it. Test: `level_change_puts_away_what_is_not_offered`.
- **"Paused." while the game ran:** for one or two pictures after the second use, on a fast display. Test: `countdown_is_shown_before_its_first_tick`.
- **Clear all looked unavailable** when the last walker was rescued during the countdown, though it can still be called off. Test: `everybody_rescued_during_the_countdown`.
- **Spawn had the wrong look** when Clear all was started or called off in a pause. Test: `spawn_and_clear_all_in_a_pause`.
- **The first use lasted longer than 3 seconds** while a file loaded. Test: `loading_does_not_keep_the_first_press`.

### Drawing and tick time: measured on a busy machine

Commit `f9b29ee`, from before the supply, and the code with the supply, Clear all and the larger numbers ran in turn. Other programs kept the machine at a load of about 70 the whole time, so only the least times of drawing can be compared.

| Practice level | Before | After |
|---|---|---|
| Painting a picture at 3440 × 1440, least of 3,000, two runs | 0.220, 0.220 ms | 0.223, 0.223 ms |
| The same at 1920 × 1080 | 0.201, 0.202 ms | 0.204, 0.204 ms |
| Median of the tick, `measure cost 4 sandbox`, two runs | 2.73, 2.67 ms | 2.55, 2.20 ms |
| 99th percentile of the tick | 17.71, 17.64 ms | 19.07, 15.94 ms |

Painting takes about 1.5% longer. The practice level shows one button more and no numbers. The tick shows no slowdown, but its 99th percentile was not judged: it was disturbed in both versions.

## Soft landing, 31 December 2026

### How far a shot carries walkers

Measured before the scenario was corrected, with the catapult of `rebuild-catapult`, in cells from the hinge to the first touch of the ground:

| Shots | Least | 10% | Median | 90% | Most | Survived |
|---|---:|---:|---:|---:|---:|---|
| Over level ground | 161.0 | 166.9 | 177.7 | 205.3 | 225.8 | All |
| The same, with crowds that walked into the bucket | 162.3 | 168.4 | 176.1 | 211.7 | 215.6 | All |
| Onto ground 100 cells lower | 213.0 | 220.4 | 229.7 | 265.5 | 282.0 | All. Without the skill all are lost |

Without Soft landing the same catapult throws them 148 to 205 cells. So "Shot over level ground" says 160 to 230 in place of 75 to 260. The tests are in `crates/sim/src/tests/soft_landing.rs`.

### Recorded games run as before: passed

Every tick has the same state hash as at `cff8db6` for the reference scene with 3,600 ticks and `sandbox.replay` with 3,402. Both recordings of `trial-swim` have new hashes, because the supply of that level now lists one more skill. Their course is the same: with the limits taken off, they give the old hash at each of their 2,400 ticks.

### Trial level: passed

`trial-soft-landing.replay` rescues 10 of 10: half of the walkers learn the skill on the ledge, the others while they fall. A bridge from the ledge rescues nobody, and without the skill all are lost by the impact. `cargo test --locked --release -p sim --test solution` replays them.

### Repeatability: passed

A game of the practice level in which walkers get Soft landing on the ground, in a fall and in the bucket, with three shots, gives equal hashes at every tick with 1, 4 and 16 threads, each in its own process.

### The boss's judgement: accepted

The boss played it on 31 December 2026, chose the scarf, and confirmed the speed of sinking, help for a Shiba that already falls, and that a heavy crate stays dangerous (decisions 156 to 159).

### Review: one fault corrected, two limits left

An independent reviewer read the simulation part and tried it with programs of its own. The hashes of walkers without the skill, the supply, and 24 random scenes with 1, 4 and 16 threads held.

- **Corrected: lost together with a falling crate.** A walker that lay on a crate whose ground was removed never opened its aid, because the crate that fell with it counted as carrying it. Test: `falls_together_with_a_crate`.
- **Left, and confirmed by the boss (decision 159): a heavy crate from above.** A walker that sinks is slower than a crate that falls behind it. A heavy crate catches up, presses it down and it is lost by the impact, for example in a fall of 130 cells with a heavy crate 80 cells above it. Without the skill that walker survives, because the crate never reaches it. To prevent that, the aid would have to carry a heavy crate, or the rule for deadly impacts would have to change. No light crate did this.
- **Left: flicker in falling water.** In a falling column of water the aid opens and closes a few times, because the walker floats for single ticks. It survives.

A second reviewer looked at the correction, the game and the pictures on the same day and found no wrong behaviour. In 720 rides on falling crates and 288 falls onto falling ones no walker with the skill was lost by the impact. Two gaps in the tests are closed: `thrown_into_water` and `closes_while_it_slides`. The tests do not fix the 80 cells per second from which a falling crate carries nobody, only that a freely falling one does not.

## Trial for saved games, 29 December 2026

Task 4.1 of `add-game-menu`, outside the shipped game: `spikes/saved-games/`, whose README has every command. The questions and the rows are those of `design.md`, "Saved games". Way A plays the actions again. Way B stores the whole state, in a lasting part for every later version and an exact part for the build that wrote it.

**Result: the first row of "How the trial decides" applies.** Way B loads within 2 s, its file is below 8 MB, and questions 3 to 6 hold. On 30 December 2026 the boss decided that way B is built after the rules of `add-skills-and-supply` (decision 117).

**How it was measured.** On the boss's machine, a Ryzen 7 7800X3D, with release builds, 4 threads unless stated, and no window. The trial compiles the simulation of commit `583c152` without changing a line. With the new dependencies, it gave the same state hash as the shipped program in all 3,600 ticks of the reference scene. Both scenes ran for 21,700 ticks: the reference scene with its own script, and the practice level with its stored solution and then a script that uses every tool, with up to 25 walkers. Other projects used much of the computer in the afternoon. That does not affect sizes, equality and distances. The times were taken in the evening, one run after another, and each one states what else ran.

### 1. Size of the file

| Saved after | A | B, whole file | B, lasting part | B, exact part |
|---|---:|---:|---:|---:|
| Practice level, 127 to 7,200 ticks | 180 to 1,941 bytes | 124 to 153 kB | 60 to 76 kB | 63 to 75 kB |
| Practice level, 18,000 ticks, 1,802 particles | 5,511 bytes | 229 kB | 115 kB | 108 kB |
| Reference scene, 60 to 3,600 ticks | 1,065 to 20,730 bytes | 418 to 488 kB | 291 to 296 kB | 125 to 173 kB |
| Reference scene, 18,000 ticks | 105,235 bytes | 567 kB | 294 kB | 168 kB |

The file of B also holds the recording, so that a replay can still be saved. It is as large as A, and the only part that grows with playing time as such. The largest file is 7% of the limit of 8 MB.

### 2. Time to load and to save after 18,000 ticks

| | Runs | A, load | B, load | B, save |
|---|---:|---|---|---|
| Practice level | A 3, B 10 | 34.5 to 45.1 s | 38 to 46 ms | 2.5 to 3.8 ms |
| Reference scene | A 3, B 10 | 131 to 169 s | 39 to 45 ms | 4.1 to 4.9 ms |

Each run is a new process, with 4 threads. Loading goes from opening the file to a state whose hash has been compared. Saving includes writing to the disk until the disk confirms it. The files came from the system's memory, not from the disk. Just before each run, all other programs together used less than 2 of the 16 logical processors. During some runs of A they used more, up to 9 at the end, so A can be somewhat faster than this. While other projects used the whole computer, B took 78 to 99 ms in 6 runs. The game's own work after loading, such as preparing the pictures, is not included: see "Starting a level".

### 3. Same build, new process

| | Moments | Processes | Equal at loading and in the next 3,600 ticks |
|---|---|---:|---|
| B, practice level | 10 | 30 | all |
| B, reference scene | 10 | 30 | all |
| A, practice level | after 1,701 and 18,000 ticks | 6 | all |
| A, reference scene | after 920 and 18,000 ticks | 6 | all |

Each moment was loaded with 1, 4 and 16 threads, and the state hash was compared after every tick. The actions of the next tick were stored as waiting actions. The 10 moments of B are those of question 5. B was also saved and loaded inside one process at 98 moments of the practice level and 38 of the reference scene, and compared for 60 ticks each: no difference.

### 4. New dependencies, and the time of a tick with them

A needs none. B needs:

| For `crates/sim` | Licence | New in `Cargo.lock` |
|---|---|---|
| Feature `serde-serialize` of `rapier2d` 0.36.1 | Apache-2.0, as before | `serde_arrays` 0.2.0, MIT OR Apache-2.0 |
| `serde` 1.0.230 with `derive`, `serde_json` 1.0.157 | MIT OR Apache-2.0 | nothing, the game uses both |
| `postcard` 1.2.0, packs the exact part | MIT OR Apache-2.0 | itself and `cobs` 0.3.0, MIT OR Apache-2.0 |

`cargo deny --locked check` with the game's `deny.toml` passes for the trial. ADR 0044 (Accepted) asks for few dependencies. Only the physics library can read its own inner state, so its feature cannot be replaced. `postcard` could be replaced by a format of our own, with much more code.

`measure cost 4`, the reference scene for 3,600 ticks, 12 runs of each program in turn:

| Program | Median | 99th percentile | Maximum | Limits of 8 and 16 ms |
|---|---|---|---|---|
| With the new dependencies | 5.59 to 5.64 ms | 7.13 to 7.28 ms | 8.21 to 12.49 ms | pass in 12 of 12 |
| Shipped, 11 runs | 5.51 to 5.56 ms | 7.01 to 7.30 ms | 8.02 to 13.40 ms | pass in 11 of 11 |
| Shipped, the first run | 5.63 ms | 10.59 ms | 26.12 ms | miss |

In the first run other programs used 1.0 processor on average, in all others at most 0.1. A tick takes about 0.06 ms longer with the new dependencies, or 1%. An earlier series of 6 runs each is not used for the verdict: other programs disturbed it, and all 12 runs missed the limit of 8 ms, those of the shipped program too.

### 5. Lasting part only

The level is built anew from the lasting part, as a later version would do it, and runs for 60 ticks beside the level as it really went on, with the same actions. Distances are the largest in these 60 ticks, in cells. A crate is 12 cells wide. A crate is at rest when the original moves it by less than 0.5.

| Scene, saved after | What happens | Crates at rest: moved | All crates: apart | Walkers: apart | Middle of the liquid: apart | Lost, original and rebuilt |
|---|---|---:|---:|---:|---:|---|
| Practice, 127 | digging | 0.22 | 0.17 | 0.00 | 0.05 | 0, 0 |
| Practice, 600 | two crates stacked at rest | 0.28 | 0.07 | 0.00 | 0.05 | 0, 0 |
| Practice, 1,158 | the arm turns back | 0.17 | 0.06 | 0.00 | 0.05 | 0, 0 |
| Practice, 1,460 | a bridge is built | 0.02 | 0.08 | 0.49 | 0.05 | 0, 0 |
| Practice, 1,600 | throw | 0.06 | 2.67 | 3.48 | 0.24 | 0, 0 |
| Practice, 1,701 | splash | 0.10 | 2.81 | 3.74 | 0.24 | 0, 0 |
| Practice, 2,268 | many thrown walkers | 0.20 | 1.17 | 7.78 | 0.13 | 2, 2 |
| Practice, 3,601 | walkers in the pool | 0.23 | 4.84 | 13.22 | 0.85 | 0, 0 |
| Practice, 7,200 | a swimmer | 0.66 | 0.57 | 0.64 | 0.10 | 2, 2 |
| Practice, 18,000 | after 5 minutes | 0.11 | 0.75 | 6.80 | 0.04 | 2, 2 |
| Reference, 60 | crates and walkers fall into the pool | 0.00 | 3.07 | 7.26 | 0.08 | 0, 0 |
| Reference, 200 | throw | 0.07 | 2.70 | 18.99 | 0.58 | 0, 0 |
| Reference, 300 | ground has just been removed | 0.01 | 1.49 | 6.69 | 0.05 | 0, 0 |
| Reference, 700 | crates stacked at rest | 0.00 | 0.98 | 6.79 | 0.06 | 0, 0 |
| Reference, 920 | the dam breaks | none at rest | 37.18 | 4.61 | 0.26 | 0, 0 |
| Reference, 1,240 | after the flood | 0.09 | 2.96 | 7.23 | 0.16 | 0, 0 |
| Reference, 1,850 | digging | 0.36 | 0.66 | 1.54 | 0.07 | 2, 2 |
| Reference, 2,500 | calm pool | 0.11 | 1.36 | 1.18 | 0.01 | 0, 0 |
| Reference, 3,600 | after 1 minute | 0.20 | 4.33 | 6.25 | 0.03 | 0, 0 |
| Reference, 18,000 | after 5 minutes | 0.37 | 0.43 | 0.22 | 0.01 | 0, 0 |

At all 20 moments, after the 60 ticks:

- The same walkers were lost as in the original, and no other.
- No middle of a crate or a walker and no particle was in the ground.
- The ground and all counts were equal: walkers, rescued, lost, crates and particles.

What stands still stays. What flies or floats goes on a little differently. The largest difference is one crate in the flood of the broken dam, 37 cells away from where it would have been. 28 of the 30 crates stayed within 3 cells there. Why that one crate differs so much was not examined.

### 6. Older files

| File | Result |
|---|---|
| A field is missing: 24 walkers without `swim` and `tired`, 4 of whom could swim | Loads. Nobody can swim, nobody is tired, and all counts are kept |
| An older number: format 1 said how long a walker had been in its state, format 2 says since when | Loads, with the same state hash as from format 2. A file with the unknown number 3 is refused |
| The ground of the level has changed: an older practice level with a hill and a deeper hollow, saved after 1,500 ticks | Loads with the ground of the file. "Start again" has the present ground |
| Written with another version of the physics library: `rapier2d` 0.35.3, 12 files from both scenes | All load. Every position and state is that of the file. The exact part is refused, as it should be |

In the 60 ticks after loading, no walker was lost that stood or walked when the file was saved, and nothing sank into the ground. The older files are made for this trial, because no released version has written any.

### What the trial shows for building it

- The liquid's list of neighbours does not have to be stored. The places of the last search are enough, and repeating the search gives the same list.
- The strength of the catapult's winch belongs in the lasting part, because it can stay raised after the arm has come back.
- The lasting part writes each number as its bits. Decimal numbers in JSON could change the last bit.
- A thrown or floating walker needs its body's position, rotation and speed in the lasting part, not only its feet.

### Not measured

- The TrimUI Smart Pro, which needs its own measurement before the beta, and Windows.
- The supply, the skills that are not built yet and the necromancer mode. Each adds fields to the lasting part.
- The game round the simulation: the page, the pictures after loading, a full disk, and saving a replay after loading.
- Files that somebody has damaged on purpose. The trial only refuses a shortened file.
- Loading from a disk that has not read the file before.
- Whether a player notices the differences of question 5, and anything after the first 60 ticks of a level built from the lasting part.

## Not judged by the boss yet

The first playtest did not cover these points. The second gave one general verdict and named none of them. On the display, the boss said on 23 December 2026: "It ran without issues".

- The drop from the ledge, which kills now, and drowning under crates.
- How mouse and keyboard feel.
- The 3 seconds between two catapult shots, now 3.3.
- The pool. A floating Shiba that cannot swim is lost there after 10 seconds, and one with Swim gets out once the pool is full enough. Both were built after the playtests.
- How a lost Shiba fades, and how a blocking crate breaks.
- A dense crowd that holds up a bridge builder, and thrown Shibas that float in shallow water.
- Nothing in the level needs digging.

Ideas that nobody has approved: a second route over the gap that needs digging, and a tool that removes crates.

## Known gaps in the evidence

- The fixes of the third review, up to `aecd77a`, have had no independent review of their own.
- One tick of 56 ms, in one of six runs before `aecd77a`, has no known cause.
- In a very low window wider than 2,048 pixels, the help page can be cut.
- The tests use simulated input and pictures drawn off screen. No test covers the real screen, the real mouse or F11.

## Tunnel, 31 December 2026

### Recorded games run as before: passed

Every tick has the same state hash as at `f6afba0` for the reference scene with 3,600 ticks and `sandbox.replay` with 3,402. The recordings of `trial-swim` and `trial-soft-landing` have new hashes, because the supply of those levels now lists one more skill. Their course is the same: with the limits taken off, they give the old hash at each of their 2,400 and 1,259 ticks.

### Trial level: passed

`trial-tunnel.replay` rescues 10 of 10 with one Tunnel, in 23 seconds. Dig before the wall is refused on the rock floor, a blocker opens nothing, and without the skill nobody is rescued. `cargo test --locked --release -p sim --test solution` replays them.

### Repeatability: passed

A game of the practice level in which every other walker gets Tunnel again and again, in steep holes in the ledge and with some water, gives equal hashes at every tick with 1, 4 and 16 threads, each in its own process.

### Beside the catapult: passed

A walker tunnels through a wall before the arm, behind the hinge and below the arm, with a shot at 30 different moments and another one after the passage is finished. While it tunnels, no shot turns it into a body. It never stands in the ground or gets stuck in the skill, the whole passage is there in the end, and the catapult is ready again. Test: `beside_the_moving_arm`.

### The boss's judgement: accepted, with a new icon

The boss played it on 31 December 2026 and confirmed the paws, the speed, and that close followers turn round. The icon, a small Shiba in a hole with many small dots, was hard to read. On the same day the boss chose a simpler one of two new icons, a Shiba at a hollowed wall (decisions 160 to 164).

### Review: one fault corrected, two readings added

An independent reviewer read the simulation part and the game, and tried more than 7,000 passages in random scenes with programs of their own. Nobody was inside the ground or stuck, no rock was removed, both directions gave mirrored results, and 1, 4 and 16 threads gave equal hashes.

- **Corrected: the end of a step before the wall disappeared.** A walker that came down a step close to the wall removed the ground under its own feet. Test: `steps_before_the_wall_stay`.
- **Added to the specification: a bridge below a low roof.** Behind the wall it goes with the ground when no walker has room on it. Test: `low_steps_below_a_roof`.
- **Added to the specification: a low rock step in an old hole.** Up to 2 cells high it is climbed. Test: `low_rock_step_in_a_hole`.
- **Left: the edge of the level.** A passage through earth at the edge leads out of the level, and whoever walks out is lost, as at any open edge. `trial-tunnel` has rock there.

### Second review: two faults corrected

Another independent reviewer tried more than 4,000 random scenes with steps before the wall and 250 with crowds, and checked the pictures. The correction of the first review held in all of them.

- **Corrected: shut in on a rock step in an old hole.** The specification says that a walker turns round at a step of 3 cells. In a hole higher than the passage it climbed one of 3 or 4, and then stood there, because the roof of its own passage left it no room to go back. Test: `turns_round_at_a_high_rock_step`.
- **Corrected: Tunnel used up without removing ground.** With a step directly before a thin wall and a blocker close behind it, Tunnel was accepted, and the walker turned round at the blocker first. Now it is refused. Test: `blocker_close_behind_a_step`.
- **Made stricter: the test beside the catapult.** It now checks all 12 rows of the passage, and every tick of the skill.
- **Left: a step in a hole 5 or 6 cells long.** A walker that later walks into such a hole, without the skill, can climb a step of 3 or 4 cells and then stand there. Another Tunnel frees it. Walking does this wherever a roof is too low to come down from a step, so it is no rule of Tunnel. The wall in `trial-tunnel` has no hole.
- **Left: a low step of earth in an old hole goes with the passage**, although a walker could climb it. The specification can be read both ways.

### Not measured

The computer was under heavy load, so the 99th percentile of the tick was not compared with `f6afba0`.
