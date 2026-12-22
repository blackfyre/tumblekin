# Proposal

## Why

After the spike proves the physics, the boss needs something playable to judge whether the idea is fun. A single sandbox level shows walkers, skills, terrain, a catapult and liquid working together, without the cost of a campaign.

**Blocked:** this change must not start until the decision record of `prove-physics-feasibility` states a pass and the boss accepts it. If the spike chooses its fallback, revise this change first.

## What Changes

- One original sandbox level with no win or loss, containing a hatch, an exit, a pool, a catapult and crates.
- Walkers that walk, turn, fall, drown, get thrown and reach the exit.
- Three skills that the player assigns without a limit: dig, bridge and block.
- Sandbox tools: spawn walkers, place crates, pour liquid, remove ground, fire the catapult, pause, single step and reset.
- Recorded replays, and an automated test that proves the level's exit can be reached.
- The shipping Cargo workspace, its checks and a dependency inventory.

Every design choice here is a proposal that follows `docs/game-brief.md`.

Out of scope: a campaign, progression, scoring, a level editor, pourable sand, glue or cement, more than one liquid, final art, music and sound, multiplayer, controller and touch input, other machines, packaging and publishing.

## Capabilities

### New Capabilities

- `walker-behaviour`: how walkers move on their own, survive, die and are rescued.
- `walker-skills`: how the player assigns skills, and what each skill does.
- `sandbox-level`: the level's contents, tools and time controls.
- `input-replay`: how a session is recorded, checked and played back.

### Modified Capabilities

None. This change relies on the four capabilities that `prove-physics-feasibility` adds and does not alter them.

## Impact

- New Cargo workspace at the repository root: `crates/sim`, without an engine dependency, and `crates/game`.
- New `docs/dependency-inventory.md`.
- Spike code is not moved into the workspace. The shipping code is written again.
- `README.md` and `AGENTS.md` change to describe the new status.
