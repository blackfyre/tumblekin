# Proposal

## Why

The game depends on destructible terrain, thrown walkers and a liquid that both pushes and is pushed by solid bodies, all in one repeatable simulation. No maintained Rust library provides this combination as shipped (`docs/technical-comparison.md`), so it must be proven on the boss's machine before any game is built on it.

## What Changes

- A feasibility spike with one reference scene: terrain that can be carved, a catapult that throws walkers, crates, and a liquid coupled both ways with them.
- Eight numeric gates, F1 to F8, for determinism, cost, presentation and physical behaviour.
- An in-house particle liquid is tried first. A patched `salva2d` is the measured fallback.
- A decision record that states pass or fail per gate, the chosen stack and the limits found. The boss accepts or rejects it.

Out of scope: walking behaviour, skills, an exit, levels, sound, art, menus, saved replays, packaging, more than one liquid, pourable sand, and support for any other machine. The spike code is not shipped.

## Capabilities

### New Capabilities

- `simulation-timestep`: how simulated time advances, that results repeat exactly, and what a tick may cost.
- `liquid-dynamics`: how liquid flows, conserves its amount, and exchanges forces with solid bodies.
- `destructible-terrain`: how ground is removed, and how bodies and liquid respond.
- `launch-mechanics`: how a catapult throws walkers, and how a walker changes to a physics body and back.

### Modified Capabilities

None.

## Impact

- New code only in `spikes/physics/`, a separate Cargo workspace that is never shipped, with its own lockfile and toolchain pin.
- New documents in `docs/physics-spike/`: the test method, results and decision record.
- New dependencies, in the spike only: `rapier2d` and `bevy`, and `salva2d` if the fallback is needed.
- `add-sandbox-level` is blocked until this change's decision record states a pass and the boss accepts it.
