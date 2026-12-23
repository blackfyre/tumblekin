# Dependency inventory

Every direct dependency of the game's workspace, as ADR 0044 (Accepted) asks. `Cargo.lock` lists the rest. The dependencies of the workspaces in `spikes/` and `tools/` are not shipped and are not listed.

| Crate | Used by | Version | Licence | Why |
|---|---|---|---|---|
| `rapier2d` | `sim` | =0.36.1, feature `enhanced-determinism` | Apache-2.0 | Rigid bodies, joints and contacts. The physics spike proved it: `docs/physics-spike/decision.md`. The version is exact, because an upgrade can change results |
| `rayon` | `sim` | 1 | MIT OR Apache-2.0 | Threads for the liquid. With one thread the tick misses its limit. Accepted with the spike on 23 December 2026 |
| `bevy` | `game` | =0.20.1, features `std`, `default_app`, `multi_threaded`, `bevy_winit`, `wayland`, `2d_bevy_render`, `bevy_audio` | MIT OR Apache-2.0 | Window, input, graphics card and sound output. The physics spike proved it. Only the parts that one flat picture and its sound need are switched on. `bevy_audio` brings in `rodio`, `cpal` and, on Linux, `alsa`: reaching the sound devices of Linux and Windows needs deep knowledge of both. No decoder is switched on, because the game reads its own files. Reasons: `openspec/changes/add-sound/design.md` |
| `png` | `game` | 0.18.1 | MIT OR Apache-2.0 | Reads the packed pictures as palette numbers, with a limit on memory. Bevy's own loader turns them into colours |
| `serde`, `serde_json` | `game` | 1.0.230 with `derive`, 1.0.157 | MIT OR Apache-2.0 | Read the packed library's metadata. The asset tool writes it with the same versions |

`draw` and `palette` from `tools/assets/` are the project's own code. The game shares them, so its picture and the asset previews follow the same rules. `deny.toml` forbids `bevy` everywhere except in `game`.

## Rules

These follow ADR 0061 (Proposed, adopted here as a project choice).

- `Cargo.lock` is committed, and every check runs with `--locked`.
- Cargo refuses versions younger than 7 days: `.cargo/config.toml`.
- `cargo deny --locked check` reports advisories, licences, forbidden crates and unknown sources. It needs `cargo-deny` 0.22 or later, and downloads the advisory database.
- Run it when a dependency changes, and at least once a month while work continues. The release build does not do it.
- A new direct dependency needs a row here and a place in an approved design.
- An upgrade of `rapier2d`, `rayon` or the compiler needs the full repeatability check and new replays: replays belong to one build.
- The release build lists the licences of all crates in each package with `cargo-about` 0.9.3, which is downloaded with a fixed hash. It is a tool of the build and not part of the game. No software bill of materials is made, because only automatic pre-releases are published yet, and no finished version.
