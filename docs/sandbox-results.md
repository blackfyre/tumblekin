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

## Not judged by the boss yet

The first playtest did not cover these points. The second gave one general verdict and named none of them. On the display, the boss said on 23 December 2026: "It ran without issues".

- The drop from the ledge, which kills now, and drowning under crates.
- How mouse and keyboard feel.
- The 3 seconds between two catapult shots.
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
