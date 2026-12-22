# Proposal

## Why

The boss asked on 22 December 2026 for a look that is less like *Lemmings 2*, and named an asset library as the way there. The boss then settled the art form: "I'd like to see pixel color cycling animations in the game". Without agreed formats, palettes and origin records, art would be drawn in forms that cannot cycle, or that nobody can prove to be original.

The first request also named the Blackfyre design system as inspiration. After seeing the first options page the boss withdrew that: "Maybe the application of the design system wasn't the best of my ideas." The design system no longer constrains the game art.

**Partly blocked:** the visual direction is open. The boss chooses it from the two options pages. Only the tool in task groups 2 and 3 can be built before that choice.

## What Changes

- A library of original indexed pixel art for the 56 assets in `docs/asset-inventory.md`, with one art scale and fixed pivot and naming rules.
- One shared palette of at most 256 entries, and a file that names the ranges whose colours rotate. Pixels keep their palette number.
- Colours by role. A colourway gives every palette entry a colour, so changing it swaps the palette and redraws nothing. Each role states what it is for.
- A cycle clock that is separate from simulation time, so that cycling can never affect a replay.
- A record for every asset with its origin, method and licence state.
- A local tool that turns the sources into index images, palettes, metadata and run-time inputs, checks them, and draws previews.
- Collision outlines as separate data that the art can never change.
- Defined inputs for terrain and for liquid, including how particles become pixels that cycle.

Every number here is a proposal until the boss accepts it.

Out of scope: choosing the visual direction, sound and music, loading the library in the game, the game's shaders themselves, art for other levels, menus, a logo, third-party asset packs, and publishing.

## Capabilities

### New Capabilities

- `asset-sources`: what an art source, the palette, a colourway, a collision outline and an asset record contain, and which origins are allowed.
- `asset-build`: how sources become game-ready files, and which faults stop the build.
- `asset-presentation`: scale, pivots, readability and colour cycling, and what terrain and liquid need at run time.

### Modified Capabilities

None. The change relies on sizes from `prove-physics-feasibility` and `add-sandbox-level` and does not alter their requirements.

## Impact

- New `assets/` directory for sources, palette, colourways, collision outlines and records.
- New `tools/assets/`, a separate Cargo workspace with its own lockfile and toolchain pin. The game may use its small palette crate, which has no dependencies, and nothing else from it.
- About 120 lines of palette code copied from the boss's `palette-wallpapers` project under its MIT licence, with its notice.
- New generated document `docs/assets.md`, which is the asset record that task 4.4 of `add-sandbox-level` expects.
- `add-sandbox-level` currently uses placeholder art and puts final art out of scope. Showing the library in the sandbox needs a revision of that change, which the boss decides. This change does not make it.
- `.gitignore`, `README.md` and `AGENTS.md`.
