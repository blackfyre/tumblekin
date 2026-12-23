# Tumblekin

A 2D puzzle game in Rust: a crowd of autonomous walkers, skills that the player assigns, and a rescue goal, with rigid bodies, catapults, destructible terrain and liquids. The title is "Tumblekin: Back by Morning", approved by the boss on 22 December 2026. A full name check is still open, and a tabletop game has the same name: see `docs/story/names.md`. Folders, crates and the repository keep their names.

This project follows the VeryCreatives architecture framework.

The licence is MIT (the boss, 23 December 2026). It covers code, art and documents. New assets state `licence = "MIT"` in their record.

## Source of truth

- **The boss's request**, quoted in `docs/game-brief.md`. Everything else in the brief is marked as a proposal until the boss confirms it.
- **OpenSpec** specifications and changes in `openspec/`. Where an OpenSpec artefact and the brief disagree, surface the conflict.
- `docs/technical-comparison.md` records why the stack was recommended, with dated evidence. Check versions again before relying on them.

## Status

The physics spike is finished. The boss accepted it with limits on 23 December 2026. Six of its eight gates pass. F3 (smooth display) and F4 (small crates hang in calm liquid) stay recorded as misses: see `docs/physics-spike/decision.md`. Its code is in `spikes/physics/`. The branch `spike/liquid-round-6` holds a failed experiment. Do not merge it.

The asset library and its tool exist in `assets/` and `tools/assets/`, a Cargo workspace of its own. The boss asked on 23 December 2026 for a release of each code change that reaches `main`, in place of the nightly build. `.github/workflows/release.yml` publishes it as a pre-release, so a push to `main` can publish. No CI runs all checks for each commit: see `docs/builds.md`. OpenSpec changes:

- `prove-physics-feasibility`: archived on 23 December 2026. Its specifications in `openspec/specs/` state the accepted limits.
- `add-sandbox-level`: the boss approved the start on 23 December 2026, and accepted the practice level on the same day: "yes, continue". Only the impact kills a walker, not the fall. Its tasks show what is built and what is open, and `docs/sandbox-results.md` has the playtest.
- `add-asset-library`: archived on 23 December 2026. It is built for Lantern Falls. The boss approved its art, the lantern-tower catapult and the wind-up Shibas on 22 December 2026. Its scenarios about pausing, the cycle clock, change of walker state, reduced motion at start and state hashes need a running game, so `add-sandbox-level` verifies them.
- `add-lantern-falls-props`: archived on 23 December 2026. The boss accepted the four props on that day. Its rules for where props stand apply to story levels, which no change adds yet.
- `add-gamepad-controls`: the boss approved it on 23 December 2026. It has not started. It needs `add-sandbox-level` first.
- `add-necromancer-mode`: proposed on 23 December 2026 at the boss's request. Its revised rules and its place in the build order wait for the boss's approval. It needs `add-sandbox-level` and `add-skills-and-supply` first.
- `add-sound`: the boss approved it on 23 December 2026. The boss accepted its sketch on the same day.
- `refine-lantern-falls-art`: the boss approved it on 23 December 2026. It needs `add-sandbox-level` first.
- `add-skills-and-supply`: the boss approved it on 23 December 2026. It adds seven skills, tiring in water, a supply of skills and Clear all. It needs `add-sandbox-level` first.
- `add-story-presentation`: the boss approved it on 22 December 2026. It has not started. It is the last step of the build order below.

Build order, as the boss set it on 23 December 2026 (decision 38 in `docs/game-brief.md`):

1. `prove-physics-feasibility`: done.
2. Finish `add-sandbox-level`, the first playable. Its levels and tools follow the limits in `openspec/specs/liquid-dynamics/`.
3. `add-skills-and-supply`, `add-sound` and `refine-lantern-falls-art`: tools, sound and a round of art for the landscape and the tool strip.
4. `add-gamepad-controls`: gamepads on the desktop, with a layout that also fits the TrimUI Smart Pro.
5. A feasibility test on the TrimUI Smart Pro, as a NextUI pak. No change exists yet. 26 pictures per second are the minimum that has to hold at all times.
6. `add-story-presentation`.

The asset library is separate from this order. The boss asked for an asset library on 22 December 2026, and settled the art form as pixel art with colour cycling. It has a theme contract and the first theme, Lantern Falls, which the first playable uses. The other three themes each need their own later change. `docs/theme-directions/` shows how the boss chose them to look.

Do not plan beyond these changes and this order without the boss's request.

## Workflow

- The project uses **OpenSpec**. Specifications live in `openspec/specs/`, changes in `openspec/changes/`. Propose new behaviour as an OpenSpec change before implementing it.
- Validate with `openspec validate --all --strict --no-interactive`.
- Rust, with a committed `Cargo.lock` and a pinned `rust-toolchain.toml` in each workspace. Spike code lives in `spikes/<name>/`, a separate workspace that is never shipped.
- The repository is public: <https://github.com/blackfyre/tumblekin> (the boss, 23 December 2026). Push only when the boss asks. Never commit anything private, and check the text of a commit as if a stranger reads it.

## Studio

`docs/studio.md` says who decides what and how work moves from an OpenSpec change to done. The six agent roles are in `.claude/agents/`.

## Checks

These apply from the first Cargo workspace onwards, run from that workspace's directory:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release --workspace
```

The tests of `crates/game` read the packed library, which is not committed. Build it first with the asset tool, as `tools/assets/README.md` describes.

An exported `RUSTUP_TOOLCHAIN` overrides `rust-toolchain.toml`, so unset that variable.

For changes in `assets/`, also run the asset tool from the repository's root, as `tools/assets/README.md` describes: `build`, then `check`, then `preview`. The PNG files under `assets/` are the sources. An agent may edit one with a command if the edit starts from the current file and changes only the named frames or areas. Regenerating a source from an old paint script is not allowed.

## Constraints

- **Original work only.** Names, art, sound and levels are original. Do not copy or download assets, level data or code from the Lemmings games. Do not use that name in the title, branding, identifiers or player-facing text. Documents may name it as the inspiration.
- **Determinism.** Simulation code uses a fixed timestep. It does not read the clock, use unseeded randomness, or iterate over a container with a randomised order, such as a default `HashMap` or `HashSet`.
- **The simulation does not depend on the engine.** Windowing, rendering, audio and input depend on the simulation, never the reverse.
- **Dependencies.** Justify each direct dependency under ADR 0044 (Accepted). ADR 0061 (Proposed, adopted here as a project choice) sets the lockfile, scanning and update rules. Its 7-day minimum release age is enforced by Cargo 1.100 or later through `registry.global-min-publish-age = "7 days"` in `.cargo/config.toml`.
- **Local-only.** No telemetry, no network listener, no automatic network traffic.
- Do not install system packages without the boss's permission.
- Call the person "the boss". Do not put personal details in files.
- Write in British English.
