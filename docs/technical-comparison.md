# Technical comparison

Status: the boss approved this stack for the physics spike on 22 December 2026. The spike's results decide whether it is kept. All versions, dates and issues were read from crates.io, GitHub and project documentation on that day, except where a later date is given.

## Recommendation

| Part | Recommendation | Confidence |
|---|---|---|
| Rigid bodies | `rapier2d` 0.36.1 with `enhanced-determinism` | High |
| Terrain | A grid of cells that the game owns, turned into solid box colliders per chunk. Not Rapier's `Voxels` shape | Medium |
| Liquid | A small in-house particle solver (position-based fluids) that collides directly with the terrain grid | Medium: unproven here, so the spike tests it first |
| Liquid fallback | `salva2d` 0.11.0 with three local fixes, single-threaded, about 2,000 particles | Measured |
| Engine | Bevy 0.20.1 as a replaceable shell around an engine-free simulation crate | Medium |
| Timestep | Fixed 60 Hz tick with a fixed number of internal substeps | High |
| Walkers | Kinematic agents on the terrain grid that become rigid bodies when thrown | High |

The deciding factor is determinism. Replays and automated "can this level be solved" tests need the same input to give the same result every time. Rapier supports that. The only maintained Rust fluid library does not, as shipped.

## Rigid bodies

| Option | Latest release | Strengths | Weaknesses |
|---|---|---|---|
| **`rapier2d`** | 0.36.1, 10 October 2026 | Pure Rust. Documents local determinism by default and cross-platform determinism with `enhanced-determinism`, including with its `parallel` feature [1]. No engine needed. About 45 crates | The `Voxels` collider has open bugs (below). Breaking changes between minor versions |
| `boxdd` (Box2D bindings) | 0.8.0, 11 December 2026 | Box2D documents cross-platform determinism. Exposes a state hash and buoyancy forces. About 10 crates | Bindings by a small project (13 GitHub stars). Builds a Box2D 3.3 development revision, not a release. Needs a C17 compiler. No fluids |
| `avian2d` | 0.8.0, 20 October 2026 | Native to Bevy. Has an `enhanced-determinism` feature | Tied to Bevy, so the simulation could not stand alone. No fluids |

`rapier2d` wins because it is pure Rust, independent of the engine and explicit about determinism. `boxdd` is the credible alternative if Rapier fails.

**Avoid Rapier's `Voxels` collider for now.** It looks ideal for destructible terrain, but a ball touching it crashes the solver in 0.36.1 (open issue [#1043](https://github.com/dimforge/rapier/issues/1043)). This was reproduced here: 20 balls on voxel terrain panicked with `stale ContactRef manifold ordinal`. The same test with capsules and with boxes ran 1,200 steps without a panic.

## Fluids

| Option | Two-way coupling with rigid bodies | Destructible terrain | Cost | Determinism |
|---|---|---|---|---|
| **In-house particles (position-based fluids [3])** | Yes, by exchanging impulses. We must write it | Good: particles test the terrain grid directly, so a removed cell opens at once | Not measured. Gate F2 decides | In our control: ordered neighbour lists and no order-dependent parallel sums |
| `salva2d` 0.11.0 | Yes, built in, but faulty as shipped | Weak: it samples collider surfaces into boundary particles, which must be rebuilt when terrain changes | Measured below | **No, as shipped.** Single-threaded only after two fixes |
| MPM or FLIP (particles plus grid) | Possible, but complex | Good | Not measured. Usually run on the GPU | Hard on the GPU |
| Cellular or falling-sand grid | Poor: cells have no momentum, so push and buoyancy must be faked | Excellent: terrain and liquid share one grid | Expected to be the cheapest. Not measured | Easy |
| Hybrid: grid terrain with particle liquid | As for particles | Good | As for particles | As for particles |

The measured values are for `salva2d` only. The other ratings in this table are engineering judgement, except where a source is named.

The recommendation is the hybrid row: a grid for terrain and particles for liquid. A pure cellular liquid is the simplest, but it does not meet the request for real fluid dynamics that push and float bodies. If pourable sand is added later, it fits the terrain grid as falling cells.

GPU libraries were ruled out. The README of Dimforge's `nexus` (0.7.0, 11 October 2026) says that its particle module has one-way coupling only. `wgsparkl` has two-way coupling, but has had no commit since 7 April 2025.

### Is `salva2d` maintained?

