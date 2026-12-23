# Results of the practice level

Belongs to the OpenSpec change `add-sandbox-level`. The gates of task 5.2 are measured in part, as stated below.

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

## Gates, 23 December 2026

On the boss's machine, a Ryzen 7 7800X3D, with the uncommitted work after `ba99ed2`. The load is the reference scene: 5,000 particles, 30 crates and 100 walkers, 20 of them digging.

### Tick cost: not passed yet

Limits: 99% of ticks within 8 ms, and every tick within 16 ms. Six runs of `measure cost 4` on the final code of this day, after the fix above, while other programs ran:

| Run | Median | 99th percentile | Maximum | Result |
|---|---|---|---|---|
| 1 | 5.56 ms | 6.98 ms | 8.83 ms | pass |
| 2 | 5.55 ms | 7.05 ms | 11.34 ms | pass |
| 3 | 5.55 ms | 6.94 ms | 8.22 ms | pass |
| 4 | 5.56 ms | 7.05 ms | 8.58 ms | pass |
| 5 | 5.57 ms | 7.19 ms | 21.42 ms | miss |
| 6 | 5.57 ms | 7.10 ms | 8.26 ms | pass |

The 99th percentile passes in all six runs. The maximum misses in run 5. The rules before the fix, measured in turn with these runs, had 6.88 to 7.24 ms at the 99th percentile, medians of 5.30 to 5.39 ms, and maxima of 8.15 to 11.47 ms.

The slow ticks probably come from other programs, because they fall in ticks that change from run to run. Which program interferes is not known. An earlier version of this day also missed the maximum, in 2 of 6 runs. The gate has to be repeated on a quiet machine.

### Repeatability: passed

10 processes and 1, 4 and 16 threads gave the same state in all 3,600 ticks. Repeated after the fix above.

### Display: not measured

It needs the full screen. Without a window, at 3440 × 1440 with 100 walkers and 4,926 particles, the longest of 600 frames took 16.42 ms.
