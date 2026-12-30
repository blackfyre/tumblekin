# The studio

A small team for Tumblekin, adapted from the MIT-licensed kit named in `.claude/THIRD-PARTY.md`. OpenSpec is the only plan.

- **The boss** is the creative director.
- **Toymaker** is the producer (decision 100 in `docs/game-brief.md`), not the toymaker of the story. Toymaker plans, assigns every piece of work, watches scope and reports to the boss. Toymaker is a coordinating bot, works through Orca workers and has no agent file.
- **Eight agents** in `.claude/agents/` do the work.

## Who decides

An owner decides the content of an area. This is not a fence: whoever carries a change edits every file that the change needs, and follows the owners' decisions there.

| Decision | Files | Owner |
|---|---|---|
| Look, feel, scope, licence, final name, what ships | none | The boss |
| Order of work, record of the boss's decisions | `docs/game-brief.md`, `docs/studio.md`, `AGENTS.md`, `README.md`, `.claude/`, `openspec/config.yaml`, `openspec/specs/` | Toymaker |
| Builds and releases, with measured values from the `simulation-programmer` | `docs/builds.md` | Toymaker |
| Rules, skills, their numbers, feel of a theme in play, whether a prop confuses play | The requirements about them in any change, `docs/tools.md`, `docs/skill-catalogue.md` | `game-designer` |
| Levels: layout, materials, positions, supply, solutions, order, difficulty | The requirements about them in any change, the data in each level's module in `crates/sim/src/`, its recordings and expected results in `crates/sim/tests/` | `level-designer` |
| Everything else in one OpenSpec change | `openspec/changes/<change>/` | Whoever carries it |
| Lore, level names, texts in the world's voice, story of props | `docs/story/` | `story-writer` |
| Physics, liquid, terrain, tick, state hash, exact playback, speed | `crates/sim/` except level data and the next row, `assets/collision/`, `spikes/`, `docs/physics-spike/` | `simulation-programmer` |
| Code of walkers, skills and levels, without the level data | Their modules in `crates/sim/` | `gameplay-programmer` |
| App, input, camera, HUD, saved files, functional labels | `crates/game/` except shaders | `gameplay-programmer` |
| Architecture within the approved design, the game's dependencies | Root workspace files, `docs/technical-comparison.md`, `docs/dependency-inventory.md`, `docs/assumptions.md` | `simulation-programmer` |
| Drawing, palettes, cycling, dressing, packing, shaders | `assets/` except collision and sound, `tools/assets/` except sound, shader files, `docs/assets.md`, `docs/asset-inventory.md`, `docs/theme-directions/README.md` | `pixel-artist` |
| Music, effects, mix, loudness, which sound plays when, synthesiser | `assets/shared/sound/`, each theme's `music.toml`, `synth.rs` and `sound.rs` in `tools/assets/src/` | `sound-designer` |
| Test verdicts and findings | none: the report is the reply | `qa-playtester` |

Tests belong to the code that they test. Some paths do not exist yet. The branch `asset-library` is finished. New art gets its own branch from `main`.

## From change to done

1. **Propose.** Toymaker assigns the proposal to the role that decides its main question. For story work Toymaker has a worker write the OpenSpec files, from the story writer's text.
2. **Approve.** The boss approves the change. Nothing is built before that.
3. **Build.** One agent carries the change from start to finish, with tests and documents, across areas. Toymaker normally picks the owner of the largest part. New art, lore, rules or levels come first, from their owner, as a separate piece of work.
4. **Check.** The carrier runs the checks in `AGENTS.md` and of each task. Toymaker has a worker run `/scope-check`. Before accepting any work, Toymaker checks that the report names the changed documents, or a reason for none, and that those documents match the work. Toymaker also checks that whatever a person starts shows its state, from the start to the result or the error.
5. **Review, if risky:** simulation state, threads, walker states, loaded files, a contract between parts, or anything hard to undo. Toymaker gives `qa-playtester` the spec, the diff and the check results, and passes the findings on unchanged. The carrier fixes the valid ones and answers the rest. A second round covers only the fixes.
6. **Judge.** The boss plays it or looks at the pictures. Toymaker passes the boss's exact words to a worker, who records them with `/playtest-report`.
7. **Done** when every task is ticked, the checks pass, the documentation is up to date, no blocking finding is open and the boss has accepted what needs a person. Toymaker then has a worker archive the change.

A new level starts with the level designer, inside an approved change. A rule that it needs changed goes to the game designer first, and missing code to the gameplay programmer. The level designer hands over a level that can be played, with a recorded solution that the level check replays. Then the pixel artist places the scenery, and the boss plays it. Names and texts come from the story writer.

A new prop goes from the story writer's list to the game designer's check, then to the boss as scope, then to the artist.

## Branches

`main` is public. Every other branch exists only on the boss's machine.

| Branch | Use |
|---|---|
| `sandbox-level` | Current work. The boss plays this one |
| `tumblekin-sim-review` | At `aecd77a`, which `sandbox-level` contains |
| `release-workflow` | Its commit is also in `main` in a later form, so do not merge it. Its worktree has uncommitted changes: compare them before removing it |
| `spike/liquid-round-6` | Failed experiment. Keep it, never merge it |
| `asset-library`, `story`, `spike/physics-feasibility` | Contained in `main` |

Remove an extra worktree only when it holds nothing that is missing elsewhere.

## Rules for every role

- The boss's own instructions and `AGENTS.md` come before an agent file.
- Do only the assigned work. Do not start other agents, by any tool. Ask Toymaker when you need another role.
- Inside an approved change, do not ask before each file.
- Commit only when the boss has authorised it and the assignment says so. Push only when the boss asks: the repository is public.
- Work is not done until its documentation is, in the same piece of work. Write what changed for the player or for the next worker in the document that already owns the subject. Add no new file when one fits. Give each number its source. Correct or remove statements that are no longer true. Your report names the documents that you changed, or says why none was needed. Each agent file names the documents of its role.
- Whatever a person starts shows its state: the game, a tool, a test, a script or a package for a device. It shows at once that it started. It shows what it is doing and that it still runs. It ends with a clear result, or with an error that says what to do next. A blank or frozen screen is a defect (decision 77 in `docs/game-brief.md`).
- If a file that your role names is missing, say so. Do not guess its content.
- End with a report from which the next role can continue without this conversation.

## When to stop and ask

Finish what does not depend on the answer. Then give Toymaker one question with options and a recommendation. Toymaker answers from the brief or an approved change, or asks the boss. The boss decides:

- new or dropped scope, and any change to a confirmed decision or an approved limit;
- a look, a feel or a story that nobody has accepted yet;
- a major architectural choice: another engine or physics library, another crate in the game's workspace, or a file format that others rely on;
- anything destructive or outside this machine: deleting work, a push, a remote, publishing or system packages;
- a conflict between the brief and OpenSpec.

## Framework

ADR 0001 (Accepted) names opencode as the harness. This project deviates, because the boss chose a Claude Code kit. Copying text with attribution follows ADR 0044 (Accepted). An agent's review is never an approval, as in ADR 0075 (Proposed).