Yes, lightly. Version 0.11.0 was released on 1 November 2026 and supports `rapier2d` `^0.36.1`, the current version. The previous releases were 0.10.0 in August 2026 and 0.9.0 in February 2024. The repository has 23 open issues and pull requests, some dating from 2019 and 2020.

### Second search, 24 December 2026

crates.io was searched again for a liquid that could replace the project's own. The crates were compared by their description only. **Nothing newer was tested.**

| Crate | What was found |
|---|---|
| `salva2d` 0.11.0 | Still the closest match, with the faults measured below |
| `liquidfun` 0.8.0 | From 2015 |
| `libliquidfun-sys` 0.4.0, `bevy_liquidfun` 0.1.0 | From August 2024, tied to Box2D |
| `bevy_fluid` 0.1.0, `kosm-mpm` 0.0.1 | Describe themselves as GPU simulations |
| `tinysph` 0.1.0, `pravash` 1.3.0 | Few downloads |
| `bevy_falling_sand` 0.8.0 | Tied to Bevy |

No crate was found that can replace the liquid as it is.

### What was measured

A throwaway harness, kept outside this repository, ran `salva2d` 0.11.0 with `rapier2d` 0.36.1 on the boss's machine (Ryzen 7 7800X3D, Rust 1.100.1, release build). The scene was a pool with 20 floating boxes at half the liquid's density.

