# Physics spike: decision record

Status: **waiting for the boss's answer on the liquid.** Measured on 22 December 2026. Every number is from [results.md](results.md).

## Verdict

**The spike does not pass in full: 6 of 8 gates pass, F3 and F4 miss.** The boss has accepted the F3 miss for now. F4 still misses after six more rounds, so `add-sandbox-level` stays blocked until the boss accepts the limits below or decides otherwise.

| Gate | Verdict | Source in results.md |
|---|---|---|
| F1, F2, F5, F6, F7, F8 | Pass | Sections F1, F2, and F5 to F8 |
| F3 | Miss, accepted for now: 120 long frame intervals, limit 18 | Section F3 |
| F4 | Miss: small crates hang in calm liquid instead of sinking or rising | Section F4 |

These verdicts are for the committed solver. No change from the six rounds is in it.

## The boss's answers, 22 December 2026

> "up to 6 more round on the crates if necessary, no stutter, feet is fine"

| Question | Answer | Consequence |
|---|---|---|
| F3, display | The boss watched the scene and saw no stutter | The miss is accepted for now and stays recorded as a miss. Measure F3 again after the next COSMIC or Mesa update |
| F8, position | A walker's position means its feet | F8 passes with this reading |
| F4, liquid | Up to 6 more rounds | All 6 used, none passed. See below |

## What the six rounds showed

- **The cause is found.** Calm particles form a crystal, and the solver's pressure in it is not equal in all directions. This gives the liquid the strength of a weak solid. A second cause is the film under a crate, which holds too few particles to measure a pressure.
- **Round 6 meets every F4 case.** Of 42 other combinations of size and density, 41 pass. The last one passes too when no liquid starts inside the crate.
- **Round 6 still fails.** It throws jets of particles after the dam breach, which an existing test forbids. It also makes calm liquid stir itself, and it needs 6 threads for F2.

## Decisions for the boss

### 1. The liquid (F4)

| Option | Consequence |
|---|---|
| **A. Accept limits on level design (recommended)** | Keep the committed solver and the rules below. F4 stays recorded as a miss |
| B. Allow more rounds on the round 6 build | They would have to remove the jets and the stirring. Success is not certain. The build is on the local branch `spike/liquid-round-6` |

Rules for option A, from one crate in a pool 100 cells deep:

| A level may rely on | Measured |
|---|---|
| Crates of density 0.3 to 0.9 float when they start at the surface | Sizes 12 to 40, submerged share within 0.07 of the density |
| Crates of density 2.0 or more sink to the floor | Sizes 16 to 40. A 12 × 12 crate needs density 3.0 |
| Crates of density 1.5 sink to the floor | Only sizes 32 and 40 |

| A level must not rely on | Measured |
|---|---|
| Any crate of density 1.1 or 1.2 sinking | Hangs at every size up to 40 |
| A light crate rising from the floor | Stays on the floor at every size and density |

### 2. The meaning of "on the floor" in F4

The specification says that the heavy crate "rests on the floor". It gives no distance. The spike reads this as **at most 2 cells above the floor**, one particle's diameter, because a film of liquid stays trapped below a crate. The committed 40 × 40 crate rests 1.33 cells above the floor, so it passes only with such a tolerance. This reading was chosen during the spike and was not approved. Accepting the spike accepts it.

### 3. The dependency `rayon`

`rayon` 1 was added **after** the stack was approved. Reason: on one thread a tick takes 18.69 ms at the 99th percentile (median 14.19 ms), and the limit is 8 ms. The standard library has threads, but no pool that divides loops. The results are equal with any number of threads (F1). Without `rayon`, the liquid needs far fewer particles or a thread pool written for this project. Accepting the spike accepts this dependency.

## What the results support

- **Keep `rapier2d`, the grid terrain and the catapult design.** F1, F7 and F8 pass.
- **Keep the in-house liquid over `salva2d`.** The fallback misses F2, F5 and F6 and does not solve F4.
- **Keep Bevy as a replaceable shell.** The simulation runs without it, with equal results (F1).
- **Limit found:** 5,000 particles with 4 threads leave 1.47 ms below the F2 limit at the 99th percentile.

## Not tested

Other machines, the look and feel of the liquid, walking agents in liquid, crates that are not square, and crates that start between the surface and the floor. The round 6 build had no independent review, because it did not pass, and its window run was not compared. See "Not tested, and known limits" in results.md.

## Acceptance

Not given yet.
