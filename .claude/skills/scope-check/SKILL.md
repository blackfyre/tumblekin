---
name: scope-check
description: Compares a piece of Tumblekin work with its approved OpenSpec change and lists what was added, dropped or left open. Use before review, before asking the boss to accept a change, or when someone asks whether the work has grown.
argument-hint: "[OpenSpec change name]"
# Modified for Tumblekin from .claude/skills/scope-check/SKILL.md
# in https://github.com/donchitos/claude-code-game-studios at commit abc0de79d6ceb0b5d7aa693945849b3937afbe6a.
# MIT licence, notice in .claude/THIRD-PARTY.md.
---

# Scope check

Answers one question: does the work match what the boss approved? It reads and reports. It does not edit files or undo work.

`openspec validate` checks the form of a change. This checks the work against its content.

OpenSpec change to check: `$ARGUMENTS`. If this is empty, use the change that the current work belongs to. If that is unclear, list the active changes and ask.

## Steps

1. Read the baseline: "What Changes", "Out of scope" and "Impact" in `proposal.md`, the requirements in `specs/`, and `tasks.md`. Then read the boss's decisions in `docs/game-brief.md`.
2. Find where the work started: the commit that the assignment names, or else `git merge-base main HEAD`. If the branch holds other work too, limit the comparison to this change's files and say so.
3. Read the work: `git log` and `git diff --stat` from that commit, `git status --short -uall`, and the content of every file that no task explains, untracked files included.
4. Check whether the change's own files were edited after the boss approved it. New scope in an edited proposal is still an addition.
5. Match both ways: each changed file, dependency, setting and behaviour to a task or requirement, and each task or requirement to the work.

## Report

Start with one verdict:

- **Matches**: everything maps both ways.
- **Differs**: at least one addition, omission or edited baseline.
- **Not assessed**: the baseline or the work could not be read. Say which. This is never a pass.

Then a table with only the differences:

| Difference | Kind | Evidence | Suggestion |
|---|---|---|---|
| What differs | Added, dropped, open or baseline edited | File, commit or requirement | Keep, remove, move to its own change, or ask the boss |

- An addition that correctness needs, such as a regression test or a caller that had to follow, is not a difference.
- Do not turn the result into a percentage. One added dependency can matter more than ten added files.
- A difference that changes what the player gets, or that "Out of scope" names, always goes to the boss.