1. **Stability.** As shipped, boxes were thrown out of the pool, up to 177 m high in the 5,000-particle run at 60 Hz. Open issue [#74](https://github.com/dimforge/salva/issues/74) describes the cause: a velocity is computed at the wrong point. With its suggested fix, the boxes floated normally at 200 Hz.
2. **Determinism.** Six runs of the same scene in separate processes gave six different results. There are two causes, both randomised container orders:
   - the coupling table, already reported in pull request [#71](https://github.com/dimforge/salva/pull/71), which is not merged;
   - the surface sampler (`src/sampling/ray_sampling.rs`), which that pull request does not change. No issue reporting it was found among the open ones.

   With both fixed, all six single-threaded runs were identical. With the multithreaded mode, four runs still gave four different results.
3. **Cost**, with the fixes, at 200 steps per second (the rate that salva's own example uses). A 60 Hz frame has a budget of 16.7 ms and needs 3.33 solver steps:

| Particles | Mode | Mean per step | Liquid cost per frame | Deterministic |
|---:|---|---:|---:|---|
| 2,000 | Single thread | 2.66 ms | about 8.9 ms | Yes |
| 5,000 | Single thread | 9.83 ms | about 32.8 ms | Yes |
| 5,000 | Multithreaded | 3.09 ms | about 10.3 ms | No |
| 10,000 | Multithreaded | 5.81 ms | about 19.4 ms | No |

So `salva2d` can be affordable at 5,000 particles or deterministic, but not both.

Limits of this evidence: one scene, runs of 1 to 2 simulated seconds, one machine, and default solver settings. Determinism was tested with 1,500 particles, and between runs on this machine only. The stability of the fixed version at 60 Hz was not measured.

### Why write a solver

ADR 0044 (Accepted) asks for in-house code when the needed part is small and well understood, and a dependency when it needs deep expertise. A fluid solver sits between the two. The case for writing it is specific: the available library fails a hard requirement, and its boundary method suits fixed shapes better than terrain that changes. ADR 0044 also permits adopting a library's source when the licence allows it, so the fallback is a patched copy of `salva2d` (Apache-2.0) with attribution.

The main risk is that a stable solver with convincing buoyancy takes more tuning than expected. The spike therefore starts with it, and limits the tuning before falling back.

## Engine or framework

| Option | Latest stable | Crates on Linux | Strengths | Weaknesses |
|---|---|---:|---|---|
| **Bevy** | 0.20.1, 28 October 2026 | 364 with the 2D and Wayland features | Rendering, input, text, UI, audio and custom shaders in one place. Wayland support is a default feature | Large dependency tree. A breaking release about every four to five months. Needs Rust 1.97.1 or later |
| macroquad | 0.4.16, 30 July 2026 | 30 | Very small and simple. Includes text and audio | Uses X11 by default. Its windowing library calls its Wayland backend "currently unstable", with an open bug in which releasing a key can block forever ([miniquad #702](https://github.com/not-fl3/miniquad/issues/702)) |
| winit with wgpu | winit 0.30.13, 2 March 2026; wgpu 31.0.1, 5 December 2026 | 118 | Full control, and a mature base that Bevy also uses | Sprites, text, UI and audio must be written or added separately |

Bevy is recommended because the game needs all of those features and native Wayland. Under ADR 0044, its size is a real cost. The mitigation is that the simulation crate must not depend on Bevy, so that the shell can be replaced. If the boss prefers a small dependency tree, winit with wgpu is the alternative.

Bevy's own scheduling is not used for simulation order. The simulation is one function call per tick.

## Determinism and fixed timestep

- **Tick.** 60 ticks per second, with a fixed number of substeps per tick. Rendering interpolates between ticks. If the machine falls behind, the game slows down. It never changes the step size.
- **Inputs.** Player actions are recorded with their tick number. A replay is the starting level, a seed, the build identity and those actions.
- **Rapier's conditions** [1]: the same version, the same initial values, and bodies added and removed in the same order. With `enhanced-determinism`, start values must also avoid the standard `sin`, `cos` and similar functions. The `simd8` feature must stay off.
- **Our code.** No clock, no unseeded randomness, no default `HashMap` or `HashSet` iteration, and no parallel sum whose order can vary. The `salva2d` results show how easily this goes wrong.
- **Test.** Hash the full state at every tick, and compare across separate processes and thread counts. Runs within one process can share a hash seed and hide the fault.

The claim is limited to the same build on the same machine. Determinism across different machines is plausible with Rapier, but this project has one machine and cannot test it. A replay may stop matching after any dependency or compiler upgrade.

## Walkers: bodies or agents?

| Option | Advantage | Disadvantage |
|---|---|---|
| Always rigid bodies | One system. Pushing works without extra code | Walking, stairs and turning become unreliable. The crowd jams and jostles. Skills need exact positions |
| Always kinematic | Exact, cheap and predictable | Cannot be thrown, float or tumble |
| **Kinematic, becoming bodies when thrown** | Exact walking, with real physics when it matters | Two states, and the change between them must be well defined |

A walker becomes a body when a catapult throws it, a moving body hits it hard enough, or liquid lifts it. It returns to walking once it is slow and supported by ground. Use a capsule for the body, because balls and voxel terrain are the crashing combination.

## Supply chain

The boss's 7-day release-age rule comes from ADR 0061, item 6. That ADR is **Proposed**, not Accepted, so following it is a project choice, as it is in `palette-wallpapers`.

- Cargo has supported this directly since Rust 1.100: `registry.global-min-publish-age = "7 days"` [2]. It was tested here with 1.100.1, and it held back a `smallvec` release that was 3 days old.
- Every version recommended above is more than 7 days old. The newest release considered is `boxdd` 0.8.0, at 11 days.
- All recommended crates are under Apache-2.0, or MIT or Apache-2.0. Their transitive licences have not been audited.

## Architecture decisions consulted

VeryADR catalogue `2026-12-10.3cfaea132c98`. `adr.check_compatibility` returned relevant guidance and flagged no conflict.

| ADR | Status | Use here |
|---|---|---|
| 0044 Minimise vendor code dependencies | Accepted | Engine and fluid solver choice |
| 0031 Define test boundaries around architectural risk | Accepted | Test the simulation without the engine; deterministic tests |
| 0077 Tier slow test suites | Accepted | In-process simulation tests stay untiered and always run |
| 0061 Secure the software supply chain | Proposed | Lockfile and 7-day release age |
| 0138 Assess architecture risk before build | Proposed | Unproven technology and performance are tested first |
| 0140 Bootstrap checklist for new projects | Proposed | To be applied when the shipping workspace is created. Most items concern servers and will not apply |

The searches found no ADR on Rust, game engines, physics or simulation, so those choices rest on this document.

## References

1. <https://www.rapier.rs/docs/user_guides/rust/determinism/>
2. <https://doc.rust-lang.org/cargo/reference/config.html>
3. Macklin and Müller, "Position Based Fluids": <https://mmacklin.com/pbf_sig_preprint.pdf>
4. crates.io pages for each named crate, and the GitHub repositories `dimforge/rapier`, `dimforge/salva`, `dimforge/nexus`, `dimforge/wgsparkl`, `erincatto/box2d`, `Latias94/boxdd`, `avianphysics/avian`, `bevyengine/bevy`, `not-fl3/macroquad`, `not-fl3/miniquad`, `gfx-rs/wgpu` and `rust-windowing/winit`
