# Design

## Context

See proposal.md for the motivation and `docs/technical-comparison.md` for versions, sources and measurements. The boss approved the spike on 22 December 2026 with this stack and the limits of 8 ms per tick, 5,000 particles and 100 walkers. The other numeric limits were chosen for this spike and come with that approval.

Target machine, read on 22 December 2026: Fedora 44, COSMIC on Wayland, Ryzen 7 7800X3D (16 threads), 62 GiB of memory, Intel Arc Pro B50 with Mesa 26.3.2, one display of 3440 × 1440 set to 60 Hz.

## Goals / Non-Goals

**Goals:**

- Test the riskiest part first: the liquid.
- Produce evidence that can be rerun with one command per gate.
- Give the boss a clear pass, or a clear failure with options.

**Non-Goals:**

- Reusable or polished code. The shipping code is written again in `add-sandbox-level`, informed by the spike.
- Attractive liquid rendering. Particles drawn as discs are enough.
- Repeatability across different machines. There is only one machine to test on.

## Decisions

### Reference scene

One scene serves F1, F2 and F3. Smaller scenes test F4 to F8.

| Element | Amount |
|---|---|
| Terrain | 1,024 × 512 cells, 16 cells per simulated metre |
| Liquid | 5,000 particles of radius 1 cell, in a pool behind a breakable wall |
| Walkers | 100, each 6 × 10 cells. Standing agents only, because walking is out of scope |
| Crates | 30 of 12 × 12 cells, with mixed densities |
| Catapult | 1, which throws 10 walkers every 10 simulated seconds |
| Terrain removal | One circle of radius 32 cells every 5 simulated seconds. One of them breaches the pool |

The inputs are a fixed list in the spike, so that every run is the same.

### Gates

| Gate | Proves | Spec |
|---|---|---|
| F1 | Repeatable results | `simulation-timestep` |
| F2 | Tick cost | `simulation-timestep` |
| F3 | Smooth display | `simulation-timestep` |
| F4 | Liquid pushes bodies | `liquid-dynamics` |
| F5 | Bodies push liquid | `liquid-dynamics` |
| F6 | Liquid is conserved and contained | `liquid-dynamics` |
| F7 | Terrain removal | `destructible-terrain` |
| F8 | Catapult and walker handover | `launch-mechanics` |

### Two crates: `sim` and `viewer`

`sim` holds the simulation and must not depend on Bevy. `viewer` displays it. This is the separation that the game needs, and it lets F1, F2 and F4 to F8 run without a window. ADR 0031 (Accepted) asks for tests at the smallest useful boundary, which is `sim`.

### Liquid: in-house position-based particles, with a named fallback

The solver uses position-based fluids. Particles test the terrain grid directly. Particles and bodies exchange equal and opposite impulses, which are applied to Rapier bodies in a fixed order. Neighbour search uses a sorted grid. If threads are used, each particle gathers from its neighbours and writes only its own result, so the order of threads cannot change a sum.

Alternatives:

- `salva2d` as shipped fails F1 and is unstable with moving bodies.
- `salva2d` with three fixes is repeatable on one thread, but cost about 32.8 ms per frame at 5,000 particles in the measured scene.
- A cellular liquid cannot push or float bodies without faking the forces.

**Stop rule.** If F2, F4, F5 or F6 still fails after two rounds of tuning, stop tuning. Test a patched copy of `salva2d` on one thread with 2,000 particles, and report that result against the same gates. If this also fails, record the failure and give the boss the options. Do not lower a limit to obtain a pass.

### Terrain: an owned grid with box colliders

The grid of cells is the only source of truth. It is divided into chunks of 64 × 64 cells. When a chunk changes, its solid cells are merged into boxes in a fixed scan order, and that chunk's colliders are replaced. Bodies touching the chunk are woken.

Rapier's `Voxels` collider is not used, because a ball touching it crashes version 0.36.1 (issue #1043, reproduced). Outline segments are the alternative if box edges make bodies catch.

### Walkers: agent, then body, then agent

Walkers are positions on the grid until thrown. A thrown walker becomes a capsule body with continuous collision detection. The handover rules are in `launch-mechanics`.

### Repeatability rules

- `rapier2d` with `enhanced-determinism` and without `simd8`.
- No default `HashMap` or `HashSet` in `sim`. Clippy's `disallowed-types` setting enforces this.
- The state hash covers the bits of every position, rotation and velocity, the terrain cells and the walker states.
- F1 compares separate processes. Runs inside one process can share a hash seed and hide a fault.

### Dependencies

`rapier2d` 0.36.1, `rayon` 1 for the liquid's threads (added after the approval, because one thread cannot meet F2), and `bevy` 0.20.1 with only its 2D and Wayland features. The toolchain is Rust 1.100.1. Cargo's `global-min-publish-age` is set to 7 days (ADR 0061, Proposed, adopted as a project choice). Each direct dependency is justified in the spike's README (ADR 0044, Accepted).

### Answers from the boss, 22 December 2026

- **F3:** the boss watched the scene and saw no stutter. The miss is accepted for now. The requirement and its limit stay as they are, the result stays a miss, and F3 is measured again after the next COSMIC or Mesa update.
- **F8:** a walker's position means its feet.
- **F4:** up to six more rounds after the two in the stop rule. All six were used without a pass. They are recorded in `docs/physics-spike/results.md`.

### Acceptance, 23 December 2026

The boss accepted the spike with limits. F3 and F4 stay misses. The specifications were changed to the accepted limits before this change was archived, so that they state nothing that is known to be false. The original requirements are in the Git history and in `docs/physics-spike/results.md`.

## Risks / Trade-offs

- [The in-house liquid is unstable or too slow] → It is built and tested before the catapult and display, with the stop rule above.
- [The physics gates pass, but the liquid looks or feels wrong] → The boss watches the displayed scene before accepting the decision record. The gates cannot judge feel.
- [Merged boxes make sliding bodies catch on edges] → Record it. Try outline segments if F7 or F8 fails because of it.
- [Other programs disturb the timing] → Record the system load, run F2 three times and report every run. Each run must pass.
- [Bevy's dependency tree is large] → Only `viewer` uses it, so it can be replaced without touching `sim`.
- [A Rapier upgrade changes results] → Pin the exact version. Repeatability is promised only for the same build.
