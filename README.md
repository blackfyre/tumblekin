# Tumblekin

A 2D puzzle game in Rust about guiding a crowd of small walkers to safety through terrain that can be destroyed, machines that throw things and liquids that flow. The title is "Tumblekin: Back by Morning". It still needs a proper name check before anything is published.

The game is being built. The physics spike is accepted with limits, and the art of the first level theme and the tool that packs it exist:

- `docs/game-brief.md`: what the game is, and which design choices are still proposals.
- `docs/technical-comparison.md`: the engine, physics and fluid options, with evidence and a recommendation.
- `openspec/specs/`: what the simulation and the art are specified to do.
- `spikes/physics/`: the spike's code, with instructions to watch it. Never shipped.
- `docs/physics-spike/`: its results and the decision record.
- `openspec/changes/add-sandbox-level/`: the current work, a first playable sandbox level.
- `docs/asset-inventory.md`, and `asset-*` and `lantern-falls-props` in `openspec/specs/`: the art that the game needs, and how it is made and checked. The art is pixel art with colour cycling. The first of four level themes is Lantern Falls.
- `assets/`: the art itself, as indexed PNG files that a person can repaint. `assets/README.md` explains how.
- `docs/theme-directions/`: how the other three level themes should look.
- `tools/assets/`: the tool that builds, checks and previews the art. Its README has the commands.

## Licence

Not decided. Until the boss chooses a licence, no permission to use, copy or distribute this work is granted.
