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

The slowest ticks follow the dam breach at tick 899. In earlier single runs, more threads were faster: 5.53 ms with 6 and 4.91 ms with 8 at the 99th percentile, when 4 threads needed 7.00 ms. With 1 thread the reference scene misses F2: median 14.19 ms, 99th percentile 18.69 ms, maximum 23.22 ms (one run, load average before 5.70).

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

**The boss's answer, 22 December 2026:** the boss watched the scene and saw no stutter. The miss is accepted for now. It stays recorded as a miss, and F3 is measured again after the next COSMIC or Mesa update.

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

**Cause:** see "Why the crates hang" below. The earlier explanation, dry friction, was incomplete.

### Two rounds of tuning before the first decision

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

### Why the crates hang

Measured on the committed solver before any new change:

- **Calm liquid is a crystal.** Its particles sit in an almost perfect hexagonal pattern (order 0.95 to 0.97, where 1 is perfect).
- **The crystal has strength.** A 12 × 12 crate was moved down at 0.5, 2 and 8 cells per second. The extra force was 0.31, 0.70 and 1.07 of its buoyancy. Sixteen times the speed gives only 3.4 times the force, so most of it is a strength to overcome and not a drag.
- **A hanging crate is carried by the liquid.** The liquid's lift equals its weight (ratio 1.00). Contact with solids carries nothing.
- **Size decides.** The resistance grows with the crate's outline, its surplus weight with its area. The extra force at 2 cells per second falls from 0.70 of the buoyancy at 12 cells to 0.23 at 24 and 0.11 at 40.
- **Source of the strength.** The solver adds up forces over a few neighbours. In a slightly sheared pattern the sums differ by direction, so the pressure is not equal on all sides. A calculation from the kernel and the pattern alone predicts a shear resistance of 0.43 of the pressure. Round 2 confirms it: with equal pressure in all directions, the strength disappears.
- **A second, separate cause near the floor.** The film between a crate and the floor holds one or two layers of particles, or none. Their sum says little about the real pressure. With the crate held still, the lift there ranged from −5.7 to 2.9 times the buoyancy (measured after round 2).

### Six more rounds

The boss allowed up to six. All six were used. **None passed.** The crate columns show 12 × 12 crates: the gap to the floor for the dense ones, and the top against the surface for the light one from the floor.

| Round | Hypothesis | Change | Main numbers | Verdict |
|---|---|---|---|---|
| 1 | The kernel's shape causes the strength | Smoother kernel with reach 6.0 or 5.5 | Force at 2 cells per second 0.38 or 0.20 of the buoyancy. Density 1.2 stops at 63.4 or 27.3 cells, density 2.0 at 2.7 or 1.7 | Fail: weaker, not gone |
| 2 | Pressure differs by direction in a sheared pattern | Correct each particle's gradient so that pressure acts equally in all directions | Force 0.04 to 0.06, almost the same up and down. Density 1.2 stops at 3.4, density 0.8 has its top at 16.0 | Fail: the strength is gone, the film remains |
| 3 | Corners counted as endless walls trap the film | Integrate each body's real shape | Lift near the floor still 0.7 to 2.0 times the buoyancy. Density 1.2 at 3.5, density 0.8 top at 12.0. The 40 × 40 crate of density 2.0 is not still at 10 s | Fail |
| 4 | Pressure should be added up over the crate's surface | Interpolate the pressure at surface points | Lift 1.16 in open liquid. 5 of 6 F4 cases miss | Fail, dropped |
| 5 | In a film, the particle sum is meaningless | Rounds 2 and 3, plus Archimedes' force in films (below) | All F4 cases pass. F2 misses: 99th percentile 9.95 ms, maximum 27.11 ms, 4 threads | Fail on F2 |
| 6 | The extra cost is work per body on one thread, and shape tables built during play | Spread that work over the threads, build the tables when a body is added, 6 threads. Same physics, apart from a coarser integral for the shapes | F4 to F8 pass, but a regression test fails (below) | Fail |

**The film model of rounds 5 and 6 is a deliberate buoyancy model.** In open liquid a crate receives the exact opposite of the impulses that it gives to the particles. In the direction in which its outline faces another solid closer than 4 to 6 cells, it receives the weight of the liquid that it displaces instead. The difference is not given to the other solid. If that solid is a crate, momentum is not conserved exactly. The model does not look at the crate's size or density.

