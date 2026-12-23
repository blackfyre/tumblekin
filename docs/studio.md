# The studio

A small team for Tumblekin, adapted from the MIT-licensed kit named in `.claude/THIRD-PARTY.md`. OpenSpec is the only plan.

- **The boss** is the creative director.
- **Asha** is the producer. She plans, assigns every piece of work, watches scope and reports to the boss. She runs in the main session and has no agent file.
- **Six agents** in `.claude/agents/` do the work.

## Who decides

An owner decides the content of an area. This is not a fence: whoever carries a change edits every file that the change needs, and follows the owners' decisions there.

| Decision | Files | Owner |
|---|---|---|
| Look, feel, scope, licence, final name, what ships | none | The boss |
| Order of work, record of the boss's decisions | `docs/game-brief.md`, `docs/studio.md`, `AGENTS.md`, `README.md`, `.claude/`, `openspec/config.yaml`, `openspec/specs/` | Asha |
| Rules, skills, levels, difficulty, feel of a theme in play | The requirements about them in any change | `game-designer` |
| Everything else in one OpenSpec change | `openspec/changes/<change>/` | Whoever carries it |
| Lore, level names, texts in the world's voice, story of props | `docs/story/` | `story-writer` |
| Physics, liquid, terrain, tick, state hash, exact playback, speed | `crates/sim/` except the next row, `assets/collision/`, `spikes/`, `docs/physics-spike/` | `simulation-programmer` |
| Code of walkers, skills and levels | Their modules in `crates/sim/` | `gameplay-programmer` |
| App, input, camera, HUD, saved files, functional labels | `crates/game/` except shaders | `gameplay-programmer` |
| Architecture within the approved design, the game's dependencies | Root workspace files, `docs/technical-comparison.md`, `docs/dependency-inventory.md`, `docs/assumptions.md` | `simulation-programmer` |
| Drawing, palettes, cycling, dressing, packing, shaders | `assets/` except collision, `tools/assets/`, shader files, `docs/assets.md`, `docs/asset-inventory.md` | `pixel-artist` |
| Test verdicts and findings | none: the report is the reply | `qa-playtester` |

Tests belong to the code that they test. Some paths do not exist yet. The branch `asset-library` is finished. New art gets its own branch from `main`.

## From change to done

1. **Propose.** Asha assigns the proposal to the role that decides its main question. For story work she writes the OpenSpec files herself, from the story writer's text.
2. **Approve.** The boss approves the change. Nothing is built before that.
3. **Build.** One agent carries the change from start to finish, with tests and documents, across areas. Asha normally picks the owner of the largest part. New art, lore or rules come first, from their owner, as a separate piece of work.
4. **Check.** The carrier runs the checks in `AGENTS.md` and of each task. Asha runs `/scope-check`.
5. **Review, if risky:** simulation state, threads, walker states, loaded files, a contract between parts, or anything hard to undo. Asha gives `qa-playtester` the spec, the diff and the check results, and passes the findings on unchanged. The carrier fixes the valid ones and answers the rest. A second round covers only the fixes.
6. **Judge.** The boss plays it or looks at the pictures. Asha records this with `/playtest-report`.
7. **Done** when every task is ticked, the checks pass, no blocking finding is open and the boss has accepted what needs a person. Asha then archives the change.

A new prop goes from the story writer's list to the game designer's check, then to the boss as scope, then to the artist.

## Rules for every role

- The boss's own instructions and `AGENTS.md` come before an agent file.
- Do only the assigned work. Do not start other agents, by any tool. Ask Asha when you need another role.
- Inside an approved change, do not ask before each file.
- Commit only when the boss has authorised it and the assignment says so. Push only when the boss asks: the repository is public.
- If a file that your role names is missing, say so. Do not guess its content.
- End with a report from which the next role can continue without this conversation.

## When to stop and ask

Finish what does not depend on the answer. Then give Asha one question with options and a recommendation. She answers from the brief or an approved change, or asks the boss. The boss decides:

- new or dropped scope, and any change to a confirmed decision or an approved limit;
- a look, a feel or a story that nobody has accepted yet;
- a major architectural choice: another engine or physics library, another crate in the game's workspace, or a file format that others rely on;
- anything destructive or outside this machine: deleting work, a push, a remote, publishing or system packages;
- a conflict between the brief and OpenSpec.

## Framework

ADR 0001 (Accepted) names opencode as the harness. This project deviates, because the boss chose a Claude Code kit. Copying text with attribution follows ADR 0044 (Accepted). An agent's review is never an approval, as in ADR 0075 (Proposed).
