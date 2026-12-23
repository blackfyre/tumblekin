# Proposal

## Why

After the spike proves the physics, the boss needs something playable to judge whether the idea is fun. A single sandbox level shows walkers, skills, terrain, a catapult and liquid working together, without the cost of a campaign.

The boss decided on 22 December 2026 that the first playable uses the Lantern Falls art and that the camera scrolls.

**Start:** the boss accepted the physics spike with limits on 23 December 2026 and asked for this level. The spike is not a full pass: small crates hang in calm liquid (F4), and the display missed its target for even frames (F3). This change stays within the accepted limits in `openspec/specs/liquid-dynamics/`.

## What Changes

- One original sandbox level with no win or loss, containing a hatch, an exit, a pool, a catapult and crates.
- Walkers that walk, turn, fall, drown, get thrown and reach the exit.
- Three skills that the player assigns without a limit: dig, bridge and block.
- Sandbox tools: spawn walkers, place light or heavy crates, pour liquid, remove ground, fire the catapult, pause, single step and reset.
- A camera that scrolls, because the level is larger than the screen.
- The Lantern Falls art from the asset library, drawn from palette numbers with colour cycling.
- Recorded replays, and an automated test that proves the level's exit can be reached.
- The shipping Cargo workspace, its checks and a dependency inventory.

Every design choice here is a proposal that follows `docs/game-brief.md`.

Out of scope: a campaign, progression, scoring, a level editor, pourable sand, glue or cement, more than one liquid, any theme other than Lantern Falls, any walkers other than the wind-up Shibas, music and sound, multiplayer, controller and touch input, other machines, packaging and publishing.

## Capabilities

### New Capabilities

- `walker-behaviour`: how walkers move on their own, survive, die and are rescued.
- `walker-skills`: how the player assigns skills, and what each skill does.
- `sandbox-level`: the level's contents, tools and time controls.
- `level-view`: how the camera scrolls, and how the game shows a theme.
- `input-replay`: how a session is recorded, checked and played back.

### Modified Capabilities

- `launch-mechanics`: every load flies alike, the arm does not stop walkers below it, and a landed walker gets up wherever it lies.

This change relies on the other three capabilities that the physics spike added and does not alter them.

## Impact

- New Cargo workspace at the repository root: `crates/sim`, without an engine dependency, and `crates/game`.
- New `docs/dependency-inventory.md`.
- Spike code is not moved into the workspace. The shipping code is written again.
- Uses the finished asset library in `assets/` for the art, its metadata and the collision outlines.
- `README.md` and `AGENTS.md` change to describe the new status.