### Round 6 in detail

This build is kept on the local branch `spike/liquid-round-6`. It is not merged.

| Gate | Round 6 build |
|---|---|
| F1 | Equal at all 3,600 ticks: 10 processes with 6 threads, and 1, 4 and 16 threads. The window was not compared |
| F2, 4 threads | **Miss** in 3 of 3 runs: 99th percentile 8.65 to 9.34 ms |
| F2, 6 threads | 99th percentile 6.92 to 7.60 ms in 9 runs. 7 runs pass. 2 have a single tick over 16 ms (32.90 and 34.00 ms) |
| F2, 8 threads | 99th percentile 6.38 to 7.62 ms in 3 runs. 2 pass. 1 has a single tick of 119.43 ms |
| F4 | Pass: 51.5% submerged. 40 × 40 and 12 × 12 at density 2.0 rest after 4.0 s and 4.9 s, density 1.2 at 0.0 cells, density 0.8 with its top at 104.1 (surface 100.6), current 141 cells |
| F5 | Pass: 4.72 cells |
| F6 | Pass: 5,000 particles, none outside or inside terrain, depth −0.11% |
| F7 | Pass: 0 wrong cells, 1 tick, 100.3%, 8 ticks |
| F8 | Pass: 127 to 251 cells, 6.9 s, feet 0.001 cells |

The single slow ticks fell on a different tick each time (168, 463, 2450, 3088 with 4 threads). That suggests a disturbance from outside, because the work per tick is the same in every run. The source was not found. An asset build was seen using the processor during one of these sessions.

**Between the test values:** 7 sizes from 6 to 40 cells with 6 densities from 0.3 to 3.0. 41 of 42 went where their density sends them within 30 s. The miss is 40 × 40 at density 0.9, placed on the floor of a full pool, where 462 particles start inside the crate and burst out. Without particles inside the crates, all 21 light cases pass. The two slowest F4 cases also passed from eight other places each.

**Why it does not count as a pass:**

1. **Jets.** The test `a_trapped_particle_does_not_blow_up_the_liquid` fails. One particle reaches 701 cells per second near a crate (tick 212), where the test allows 500. After the dam breach, up to 17 particles fly upwards at about 500 cells per second, and are still rising past a height of 380 cells. The committed solver exceeds 400 in 2 of 3,600 ticks, this build in 62. The limit of 500 comes from this project's own test, not from the specification. It was not changed to obtain a pass.
2. **Calm liquid stirs itself.** In an undisturbed pool the average speed grows from 2.5 cells per second after 5 s to 7.6 after 90 s and 10.0 after 150 s. In the committed solver it falls to 0.03. The surface stays level within about 1.3 cells, so the motion is inside. It starts with round 2. More iterations, less relaxation or no warm start do not remove it. No gate measures this. Whether it helps the crates to move was not tested.

**Is the approach itself the limit?** Not shown. Round 2 removes the strength, and rounds 5 and 6 meet every F4 case. The two faults above are side effects of the correction and the film model. Their causes are not established.

### Which crates are reliable in the committed solver

One crate in the F4 pool, 100 cells deep, one position, limits as in F4 (30 s).

Crates denser than the liquid, released at the surface. The value is the time to reach the floor, or the gap at which the crate hangs:

| Size | 1.1 | 1.2 | 1.5 | 2.0 | 3.0 |
|---|---|---|---|---|---|
| 12 | hangs at 84 | hangs at 78 | hangs at 43 | hangs at 5 | 2.5 s |
| 16 | hangs at 73 | hangs at 62 | hangs at 14 | 3.3 s | 2.2 s |
| 20 | hangs at 65 | hangs at 46 | hangs at 5 | 2.8 s | 1.9 s |
| 24 | hangs at 57 | hangs at 33 | hangs at 3 | 2.5 s | 1.8 s |
| 32 | hangs at 34 | hangs at 10 | 4.4 s | 2.2 s | 1.7 s |
| 40 | hangs at 18 | hangs at 6 | 2.8 s | 2.1 s | 1.7 s |

