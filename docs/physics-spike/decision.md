# Physics spike: decision record

Status: **waiting for the boss.** Measured on 22 December 2026. Every number is from [results.md](results.md).

## Verdict

**The spike does not pass yet: 6 of 8 gates pass, F3 and F4 miss.** `add-sandbox-level` therefore stays blocked.

| Gate | Verdict | Source in results.md |
|---|---|---|
| F1, F2, F5, F6, F7, F8 | Pass | Sections F1, F2, and F5 to F8 |
| F3 | Miss: 120 long frame intervals, limit 18. The same happens with the simulation stopped | Section F3 |
| F4 | Miss: small crates hang in calm liquid instead of sinking or floating | Section F4 |

## What the results support

- **Keep `rapier2d`, the grid terrain and the catapult design.** F1, F7 and F8 pass.
- **Keep the in-house liquid over `salva2d`.** The fallback misses F2, F5 and F6 and does not solve F4.
- **Keep Bevy as a replaceable shell.** The simulation runs without it, with equal results (F1).
- **Limits found:** 5,000 particles with 4 threads leave 1.47 ms below the F2 limit at the 99th percentile. Small crates near the liquid's density are unreliable.

## Decisions for the boss

### 1. The liquid (F4)

| Option | Consequence |
|---|---|
| **A. One more limited round (recommended)** | Continue with the longer reach and the agitation, the best direction found. It must pass all F4 cases and still pass F2. Success is not certain |
| B. Accept a limit on level design | Only large crates, or crates much lighter than the liquid, may rely on floating or sinking. F4 stays recorded as a miss |
| C. Change to `salva2d` | Not recommended: it misses more gates |

### 2. The display (F3)

| Option | Consequence |
|---|---|
| **A. Accept the miss for now, and measure again after the next COSMIC or Mesa update (recommended)** | The cause lies outside this project's code. Watch the scene first: if the stutter is visible, choose B |
| B. Investigate the display path | Test another compositor and the time at which each frame is really shown |

### 3. Meaning of "position" in the handover rule (F8)

Recommended: the feet. The middle of the walker rises 2 cells when it stands up, so F8 would miss if the rule meant the middle.

## Not tested

Other machines, the look and feel of the liquid, walking agents in liquid, and the cost of option 1A. See "Not tested, and known limits" in results.md.

## The boss's answer

Not given yet.
