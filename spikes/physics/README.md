# Physics feasibility spike

**Not shipped.** This workspace answers one question: can the recommended stack carry the game's physics on the boss's machine? It belongs to the OpenSpec change `prove-physics-feasibility`. The game's own code is written again later, informed by the results in `docs/physics-spike/`.

- `sim` is the simulation: terrain grid, liquid, crates, catapult and walkers. It knows nothing about Bevy.
- `viewer` shows the reference scene with simple shapes.

## Watch the scene

```sh
cd spikes/physics
env -u RUSTUP_TOOLCHAIN cargo run --locked --release -p viewer
```

| Key | Effect |
|---|---|
| Space | Pause or continue |
| Right arrow | One tick, while paused |
| R | Restart |
| Escape | Close |

The scene is a fixed script of 60 seconds. It throws walkers every 10 seconds and removes a circle of ground every 5 seconds. The dam breaks after 15 seconds. Light brown crates are light, dark ones are heavy. Green walkers are agents on the grid, pink ones are physics bodies.

## Run the gates

Run these from this folder, after `env -u RUSTUP_TOOLCHAIN cargo build --locked --release --workspace`. Each command prints every value with its limit, and exits with 0 only when the gate passes.

| Gate | Command | Notes |
|---|---|---|
| F1 | `target/release/viewer trace /tmp/window.trace && target/release/gates f1 /tmp/window.trace` | About 3 minutes |
| F2 | `target/release/gates f2` | Three runs. Close other heavy programs first |
| F3 | `target/release/viewer gate /tmp/fullscreen.trace` | Fullscreen for about 70 seconds. The screen must be on, and the window must stay in front |
| F4 to F8 | `target/release/gates f4` (or `f5`, `f6`, `f7`, `f8`) | Also part of `cargo test` |

`target/release/viewer shots <folder>` saves pictures of the scene at fixed ticks.

`RUSTUP_TOOLCHAIN` overrides `rust-toolchain.toml`, so the commands above remove it. Cargo versions before 1.100 ignore the 7-day release-age rule in `.cargo/config.toml`.

## Direct dependencies (ADR 0044)

| Crate | Used by | Reason |
|---|---|---|
| `rapier2d` 0.36.1 | `sim` | Rigid bodies, joints, motors and continuous collision detection. Writing these is far more work than the spike itself. `enhanced-determinism` makes its results repeatable |
| `rayon` 1 | `sim` | Spreads the liquid over several cores. On one thread the liquid alone needs more than the 8 ms limit. The standard library has threads, but no pool that divides loops |
| `bevy` 0.20.1 | `viewer` | Window, input and 2D drawing. Only the 2D, Wayland and text features are on. Audio, X11 and gamepads are off |
