# Tasks

Do not start before the boss has approved this change and `add-asset-library` is complete.

## 1. Shadow first

- [ ] 1.1 Draw `scenery.cottage-shadow` with its record, and add the check that it equals `scenery.cottage` outside the round window; verify with one passing and one failing sample, and that `check` passes
- [ ] 1.2 Look at it at real size in both colourways; verify that coat, bag, spectacles and mug can each be named. If not, stop and tell the boss
  Stopped on 22 December 2026. Eight versions were drawn. At real size the figure and the strap can be recognised, but the spectacles look like a visor and the mug like a grey patch. `scenery.cottage-shadow` is not in the library, and 1.1 is not done. The boss decides how it goes on. The other three props continue without it.

## 2. The other props

- [x] 2.1 Draw `scenery.mug`; verify that `check` passes and that its sizes, steam and colours meet "Steaming mug"
- [x] 2.2 Draw `scenery.lantern-post-ribbon` and `scenery.ribbon`, and extend the check of 1.1 to the two posts and the ribbon's static colour; verify with one passing and one failing sample for each, and that at least 40 palette entries stay free
- [x] 2.3 Draw `scenery.work-bag`; verify that `check` passes and that its size and colours meet "Work bag"
- [ ] 2.4 Add the five pieces to `docs/asset-inventory.md` and correct its totals; verify that every scenery entry of `theme.toml` is listed there once
  Four pieces are listed. The fifth is the shadow of 1.1.

- [x] 2.5 Lay the boat of the sandbox on land and stand the jetty on the bank, in `dressing/sandbox.toml`; verify in the preview that the boat is at least 12 cells from the water, that every post of the jetty ends in the ground, and that no ribbon is near the boat

## 3. Proof

- [ ] 3.1 Add a proof scene with all five pieces, walkers in front of the mug and the bag, and a catapult with a ribbon, and draw it with `preview` in both colourways, with and without cycling; verify that the props change nothing in the sandbox preview and that the ribbon covers no part that shows the catapult's state in any of its four poses
  Drawn with four pieces: `assets/proof/lantern-falls.toml`. The shadow of 1.1 is missing.
- [ ] 3.2 Get the game designer's judgement of the proof scene against the spec; verify that each finding is resolved or listed for the boss
- [ ] 3.3 Run the four commands under "Checks" in `AGENTS.md` in `tools/assets/`, then `build`, `check` and `preview`; verify that all pass
- [ ] 3.4 (boss) Judge the four props in the proof scene; verify that the answer, its date and anything to redraw are recorded in `docs/game-brief.md`

## Workflow follow-up

- The change that adds story levels places these props. It verifies the scenarios about distance, story order, the catapult's ribbon, the boat and the jetty in real levels.
