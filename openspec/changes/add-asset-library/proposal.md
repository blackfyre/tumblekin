# Proposal

## Why

The boss asked on 22 December 2026 for a look that is less like *Lemmings 2* and "more inspired by the Blackfyre design system", and named an asset library as the way there. Without agreed formats, scales and origin records, art would be drawn in forms that the game cannot use or that nobody can prove to be original.

**Partly blocked:** the visual direction is open. The boss chooses it from an options page that does not exist yet, because the design system could not be read when this proposal was written. Only the tool in task groups 2 and 3 can be built before that choice.

## What Changes

- A library of original art sources for the 56 assets in `docs/asset-inventory.md`, in one vector format with fixed scale, pivot and naming rules.
- Colours by role instead of by value. Each colourway gives every role a value, and each role states whether it comes from the design system or is an extension for this game.
- A record for every asset with its origin, method and licence state.
- A local tool that turns the sources into atlases, metadata and run-time inputs, checks them, and draws preview sheets.
- Collision outlines as separate data that the art can never change.
- Defined inputs for terrain and liquid, which the game draws at run time.

Every number here is a proposal until the boss accepts it.

Out of scope: choosing the visual direction, sound and music, changes to the design system, loading the library in the game, the shaders themselves, art for other levels, menus, a logo, third-party asset packs, and publishing.

## Capabilities

### New Capabilities

- `asset-sources`: what an art source, a colourway, a collision outline and an asset record contain, and which origins are allowed.
- `asset-build`: how sources become game-ready files, and which faults stop the build.
- `asset-presentation`: scale, pivots and readability, and what terrain and liquid need at run time.

### Modified Capabilities

None. The change relies on sizes from `prove-physics-feasibility` and `add-sandbox-level` and does not alter their requirements.

## Impact

- New `assets/` directory for sources, colourways, collision outlines and records.
- New `tools/assets/`, a separate Cargo workspace with its own lockfile and toolchain pin. The game does not depend on it.
- New generated document `docs/assets.md`, which is the asset record that task 4.4 of `add-sandbox-level` expects.
- `add-sandbox-level` currently uses placeholder art and puts final art out of scope. Showing the library in the sandbox needs a revision of that change, which the boss decides. This change does not make it.
- `.gitignore`, `README.md` and `AGENTS.md`.