**Repeated from ten starts** (5 places, 2 settling times) on 23 December 2026. The value is the number of crates that are more than 2 cells above the floor after 10 s:

| Crate | Over 2 cells | Largest gap |
|---|---|---|
| 12, density 2.5 | 8 of 10 | 3.0 |
| 12, density 3.0 and 4.0 | 0 of 10 each | 1.7 and 1.4 |
| 16, density 2.0 | **6 of 10** | 3.0 |
| 16, density 2.5 and 3.0 | 0 of 10 each | 1.5 and 1.5 |
| 20 and 24, density 2.0 | 0 of 10 each | 1.6 and 1.5 |
| 32 and 40, density 1.5 | 0 of 10 each | 1.9 and 1.7 |
| 32 and 40, density 2.0 | 0 of 10 each | 1.4 and 1.4 |

The single run in the table above had shown 16 at density 2.0 as reliable. It is not.

Crates lighter than the liquid, released at the surface. The value is the submerged share, which should equal the density:

| Size | 0.3 | 0.5 | 0.7 | 0.8 | 0.9 |
|---|---|---|---|---|---|
| 12 | 0.25 | 0.43 | 0.66 | 0.75 | 0.88 |
| 16 | 0.25 | 0.45 | 0.67 | 0.77 | 0.89 |
| 24 | 0.27 | 0.47 | 0.67 | 0.78 | 0.91 |
| 32 | 0.28 | 0.49 | 0.69 | 0.79 | 0.94 |
| 40 | 0.28 | 0.49 | 0.69 | 0.80 | 0.92 |

**A light crate that starts on the floor never rises**, at any of these sizes and at densities 0.3 to 0.9.

**Water that comes later** (12 × 12 crate on a dry floor, 23 December 2026). A dam breaks beside it, or water enters through a small hole, each with the crate at two places. The water ends about 42 to 47 cells deep.

| Density | Floats after 30 s | Otherwise |
|---|---|---|
| 0.3 | 4 of 4 | |
| 0.5 | 1 of 4 | Hangs once at 12 cells, twice stays on the floor |
| 0.8 | 1 of 4 | Hangs at 4, 12 and 31 cells |

## F5 to F8

- **F5:** level 99.77 cells before the crate, 103.75 with it.
- **F6:** in a pool with walls 4 cells thick, with 12 crates dropped in over 3,600 ticks: no particle outside, none inside terrain at the end of any tick, no value that is not a number.
- **F7:** the crate had been asleep. Its fall through the removed area matches free fall to 100.3%. The opening is 16 cells high.
- **F8:** none of 48 impacts at 960 cells per second passed through 4 cells of ground. A crate stops a thrown walker, and liquid slows one from 400 to 76 cells per second in 15 ticks. All 10 walkers in a crater of radius 32 recovered.
- **F8, handover:** the feet move by 0.001 cells. The middle of a lying walker rises 2.00 cells when it stands up. The specification does not say which point it means. The boss decided on 22 December 2026 that it means the feet.

## Faults found and fixed

- A particle squeezed between a crate and the ground received an almost unlimited pressure and threw liquid out of the level. Of 5,000 particles, 3,296 were left at the end. A lower limit in the solver fixed it, with a regression test.
- Walkers that landed on uneven ground stayed physics bodies for ever. They now need only 2 cells of ground below them, so their sides can overlap a slope.
- The pacing fault described under F3.

## Not tested, and known limits

- Repeatability on other machines or with other builds.
- How the liquid looks and feels. The boss watched the scene and saw no stutter. The look of the liquid was not commented on.
- Crates that start between the surface and the floor, crates that are not square, and several crates that touch in liquid.
- Standing walkers ignore liquid and crates. Walkers that rest on a crate stay physics bodies.
- After the breach, single splashes reach about 320 cells per second, faster than the height of the pool explains (about 177).
- Free-falling liquid high in a level falls about 1.4% too slowly, because of rounding (found by the review).

## Pictures

Reference scene in the viewer's window. Before the breach (tick 890) and after it (tick 1000), and a throw (tick 160). Dark crates are heavy, and in the first picture some of them hang above the floor. That is the F4 miss.

![Before the breach](before-breach.png)
![After the breach](after-breach.png)
![A throw](throw.png)
