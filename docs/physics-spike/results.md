# Physics spike: results

Measured on 22 December 2026 with the code in `spikes/physics/`. Limits come from the OpenSpec change `prove-physics-feasibility`. The verdict and the options are in [decision.md](decision.md).

| Gate | Result | Key number | Limit |
|---|---|---|---|
| F1 repeatable | **Pass** | Equal hashes at all 3,600 ticks in every run | All equal |
| F2 tick cost | **Pass** | Worst of 3 runs: 99th percentile 6.53 ms, maximum 8.82 ms | 8.0 ms, 16.0 ms |
| F3 smooth display | **Miss** | 120 of 3,600 frame intervals over 25 ms | At most 18 |
| F4 liquid pushes bodies | **Miss** | A 12 × 12 crate of density 2.0 stops 6.67 cells above the floor | On the floor within 10 s |
| F5 bodies push liquid | **Pass** | Level rises 3.98 cells | 3 to 5 cells |
| F6 liquid conserved | **Pass** | 5,000 of 5,000 particles, depth −0.23% | Exactly 5,000, within 5% |
| F7 terrain removal | **Pass** | 0 wrong cells, crate falls after 1 tick, breach after 8 ticks | 0, 10 ticks, 30 ticks |
| F8 catapult and walkers | **Pass** | Landings at 127 to 251 cells, all 10 recovered after 6.9 s | At least 100 cells, 10 s |

## Machine and method

| Item | Value |
|---|---|
| Processor, memory | Ryzen 7 7800X3D (16 threads), 62 GiB, `throughput-performance` profile |
| Graphics | Intel Arc Pro B50, Mesa 26.3.2, Vulkan |
| System | Fedora 44, kernel 7.3.9-200.fc44, cosmic-comp 1.12.0 on Wayland |
| Display | 3440 × 1440 at 59.973 Hz |
| Build | Rust 1.100.1, release profile, rapier2d 0.36.1 with `enhanced-determinism`, Bevy 0.20.1 |

Each gate has one command, listed in `spikes/physics/README.md`. Every command ran under a 4 GiB memory limit. The liquid uses 4 threads. The desktop session was running normally, with no build or other measurement at the same time as F2 and F3.

## F1: repeatable results

13 runs without a window and one with a window, each 3,600 ticks of the reference scene:

- 10 separate processes with 4 threads, and one run each with 1 and 16 threads: equal at every tick.
- The fullscreen run of F3: equal at every tick.
- One shot moved by one tick: reported at tick 120, the first tick that it affects.
- Hash of the last tick: `9f287c2ea3dd26c0`.

A test also covers one frame of 200 ms: every tick keeps its result. The hash leaves out Rapier's internal contact values and the liquid's neighbour lists. A difference there shows only when it changes a position or speed.

## F2: tick cost

Reference scene without a window: 5,000 particles from start to end, 100 walkers, 30 crates, 6 throws and 12 removals. Load average before 1.57, after 3.60.

| Run | Median | 99th percentile | Maximum | Slowest tick |
|---|---|---|---|---|
| 1 | 4.88 ms | 6.52 ms | 8.82 ms | 931 |
| 2 | 4.83 ms | 6.53 ms | 8.69 ms | 934 |
| 3 | 4.87 ms | 6.52 ms | 7.93 ms | 935 |

The slowest ticks follow the dam breach at tick 899. In earlier single runs, more threads were faster: 5.53 ms with 6 and 4.91 ms with 8 at the 99th percentile, when 4 threads needed 7.00 ms.

## F3: smooth display (miss)

Fullscreen, native Wayland, Arc Pro B50, 3440 × 1440 at 59.973 Hz. Load average before 2.57, after 2.39.

| Run | Over 25 ms | Median | 99th percentile | Maximum |
|---|---|---|---|---|
| 1, with a pacing fault | 121 of 3,600 | 16.68 ms | 30.66 ms | 31.07 ms |
| 2, fault fixed | **120 of 3,600** | 16.68 ms | 30.64 ms | 30.99 ms |

The pacing fault bunched two ticks into one frame when the display's 59.973 Hz drifted against 60 ticks per second. It was real and is fixed, but it did not cause the miss.

Control runs of 900 frames, each with a 2-second warm-up:

| Variation | Over 25 ms |
|---|---|
| Unchanged | 29 |
| Simulation stopped | 27 |
| Simulation stopped, no text updates | 31 |
| No text updates | 34 |
| Queue of 1 frame, queue of 3 frames | 29, 28 |

**The simulation does not cause the long intervals.** They are as frequent when it does nothing. In a protocol recording of a run of 900 frames, the compositor sent its "draw the next frame" signal about 14 ms late 25 times, and the following one about 14 ms early. It sent 868 signals in 868.1 screen refreshes, so none was lost. Whether every frame reached the screen on its own refresh was not measured. Other applications were not tested.

Without vertical sync, no interval was over 25 ms. That run draws without a frame limit, so it says nothing about smoothness and does not count as a pass.

## F4: liquid pushes bodies (miss)

