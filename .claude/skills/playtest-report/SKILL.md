---
name: playtest-report
description: Turns what the boss said or noted while playing Tumblekin into a short record with findings and an owner for each. Use after the boss has played a build or judged pictures, or to prepare the questions for such a session.
argument-hint: "[prepare | path to notes]"
# Modified for Tumblekin from .claude/skills/playtest-report/SKILL.md
# in https://github.com/donchitos/claude-code-game-studios at commit abc0de79d6ceb0b5d7aa693945849b3937afbe6a.
# MIT licence, notice in .claude/THIRD-PARTY.md.
---

# Playtest report

Only a person can say whether the game is fun, clear or good-looking. This keeps that judgement intact while it becomes work. Automated tests and replays belong to the `qa-playtester`, not here.

Input: `$ARGUMENTS`. `prepare` means before a session. A path means notes from one. If it is empty, use what the boss said in this conversation. Without any of these, there is nothing to report: say so and stop. Never fill a gap with an invented observation.

## Prepare

Give the boss:

1. The command that starts the build, with its commit.
2. What is new, in one or two sentences. Do not explain the solution or the expected feeling.
3. At most five open questions, taken from the OpenSpec change. Ask "What did you expect to happen?" rather than "Was it clear?"

## Report

Write the record where the OpenSpec task says. If no task names a place, return the text and do not create a file.

```markdown
## Playtest, <date>

Build: <commit>. Level and theme: <names>. Input: <mouse, keyboard>. Length: <time, or "not noted">.

**The boss's verdict:** "<exact words>"

| # | What the boss said or did | Kind | Reading | Goes to |
|---|---|---|---|---|

**Not covered:** <parts that the boss did not play or mention>
```

- **What the boss said or did** is a quotation or a plain observation. **Reading** is your interpretation, and says "unclear" when it is.
- **Kind** is one of: defect, rule, difficulty, controls, look, story or liked. Record what worked too, so that nobody removes it.
- **Goes to** names one role from the ownership table in `docs/studio.md`. A defect goes to the owner of the code. Use `qa-playtester` only to reproduce one that is unclear.
- Keep the boss's words. Do not soften, merge or rank them.
- Write "the boss" and no other personal detail.

A finding is not an assignment. Toymaker decides with the boss what becomes work. Anything outside the current OpenSpec change needs a new one.
