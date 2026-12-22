# Proposal

## Why

The boss asked on 22 December 2026 for a look that is less like *Lemmings 2*, and named an asset library as the way there. The boss then settled the art form: "I'd like to see pixel color cycling animations in the game". Without agreed formats, palettes and origin records, art would be drawn in forms that cannot cycle, or that nobody can prove to be original.

The first request also named the Blackfyre design system as inspiration. After seeing the first options page the boss withdrew that: "Maybe the application of the design system wasn't the best of my ideas." The design system no longer constrains the game art.

After the second page the boss accepted all four of its worlds as level themes, chose Lantern Falls as the first, and decided that the first playable uses this art. A theme must therefore be something that can be swapped.

After seeing the finished theme the boss approved it, asked for a catapult with more character, and chose the wind-up Shiba Inu as the walker for now, with the other walkers developed for later. Walkers therefore leave the themes and become sets of their own.

## What Changes

- A theme contract: the same frame counts, timing, sizes in cells, pivots, collision outlines, terrain roles, tool strip slots, icon meanings and named cycle ranges for every theme.
- Four walker sets of 12 states each, which work in every theme: the wind-up Shibas, which the game uses, and the hooded travellers, horned hoppers and glow newts, which it does not use yet.
- 27 shared assets, and the complete Lantern Falls theme with 39 assets, as original indexed pixel art. `docs/asset-inventory.md` lists them.
- One palette of at most 256 entries for each theme, with 28 reserved numbers that mean the same in every theme, and a file that names the ranges whose colours rotate. Pixels keep their palette number.
- Colours by role. A colourway gives every palette entry a colour, so changing it swaps the palette and redraws nothing. Each role states what it is for.
- A cycle clock that is separate from simulation time, so that cycling can never affect a replay.
- A record for every asset with its origin, method and licence state.
- A local tool that turns the sources into index images, palettes, metadata and run-time inputs, checks them, and draws previews.
- Collision outlines as separate data that the art can never change.
- Defined inputs for terrain and for liquid, including how particles become pixels that cycle.

Every number here is a proposal until the boss accepts it.

This change builds the contract and one theme. Copper Coast, Toymaker's Bench and Glow Deep each get their own later OpenSpec change.

Out of scope: the other three themes, sound and music, loading the library in the game, the game's shaders themselves, art for other levels, menus, a logo, third-party asset packs, and publishing.

## Capabilities

### New Capabilities

- `asset-sources`: what an art source, the palette, a colourway, a collision outline and an asset record contain, and which origins are allowed.
- `asset-themes`: what every theme and every walker set supplies, what all themes share, and why levels do not depend on a theme.
- `asset-build`: how sources become game-ready files, and which faults stop the build.
- `asset-presentation`: scale, pivots, readability and colour cycling, and what terrain and liquid need at run time.

### Modified Capabilities

None. The change relies on sizes from `prove-physics-feasibility` and `add-sandbox-level` and does not alter their requirements.

## Impact

- New `assets/` directory for the contract, shared art, the theme, the walker sets, collision outlines and the proof scene.
- New `tools/assets/`, a separate Cargo workspace with its own lockfile and toolchain pin. The game may use its small palette crate, which has no dependencies, and nothing else from it.
- About 120 lines of palette code copied from the boss's `palette-wallpapers` project under its MIT licence, with its notice.
- New generated document `docs/assets.md`, which is the asset record that task 4.4 of `add-sandbox-level` expects.
- `add-sandbox-level` uses this library, by the boss's decision of 22 December 2026. Loading and drawing it in the game belongs to that change.
- `.gitignore`, `README.md` and `AGENTS.md`.