| Case | Result | Limit | |
|---|---|---|---|
| 40 × 40, density 0.5 | 48.6% submerged | 40 to 60% | Pass |
| 40 × 40, density 2.0 | Rests after 3.2 s | 10 s | Pass |
| 12 × 12 in the current | Carried 158 cells | 40 cells | Pass |
| 12 × 12, density 2.0 | Stops 6.67 cells above the floor | On the floor in 10 s | **Miss** |
| 12 × 12, density 1.2, from the surface | Still 76.3 cells above the floor after 30 s | On the floor | **Miss** |
| 12 × 12, density 0.8, from the floor | Top at 13.8 cells after 30 s, surface at 100.4 | At the surface | **Miss** |

The independent review found the last three cases. The specification does not name a size for the heavy crate, so the 12 × 12 crate counts. The cases with densities 1.2 and 0.8, and their limits, were added here from the requirement "according to each body's density". The limits were written down after the tuning runs below, and no tuned variant was adopted.

"On the floor" is read as at most 2 cells above it, one particle's diameter, because a film of liquid stays trapped below a crate. The 40 × 40 crate rests 1.33 cells above the floor.

**Likely cause:** calm particles pack into a regular pattern that resists a slow push, much like dry friction. From the heights at which crates stop, the resistance is about 5 to 13% of the local pressure. Large crates overcome it, small ones do not. This explanation fits the measurements but is not proven.

### Two rounds of tuning

Heights above the floor in cells after 10 s and 20 s. Same scenes as above, with 1 thread.

| Solver | 12 × 12, 2.0 | 12 × 12, 1.2 | 12 × 12, 0.8 from the floor |
|---|---|---|---|
| Committed: reach 4.5 | 5.9 / 5.9 | 76.7 / 75.9 | 1.8 / 1.8 |
| Round 1: reach 6.0 | 2.2 / 2.2 | 39.5 / 30.6 | 1.1 / 1.1 |
| Round 1: smoother kernel, calm settings | 67.8 / 67.7 | 83.1 / 82.9 | 2.6 / 2.6 |
| Round 2: reach 5.5 with weak agitation | 3.0 / 3.0 | 9.4 / 7.1 | 3.0 / 3.3 |
| Round 2: reach 5.5 with stronger agitation | 1.7 / 2.0 | 3.7 / 3.5 | 3.7 / 3.7 |

Round 2 gives the particles small repeatable pushes, so that they can slip past each other. It is the best direction found, but every setting still misses. The stronger setting makes calm liquid move at about 15 cells per second on average. The cost of the longer reach against F2 was not measured. None of these variants is in the committed code.

### Fallback: `salva2d` 0.11.0 with three fixes

The stop rule therefore applied. 2,000 particles on one thread, in a pool 100 cells wide filled to 80 cells, with 4 substeps per tick:

| Case | Result |
|---|---|
| 12 × 12, density 2.0 | On the floor |
| 12 × 12, density 1.2 | **Hangs 35.5 cells above the floor** after 25 s |
| 12 × 12, density 0.8, from the floor | **Stays on the floor** |
| 40 × 40, density 0.5 | 53% submerged (F4 passes) |
| Level rise of that crate | 10.2 cells, where 8 are expected. The limit scales to 6 to 10 (F5 **misses**) |
| Settled depth | 63 of 80 cells, 21% too low (F6 **misses**) |
| Tick with 30 crates | 99th percentile 15.53 ms, maximum 37.00 ms (F2 **misses**) |

The fallback is worse than the in-house liquid on F2, F5 and F6, and it does not solve F4. Its F1, F7 and F8 were not measured. This harness is not in the repository.

## F5 to F8

- **F5:** level 99.77 cells before the crate, 103.75 with it.
- **F6:** in a pool with walls 4 cells thick, with 12 crates dropped in over 3,600 ticks: no particle outside, none inside terrain at the end of any tick, no value that is not a number.
- **F7:** the crate had been asleep. Its fall through the removed area matches free fall to 100.3%. The opening is 16 cells high.
- **F8:** none of 48 impacts at 960 cells per second passed through 4 cells of ground. A crate stops a thrown walker, and liquid slows one from 400 to 76 cells per second in 15 ticks. All 10 walkers in a crater of radius 32 recovered.
- **F8, handover:** the feet move by 0.001 cells. The middle of a lying walker rises 2.00 cells when it stands up. The specification does not say which point it means. This result reads it as the feet.

## Faults found and fixed

- A particle squeezed between a crate and the ground received an almost unlimited pressure and threw liquid out of the level. Of 5,000 particles, 3,296 were left at the end. A lower limit in the solver fixed it, with a regression test.
- Walkers that landed on uneven ground stayed physics bodies for ever. They now need only 2 cells of ground below them, so their sides can overlap a slope.
- The pacing fault described under F3.

## Not tested, and known limits

- Repeatability on other machines or with other builds.
- How the liquid looks and feels. A person has to judge it.
- Standing walkers ignore liquid and crates. Walkers that rest on a crate stay physics bodies.
- After the breach, single splashes reach about 320 cells per second, faster than the height of the pool explains (about 177).
- Free-falling liquid high in a level falls about 1.4% too slowly, because of rounding (found by the review).

## Pictures

Reference scene in the viewer's window. Before the breach (tick 890) and after it (tick 1000), and a throw (tick 160). Dark crates are heavy, and in the first picture some of them hang above the floor. That is the F4 miss.

![Before the breach](before-breach.png)
![After the breach](after-breach.png)
![A throw](throw.png)
