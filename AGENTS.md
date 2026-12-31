# Tumblekin

A 2D puzzle game in Rust: a crowd of autonomous walkers, skills that the player assigns, and a rescue goal, with rigid bodies, catapults, destructible terrain and liquids. The title is "Tumblekin: Back by Morning", approved by the boss on 22 December 2026. On 30 December 2026 the boss confirmed "Tumblekin" as the final title (decision 121). No full name check has been done, and a tabletop game has the same name: see `docs/story/names.md`. Folders, crates and the repository keep their names.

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
- `add-sandbox-level`: archived on 23 December 2026. The boss accepted the practice level on that day: "yes, continue". Only the impact kills a walker, not the fall. Tick cost and repeatability pass. The display misses F3 again, and has to be measured again after the next COSMIC or Mesa update. `docs/sandbox-results.md` has the playtests, the measurements and what the boss has not judged yet.
- `add-asset-library`: archived on 23 December 2026. It is built for Lantern Falls. The boss approved its art, the lantern-tower catapult and the wind-up Shibas on 22 December 2026. On 26 December 2026 the boss asked for a simpler catapult like a trebuchet instead of the lantern tower. On 27 December 2026 the boss dropped sketch C2, a trebuchet, and accepted the low catapult D-c, without a stone, with the motion D1 as the direction. Later that day the look was opened again, and on 29 December 2026 the boss chose look A, with red wheels (decision 105). The motion stays. Shibas stay in its basket once they are in. See `rebuild-catapult` below (decisions 84, 87 to 90, 98 and 105). Its scenarios about pausing, the cycle clock, change of walker state, reduced motion at start and state hashes need a running game, so `add-sandbox-level` covered them.
- `add-lantern-falls-props`: archived on 23 December 2026. The boss accepted the four props on that day. Its rules for where props stand apply to story levels, which no change adds yet.
- `add-gamepad-controls`: the boss approved it on 23 December 2026. It has not started. It comes after `add-necromancer-mode`, and its layout is designed for both modes at once (decision 96).
- `add-necromancer-mode`: proposed on 23 December 2026 at the boss's request. The boss approved its revised rules as a first version and its story on the same day, and moved it up on 27 December 2026, right after the skills (decision 96). It has not started. Its pictures still wait for the boss's judgement, and levels for it are not approved scope. It needs `add-skills-and-supply` first.
- `add-sound`: the boss approved it on 23 December 2026. On the same day the boss accepted its sketch, and then the whole piece and all eleven effects as a version that may still be tuned. The improved versions from the audio pass are used, and rescues, losses and refusals are heard first (decisions 61 and 62). Sound gets keys but no buttons on the tool strip. The playback, the keys V and B and `--mute` are in the project. Still open: the check by ear, the cost of the sound thread, the check that every event can also be seen, and the boss's judgement after playing. The message without a sound device is built (decision 78).
- `refine-lantern-falls-art`: the boss approved it on 23 December 2026, and accepted round 1, the ground, and round 2, the background with a third layer, on the same day (decisions 69 and 72). `repaint-quiet-valley` replaces the pictures of both rounds. Their rules stay. Round 3, the tool strip, moved there and is not built here. Open is only 4.2, the display gate in a real window, then the change can be archived.
- `rebuild-catapult`: archived on 31 December 2026. The boss approved it on 27 December 2026, with its four recommendations (decision 93). Its rules and its final pictures are built. The boss accepted the pictures on 31 December 2026, and it is on `main` since that day (decision 150). The boss accepted the throw, the staying in the basket and the basket that opens with a click (decisions 122 to 125 and 136 to 140). The boss said on 31 December 2026 that its rules are finished (decision 149).
- `repaint-quiet-valley`: the boss approved it on 27 December 2026, with its five recommendations (decision 95). It brings new drawings and the wooden tool strip into Lantern Falls, in the vibrant colours of commit `aa09c5c` (decisions 99 and 103). On 29 December 2026 the boss chose the pictures that the look follows (decisions 101 and 102) and allowed a sky brighter than the Shibas (decision 104). The plan was changed for this, and also redraws the Shibas. The boss approved the changed plan on the same day, with generated pictures as a guide only, the hanging house as the way in, and one strip in all worlds (decisions 107 to 110). Round 2, the tool strip, is built. The boss accepted it on 30 December 2026, with dark icons and new ones for Crate, Remove and Spawn (decisions 112 to 114). The boss accepted round 3, the ground, on the same day, and does not look for a person who draws pixel art (decisions 118 to 120). The boss accepted round 4, the background, on the same day (decisions 129 to 132). Round 5, things and the crowd in two rows, is built. The boss accepted it on the same day, with two rows of the crowd but without the raised back row (decisions 133 to 135). The boss accepted round 6, the new Shibas, on the same day, and chose how one is lost in the water (decisions 126 to 128 and 141 to 146). All rounds are accepted, and it is on `main` since 30 December 2026. The boss accepted that drawing takes 13 to 14% longer in the practice level (decision 147). Open: 2.1, which waits for section 4 of `refine-lantern-falls-art`, and 7.3, the measurement on the Smart Pro. Archive it after `refine-lantern-falls-art` and before `add-skills-and-supply`.
- `add-copper-coast`, `add-glow-deep` and `add-toymakers-bench`: proposed on 29 December 2026, one for each other world (decision 102), and approved by the boss on the same day (decision 111). They have not started. Their place is step 7 of the build order.
- `add-skills-and-supply`: the boss approved it on 23 December 2026. It adds seven skills, tiring in water, a supply of skills and Clear all. Swim and tiring are built, with their pictures. Swimmers do not push water aside (decision 73). `trial-swim` can be opened from the menu and with `--level trial-swim`. The supply, its numbers on the strip, Clear all and the strip for each level are built since 31 December 2026. The boss played them on that day, confirmed Clear all and the 10 seconds until a Shiba tires, and asked for a number larger than the key, which is built (decisions 153 to 155). Soft landing and `trial-soft-landing` are built since the same day. The boss played them on that day, chose the scarf that a Shiba wears as what holds it up, and confirmed the speed, help in a fall and the danger of heavy crates (decisions 156 to 159). Tunnel and `trial-tunnel` are built since the same day. The boss played them on that day, and confirmed that a Shiba tunnels with its paws, at half of the walking speed, and that close followers turn round. The icon was drawn again, simpler, and the boss chose the Shiba at a wall (decisions 160 to 164). The other four skills come after it.
- `add-story-presentation`: the boss approved it on 22 December 2026. It has not started. It is the last step of the build order below.
- `add-game-menu`: the boss approved it on 23 December 2026 (decisions 63 to 67). The menu for the start and for Escape and its options are built, and the buttons for replays are off the tool strip. The pages and words that show the game's state are built too: loading, missing files, slow play (decision 78). Still open: a look at the pages by someone who did not build them, the boss's judgement, and saved games. The trial for saved games passed on 29 December 2026, and they are built after the rules of `add-skills-and-supply` (decision 117). Do not archive it before `add-sound`.

