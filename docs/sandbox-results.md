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
