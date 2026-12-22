# Design

## Context

This change starts only after the boss accepts the decision record of `prove-physics-feasibility`. It assumes that the spike confirmed the recommended stack. If it did not, revise this design first. Physical behaviour and tick cost are already specified by that change.

The boss confirmed on 22 December 2026 that the first playable is a practice mode with a catapult and without pourable sand. All sizes, speeds and limits in the specs are still proposals.

## Goals / Non-Goals

**Goals:**

- A playable level that the boss can judge for fun.
- A simulation that is fully testable without a window.

**Non-Goals:**

- A general level format or editor. The level is defined in code.
- Final appearance. Placeholder art is made of simple original shapes.

## Decisions

### Two crates

`crates/sim` holds all rules and state and has no engine dependency. `crates/game` holds the window, drawing, input and file access. A check on `cargo tree` keeps Bevy out of `sim`. More crates are not justified yet.

### One entry point per tick

`sim` receives a list of player actions and advances one tick. The game, replays and tests all use this entry point, so a test exercises the same rules as play. This follows ADR 0031 (Accepted). These tests run in one process without external services, so ADR 0077 (Accepted) leaves them untiered, and all of them run on every check.

### Walkers use the grid

Walking, climbing and the skills read and write terrain cells directly. Walkers become capsule bodies only when thrown, hit hard or lifted by liquid, as the spike proved. Always using bodies was rejected, because steps and turning would depend on contact solving.

### One rule for deadly impacts

Falls and throws use the same impact speed limit. At 16 cells per metre and normal gravity, 200 cells per second is a fall of about 127 cells. A separate fall distance was rejected, because it could not judge a throw.

### Replay format

A versioned text file with a size limit, checked fully before use. Files may come from other people, so they are treated as untrusted. Saving writes a temporary file and then renames it, which protects an existing replay. The build identity includes the commit, the lockfile hash and the compiler version. Replays are not promised to work across builds.

### Dependencies and supply chain

The versions come from the spike's decision record. Each direct dependency is listed and justified in `docs/dependency-inventory.md` (ADR 0044, Accepted). The lockfile is committed and the 7-day minimum release age applies (ADR 0061, Proposed, adopted as a project choice). `cargo-deny` checks licences and advisories. There is no CI, because the repository has no remote. The checks run locally until the boss decides otherwise.

The bootstrap checklist of ADR 0140 (Proposed) is answered in `docs/assumptions.md`. Items about servers, containers and deployment are marked as not applicable.

## Risks / Trade-offs

- [The level works but is not fun] → The boss plays it before any further work is planned. That is the purpose of this change.
- [Walkers flicker between walking and floating at the waterline] → Use different thresholds for entering and leaving the floating state, and test at the boundary.
- [Terrain changes from skills exceed the tick budget with 100 walkers] → Rerun the tick cost gate with 100 active walkers, 20 of them digging.
- [An upgrade breaks stored solutions] → The level check then fails visibly. Record a new solution as part of the upgrade.