The boss approved a simulated Smart Pro on 25 December 2026, a development tool in `tools/trimui-sim/` (decision 83). It shows a pak's start, files, picture and buttons. Numbers for speed, heat and battery come only from the device.

Build order, as the boss set it on 23 December 2026 and changed it on 27 and 29 December 2026 (decisions 38, 65, 96 and 111 in `docs/game-brief.md`):

1. `prove-physics-feasibility`: done.
2. `add-sandbox-level`, the first playable: done. Levels and tools follow the limits in `openspec/specs/liquid-dynamics/`.
3. Next: `add-sound`, then `add-game-menu` with its menu and options, then the new tool strip, which is round 2 of `repaint-quiet-valley`, and `add-skills-and-supply`. `repaint-quiet-valley` goes in this order: colours, strip, ground, background, then things and crowd. Its round for the Shibas starts after the strip and ends before the last of these is judged. The rules of `rebuild-catapult` come before the supply of `add-skills-and-supply`, and its final pictures may follow: the colours and the look are settled (decisions 99 and 105). The landscape rounds and the skills that do not touch the strip do not have to wait for the menu. Saved games follow the rules of the new skills (decision 117).
4. `add-necromancer-mode`: the second mode of the practice level.
5. `add-gamepad-controls`: gamepads on the desktop, with a layout that also fits the TrimUI Smart Pro, and serves both modes.
6. A feasibility test on the TrimUI Smart Pro, as a NextUI pak. No change exists yet. 26 pictures per second are the minimum that has to hold at all times. Full load was measured there on 23 December 2026 with `tools/stress/`: 69 ms per tick at the median, against 16.7 ms for full speed. Only the loads without liquid hold the minimum, before the picture is shown: see `docs/builds.md`, also for what is still open. On 24 December 2026 the boss approved an experiment with a cheaper liquid, in a separate copy (decision 76). Its first round makes a tick much faster, but by calculation it does not hold the minimum once drawing is added. The boss approved a second round on the same day, also only in the copy: the slowest ticks, and cheaper drawing of the liquid (decision 79). On 25 December 2026 the boss added a trial there in which calm liquid sleeps until something touches it. The view must never influence the simulation (decision 80). On the same day the boss approved a third round, also only in a copy: drawing while the next ticks run, and redrawing only dug ground. Its condition was that tests over USB give the same numbers as tests from the card (decision 82). That is met only in part: medians agree, the slowest ticks are longer over USB. Measured on 26 December 2026, 1,000 particles hold the minimum in 99.6% of the units of the full scene, not at all times, and 2,500 do not hold it. Nothing in the game changes yet.
7. The other three worlds, one at a time: `add-copper-coast`, then `add-glow-deep`, then `add-toymakers-bench`.
8. `add-story-presentation`.

