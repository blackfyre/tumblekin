# Assumptions

## Starting point

Answers to the bootstrap checklist of ADR 0140 (Proposed), given on 23 December 2026. The project is a local desktop game without a server or a database.

| # | Item | Answer | Evidence or reason |
|---|---|---|---|
| 1 | Pinned toolchain, services started by one command | Done; no services | `rust-toolchain.toml` in each workspace. The game uses no service |
| 2 | Container image and health endpoints | Not applicable | The game is a desktop program. Nothing is hosted |
| 3 | Configuration read in one place and checked at start | Not applicable yet | The game has no configuration. If options are added, this item applies |
| 4 | Structured logs and tracing | Not applicable | `AGENTS.md` forbids telemetry. Errors go to the player and to standard error |
| 5 | Module layout with a boundary check | Done | `crates/sim` holds rules and state, `crates/game` everything that touches the machine. `deny.toml` forbids the engine outside `game`, and `cargo tree -p sim` shows it |
| 6 | Database migrations | Not applicable | There is no database. Replays carry a format version and belong to one build |
| 7 | CI enforces the lockfile and scans dependencies | Partly | The release build uses `--locked` and refuses a crate with another licence: `docs/builds.md`. `cargo deny --locked check` runs locally |
| 8 | CI checks commit messages | Deviation | No CI. Nothing is generated from the messages |
| 9 | Merge gate on pull requests | Deviation: not enforced | The repository is public since 23 December 2026, but the work does not use pull requests yet. `docs/studio.md` states who checks and reviews |
| 10 | Documentation skeleton | Deviation | OpenSpec holds requirements and decisions, so there is no `docs/adr/`. Deviations from the framework stand in this file and in `docs/studio.md`. There is no glossary: the specifications define their terms |
| 11 | Deployment and an end-to-end check before the first feature | Not applicable | Nothing is deployed. Tests run the whole simulation through the entry point that the game uses |

Items 7 to 9 apply again since the repository became public on 23 December 2026. On the same day, the boss asked for a release build of every code change that reaches `main`. CI that runs all checks for each commit and a merge gate are open decisions of the boss.
