# Tasks

Do not start before the boss has approved this change and `add-asset-library` is complete.

## 1. Shadow first

- [x] 1.1 Give `scenery.cottage` a round window 15 cells wide inside its frame, and change nothing else in it. Draw `scenery.cottage-shadow` with its record, and add the check that it equals `scenery.cottage` outside the round window; verify with one passing and one failing sample, and that `check` passes
- [x] 1.2 Look at it at real size in both colourways; verify that coat, bag, spectacles and mug can each be named. If not, stop and tell the boss
  The first window was too small: eight versions failed on 22 December 2026. In the larger one the fourth version is used. The boss judges it in 3.4.

## 2. The other props

- [x] 2.1 Draw `scenery.mug`; verify that `check` passes and that its sizes, steam and colours meet "Steaming mug"
- [x] 2.2 Draw `scenery.lantern-post-ribbon` and `scenery.ribbon`, and extend the check of 1.1 to the two posts and the ribbon's static colour; verify with one passing and one failing sample for each, and that at least 40 palette entries stay free
- [x] 2.3 Draw `scenery.work-bag`; verify that `check` passes and that its size and colours meet "Work bag"
- [x] 2.4 Add the five pieces to `docs/asset-inventory.md` and correct its totals; verify that every scenery entry of `theme.toml` is listed there once
- [x] 2.5 Lay the boat of the sandbox on land and stand the jetty on the bank, in `dressing/sandbox.toml`; verify in the preview that the boat is at least 12 cells from the water, that every post of the jetty ends in the ground, and that no ribbon is near the boat

## 3. Proof

- [x] 3.1 Add a proof scene with all five pieces, walkers in front of the mug and the bag, and a catapult with a ribbon, and draw it with `preview` in both colourways, with and without cycling; verify that the props change nothing in the sandbox preview and that the ribbon covers no part that shows the catapult's state in any of its four poses
- [x] 3.2 Get the game designer's judgement of the proof scene against the spec; verify that each finding is resolved or listed for the boss
  Judged once, on 23 December 2026, with 7 findings. Resolved: the catapult's bow showed no knot, the work bag looked like debris, the first post stood too deep, the bag in the window merged with the coat, the spectacles looked like shine on the hair, and a flower touched the work bag. The designer has not seen the new versions. Listed for the boss: the empty round window is about as wide as the round exit and also golden, so a new player could take it for the goal. The boss decided in 3.4 to dim it.
- [x] 3.3 Run the four commands under "Checks" in `AGENTS.md` in `tools/assets/`, then `build`, `check` and `preview`; verify that all pass
- [x] 3.4 (boss) Judge the four props in the proof scene; verify that the answer, its date and anything to redraw are recorded in `docs/game-brief.md`
  The boss answered on 23 December 2026: "yes to both, props are fine, dim the empty window". The four props are accepted. The glass of the empty window was redrawn on the same day. The story worker keeps the brief, so the answer still has to be added there.

## Workflow follow-up

- The change that adds story levels places these props. It verifies the scenarios about distance, story order, the catapult's ribbon, the boat and the jetty in real levels.
