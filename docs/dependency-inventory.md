# Dependency inventory

Every direct dependency of the game's workspace, as ADR 0044 (Accepted) asks. `Cargo.lock` lists the rest. The workspaces in `spikes/` and `tools/` are not shipped and are not listed.

| Crate | Used by | Version | Licence | Why |
|---|---|---|---|---|
| `rapier2d` | `sim` | =0.36.1, feature `enhanced-determinism` | Apache-2.0 | Rigid bodies, joints and contacts. The physics spike proved it: `docs/physics-spike/decision.md`. The version is exact, because an upgrade can change results |
| `rayon` | `sim` | 1 | MIT OR Apache-2.0 | Threads for the liquid. With one thread the tick misses its limit. Accepted with the spike on 23 December 2026 |

`bevy` =0.20.1 is approved for `game` and comes with group 4 of `add-sandbox-level`. `deny.toml` forbids it everywhere else.

## Rules

These follow ADR 0061 (Proposed, adopted here as a project choice).

- `Cargo.lock` is committed, and every check runs with `--locked`.
- Cargo refuses versions younger than 7 days: `.cargo/config.toml`.
- `cargo deny --locked check` reports advisories, licences, forbidden crates and unknown sources. It needs `cargo-deny` 0.22 or later, and downloads the advisory database.
- Run it when a dependency changes, and at least once a month while work continues. There is no CI that would do it.
- A new direct dependency needs a row here and a place in an approved design.
- An upgrade of `rapier2d`, `rayon` or the compiler needs the full repeatability check and new replays: replays belong to one build.
- No software bill of materials is made, because nothing is released yet.