The asset library is separate from this order. The boss asked for an asset library on 22 December 2026, and settled the art form as pixel art with colour cycling. It has a theme contract and the first theme, Lantern Falls, which the first playable uses. The other three themes each have an approved change of their own: step 7 of the order. `docs/theme-directions/` shows how the boss first chose them to look, and decision 102 names the newer pictures.

The beta includes the TrimUI Smart Pro version and the necromancer mode (decision 70). The rest of its content is a draft in `docs/game-brief.md` that the boss did not object to.

Do not plan beyond these changes and this order without the boss's request.

## Workflow

- The project uses **OpenSpec**. Specifications live in `openspec/specs/`, changes in `openspec/changes/`. Propose new behaviour as an OpenSpec change before implementing it.
- Validate with `openspec validate --all --strict --no-interactive`.
- Rust, with a committed `Cargo.lock` and a pinned `rust-toolchain.toml` in each workspace. Spike code lives in `spikes/<name>/`, a separate workspace that is never shipped.
- The repository is public: <https://github.com/blackfyre/tumblekin> (the boss, 23 December 2026). Push only when the boss asks. Never commit anything private, and check the text of a commit as if a stranger reads it.

## Studio

`docs/studio.md` says who decides what and how work moves from an OpenSpec change to done. The eight agent roles are in `.claude/agents/`. Work is not done until its documentation is: see "Rules for every role" in `docs/studio.md`.

## Start the game

Pack the art first, as `tools/assets/README.md` describes. Then run this in the repository's root:

```sh
env -u RUSTUP_TOOLCHAIN cargo run --locked --release -p game
```

## Working on the boss's machine

- Before you update or build in the main folder, check that the game is not running: `pgrep -af release/game`. Work in a separate worktree while the boss plays.
- Limit heavy runs: `CARGO_BUILD_JOBS=3` (2 while the boss may play), `--test-threads=4`, and `systemd-run --user --scope -p MemoryMax=4G`.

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

- **Original work only.** Names, art, sound and levels are original. The only exception is the letters on the pages of the TrimUI Smart Pro tests, from Liberation Mono with its licence (decision 81). Do not copy or download assets, level data or code from the Lemmings games. Do not use that name in the title, branding, identifiers or player-facing text. Documents may name it as the inspiration.
- **Determinism.** Simulation code uses a fixed timestep. It does not read the clock, use unseeded randomness, or iterate over a container with a randomised order, such as a default `HashMap` or `HashSet`.
- **The simulation does not depend on the engine.** Windowing, rendering, audio and input depend on the simulation, never the reverse.
- **Dependencies.** Justify each direct dependency under ADR 0044 (Accepted). ADR 0061 (Proposed, adopted here as a project choice) sets the lockfile, scanning and update rules. Its 7-day minimum release age is enforced by Cargo 1.100 or later through `registry.global-min-publish-age = "7 days"` in `.cargo/config.toml`.
- **Feedback.** Whatever a person starts shows at once that it started, what it is doing and that it still runs, and ends with a clear result or an error that says what to do next: see "Rules for every role" in `docs/studio.md`.
- **Local-only.** No telemetry, no network listener, no automatic network traffic.
- Do not install system packages without the boss's permission.
- Call the person "the boss". Do not put personal details in files.
- Write in British English.
