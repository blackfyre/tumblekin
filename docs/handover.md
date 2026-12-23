# Handover, 23 December 2026

The practice level is playable, and the project waits for the boss's verdict on it: continue, change direction or stop. Do not start new work before that answer.

This file holds the current position and what the other files do not say. Read `AGENTS.md` first for the rules, then `docs/studio.md` for who decides what. If this file disagrees with OpenSpec, OpenSpec is right. Delete this file when `add-sandbox-level` is archived.

## Position

| Change | State |
|---|---|
| `prove-physics-feasibility`, `add-asset-library`, `add-lantern-falls-props` | Archived |
| `add-sandbox-level` | Built and reviewed three times. Tasks 4.4, 4.8 and all of group 5 are open |
| `add-gamepad-controls` | Proposed. It waits for the boss's approval |
| `add-story-presentation` | Approved, not started. It comes after gamepads and the test on the TrimUI Smart Pro |

The boss ran the game once on 23 December 2026, for about two and a half minutes, on the build before the fixes of the third review. No verdict or impression is recorded yet. No agent is working on the project.

## Branches

`main` is public at <https://github.com/blackfyre/tumblekin>. Every other branch exists only on this machine.

| Branch | Use |
|---|---|
| `sandbox-level` | Current work, checked out in the main folder. The boss plays this one |
| `main` | Public. It contains the game since 23 December 2026, so that the README matches the code |
| `tumblekin-sim-review` | At `aecd77a`, which `sandbox-level` contains. It has its own worktree, `~/orca/workspaces/tumblekin/tumblekin-sim-review`, for work while the boss plays |
| `spike/liquid-round-6` | Failed experiment. Keep it, never merge it |
| `asset-library`, `story`, `spike/physics-feasibility` | Contained in `main` |

## Start the game

```sh
cd ~/Projects/blackfyre/tumblekin && env -u RUSTUP_TOOLCHAIN ~/.cargo/bin/cargo run --locked --release -p game
```

The art must be packed in `assets/build/`, which is not committed. It is there now. `tools/assets/README.md` says how to build it again.

F1 lists the keys, F11 switches between full screen and a window, and Ctrl+Q quits. F5 saves a replay and F9 opens the newest one. Replays are in `~/.local/share/tumblekin/replays`, unless `XDG_DATA_HOME` is set. A replay from another build is refused, so an update makes saved replays unusable.

## Next steps

1. Get the boss's verdict. The points to ask about are in the next section.
2. If the boss continues, make the changes that they ask for first.
3. Finish tasks 4.4 and 4.8 on the boss's real screen: each command once by mouse and once by keyboard, and both fades of a lost Shiba.
4. Do group 5: the stored solution with its level check, the gates on the boss's machine, `README.md` and `AGENTS.md`, and the verdict in `docs/sandbox-results.md`.
5. Run the checks in `AGENTS.md` and the long repeatability test, `cargo test --locked --release -p sim -- --ignored`.
6. Merge what is new on `sandbox-level` into `main`, archive the change, and remove the review worktree once it holds nothing uncommitted.
7. Then `add-gamepad-controls`, if the boss approves it, the feasibility test on the TrimUI Smart Pro, and `add-story-presentation`. No change plans the story levels yet. That needs the boss's request.

## What the boss is asked to judge

- How mouse and keyboard feel, and whether the picture stays smooth.
- The 3 seconds between two catapult shots.
- The pool, which no floating Shiba can leave.
- How a lost Shiba fades, and how a blocking crate breaks.
- A dense crowd that holds up a bridge builder, and thrown Shibas that float in shallow water.
- Nothing in the level needs digging.

Ideas that nobody has approved: a way out of the pool, a second route over the gap that needs digging, and a tool that removes crates.

## Evidence for `aecd77a`

The programmer reported these results. The producer repeated only the release build.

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

- The verdict on the practice level.
- Approval of `add-gamepad-controls`.
- Whether to keep the title. A tabletop game is also called Tumblekin: see `docs/story/names.md`.
- CI and a merge gate, now that the repository is public: see `docs/assumptions.md`.
- The order of the other themes. The producer suggested Toymaker's Bench, Copper Coast, Glow Deep.

## Working on the boss's machine

- Check that the game is not running before you update or build in the main folder: `pgrep -af release/game`. Work in the other worktree while the boss plays.
- Limit heavy runs: `CARGO_BUILD_JOBS=3` (2 while the boss may play), `--test-threads=4`, and `systemd-run --user --scope -p MemoryMax=4G`.
- Unset `RUSTUP_TOOLCHAIN` in every shell. The boss's shell exports another version.

## Reports outside the repository

These are in Orca's chat folders under `~/.config/orca/chat-scratch/`, and can disappear. Nothing in the next steps depends on them.

- Programmer: `778ba6bd0837519986b3df7bad83ca16/sandbox-game-report.md` and `sandbox-review-3-fixes.md` beside it.
- Reviews: `b7cf66a7557a67a3d3ef22434f2a6787/`, in `sim-review/`, `sim-review-2/` and `sim-review-3/`, each with `report.md`.
