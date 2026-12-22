# Asset library

Pixel art with colour cycling. Every PNG here is a source: open it, repaint it, save it. No command writes to a source.

## Repaint a frame

1. Open the PNG in a program that keeps an indexed palette, such as Aseprite, LibreSprite or GIMP.
2. Paint only with the colours in its palette. Do not add, sort or remove palette entries.
3. Keep the picture's size. Number 0 is transparent.
4. Save it as an indexed PNG under the same name.
5. Run `build`, `check` and `preview` as described in `tools/assets/README.md`.
6. Look at the pictures in `assets/preview/`.

The check names the file, the pixel and the entry when something is wrong. If a frame uses a role for the first time, add that role to the `roles` list in the record beside it.

## Where things are

| Path | Contents |
|---|---|
| `contract.toml` | What every theme supplies, with sizes, pivots and timing. Shared assets. Reserved palette numbers |
| `collision/` | Outlines in cells, written by hand. They belong to the simulation, not to the art |
| `shared/` | Icons, symbols, lettering, cursors, the liquid disc and debug art |
| `themes/<theme>/palette.toml` | Roles, their purpose, and the ranges that cycle |
| `themes/<theme>/colourways/` | One colour for each entry |
| `themes/<theme>/sources/` | The theme's own art |
| `themes/<theme>/dressing/` | Where scenery stands in a level |
| `proof/` | The scene that the previews draw |
| `build/`, `preview/` | Made by the tool, not committed |

## Rules for drawing

- A walker faces right and is mirrored for the other direction. Light it from above only.
- Walkers and icons use no entry that cycles.
- `terrain.edge-*` holds four strips: top, underside, left and right. `terrain.edge-solid` has a second four without moss, for masonry that digging uncovers. The top strip has 6 cells of air above 6 cells of ground, the underside 4 of ground above 8 of air, and the sides 2 of air beside 4 of ground.
- `liquid.kernel` and `liquid.phase` are greyscale amounts, not palette numbers. In `liquid.phase`, 256 stands for one whole turn of a range.
- Put new palette entries at the end. If a reference colour changes, every PNG of the theme must get the new palette.
- Everything is original. Do not copy, trace or recolour art from another game or an asset pack.

## Lantern Falls, measured on 22 December 2026

| Measure | Value | Limit |
|---|---:|---:|
| Palette entries used | 209 | 216 |
| Palette entries free | 47 | at least 40 |
| Lowest contrast of a walker's outline or cloak against any other entry | 3.0:1 | 3:1 |
| Most flashes in a second, at the fastest cycling | 3 | 3 |
| Closest two walker states, `walker.stand` and `walker.walk` | 21% apart | 15% |
| Ground repeats after | 3,328 × 1,280 cells | 1,024 × 512 |

The options page used 242 entries. `docs/palette-merge.png` shows its scene with its own palette on the left and the merged ramps on the right, at dusk and by moonlight.
