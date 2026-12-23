# Handover, 23 December 2026

The boss accepted the practice level on 23 December 2026: "yes, continue". The next work is to finish `add-sandbox-level`.

The practice level is built. The boss approved its release on 23 December 2026: "Release approved". The push to `main` that contains this file publishes the first release: see "Release" below.

This file holds the current position and what the other files do not say. Read `AGENTS.md` first for the rules, then `docs/studio.md` for who decides what. If this file disagrees with OpenSpec, OpenSpec is right. Delete this file when `add-sandbox-level` is archived.

## Position

| Change | State |
|---|---|
| `prove-physics-feasibility`, `add-asset-library`, `add-lantern-falls-props` | Archived |
| `add-sandbox-level` | Built and reviewed three times. Accepted by the boss. Tasks 4.4, 4.8, 5.2 and 5.3 are open |
| `add-skills-and-supply` | Approved. Only the trial of Swim is done, outside the project. Nothing of it is in the game |
| `add-sound` | Approved. The boss accepted the sketch of the music and three effects. The rest is open, and the game plays no sound yet |
| `refine-lantern-falls-art` | Approved. The boss accepted the direction of the first sample of the earth. Nothing of it is in the project |
| `add-gamepad-controls` | Approved, not started. It comes after the tools, sound and the round of art |
| `add-necromancer-mode` | Proposed, and revised to fit the new tools. Its rules, its story and its place in the order wait for the boss. It needs `add-skills-and-supply` first |
| `add-story-presentation` | Approved, not started. It comes after gamepads and the test on the TrimUI Smart Pro |

The boss ran the game once on 23 December 2026, for about two and a half minutes, on the build before the fixes of the third review. The boss played again later that day: see `docs/sandbox-results.md`.

After that, the boss settled more points. The full list is in `docs/game-brief.md`, decisions 37 to 54. These points matter for the current work:

- Only the impact kills a walker, not the fall. The limit for a deadly impact is now 207 cells per second, and the drop from the ledge is deeper, so that drop and the gap before the exit both kill. The boss has not played this yet.
- A walker held down by crates in the water did not drown. This is fixed, and `docs/sandbox-results.md` has the trials. Larger gaps in the liquid still count as air. The boss has not played this yet.
- 26 pictures per second are the minimum on the TrimUI Smart Pro. The speed test of 23 December 2026 does not show that this holds: see `docs/builds.md`.

## Release

The boss asked on 23 December 2026: "whenever code change has made it to main, build a release, nightly doesn't suit this repo's traffic".

`.github/workflows/release.yml` replaces the nightly build. A push to `main` with a code change builds the packages and, if all of them succeed, publishes a pre-release for everyone to see at <https://github.com/blackfyre/tumblekin/releases>. This file was written before the first run, so look there for its result. `docs/builds.md` says what counts as a code change. Push only when the boss asks.

## Branches

`main` is public at <https://github.com/blackfyre/tumblekin>. Every other branch exists only on this machine.

| Branch | Use |
|---|---|
| `sandbox-level` | Current work. The boss plays this one |
| `main` | Public. It contains the game since 23 December 2026, so that the README matches the code |
| `tumblekin-sim-review` | At `aecd77a`, which `sandbox-level` contains |
| `release-workflow` | Everything in it is also in the current work, so do not merge it |
| `spike/liquid-round-6` | Failed experiment. Keep it, never merge it |
| `asset-library`, `story`, `spike/physics-feasibility` | Contained in `main` |

## Start the game

```sh
env -u RUSTUP_TOOLCHAIN cargo run --locked --release -p game
```

Run it in the root of the repository. The art must be packed in `assets/build/`, which is not committed. `tools/assets/README.md` says how to build it again.

F1 lists the keys, F11 switches between full screen and a window, and Ctrl+Q quits. F5 saves a replay and F9 opens the newest one. Replays are in `tumblekin/replays` in the user's data folder, which `XDG_DATA_HOME` can change. A replay from another build is refused, so an update makes saved replays unusable.

## Next steps

1. Finish tasks 4.4 and 4.8 on the boss's real screen: each command once by mouse and once by keyboard, and both fades of a lost Shiba.
2. Finish task 5.2: measure the display, and repeat the tick cost on a quiet machine. One of six runs missed the limit for the slowest tick, with 21.42 ms of 16. Repeatability has passed. `docs/sandbox-results.md` has the results.
3. Finish task 5.3: `README.md` and `AGENTS.md` are updated, but the documented command still has to be run.
4. Archive the change, and remove extra worktrees once they hold nothing that is missing elsewhere.
5. Then follow the build order in `AGENTS.md`. No change plans the story levels. That needs the boss's request.

## What the boss has not judged yet

The playtest did not cover these points:

- The drop from the ledge, which kills now.
- Drowning under crates.
- How mouse and keyboard feel, and whether the picture stays smooth.
- The 3 seconds between two catapult shots.
- The pool, which no floating Shiba can leave. Tiring and Swim are approved as the answer, but not built.
- How a lost Shiba fades, and how a blocking crate breaks.
- A dense crowd that holds up a bridge builder, and thrown Shibas that float in shallow water.
- Nothing in the level needs digging.

Ideas that nobody has approved: a second route over the gap that needs digging, and a tool that removes crates.

## Evidence for `aecd77a`

These results do not cover the work after it. The programmer reported them. The producer repeated only the release build.

| Check | Result |
|---|---|
| Tests | 89 simulation, 50 game, 1 quick repeatability: pass |
| Long repeatability test | Pass, 159 s |
| Format, lint, `cargo deny`, asset `check`, OpenSpec strict (11 of 11) | Pass |
| Tick cost at full load, five runs | 99th percentile 6.82 to 7.17 ms (limit 8), maximum 12.67 ms (limit 16) |
| Longest frame on a hidden display | 17.18 ms |

Not proven:

- Real screen, real mouse and F11. The tests use simulated input and pictures drawn off screen.
- The fixes of the third review have had no independent review of their own.
- One tick of 56 ms, in one of six earlier runs, has no known cause.
- In a very low window wider than 2,048 pixels, the help page can be cut.

The accepted limits are in `openspec/changes/add-sandbox-level/design.md` and `docs/physics-spike/decision.md`.

## Decisions still open

- The rules of `add-necromancer-mode`, its place in the order of the work, and how it enters the story: see `docs/story/necromancer.md`.
- The full check of the title. "Tumblekin" stays as the working title, and a tabletop game has the same name: see `docs/story/names.md`.
- CI and a merge gate, now that the repository is public: see `docs/assumptions.md`.
- The order of the other themes. The producer suggested Toymaker's Bench, Copper Coast, Glow Deep.

## Working on the boss's machine

- Check that the game is not running before you update or build in the main folder: `pgrep -af release/game`. Work in a separate worktree while the boss plays.
- Limit heavy runs: `CARGO_BUILD_JOBS=3` (2 while the boss may play), `--test-threads=4`, and `systemd-run --user --scope -p MemoryMax=4G`.
- Unset `RUSTUP_TOOLCHAIN` in every shell. The boss's shell exports another version.
