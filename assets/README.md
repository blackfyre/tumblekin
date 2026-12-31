# Asset library

Pixel art with colour cycling. Every PNG here is a source: open it, repaint it, save it. The asset tool never writes to a source.

## Repaint a frame

1. Open the PNG in a program that keeps an indexed palette, such as Aseprite, LibreSprite or GIMP.
2. Paint only with the colours in its palette. Do not add, sort or remove palette entries.
3. Keep the picture's size. Number 0 is transparent.
4. Save it as an indexed PNG under the same name.
5. Run `build`, `check` and `preview` as described in `tools/assets/README.md`.
6. Look at the pictures in `assets/preview/`.

The check names the file, the pixel and the entry when something is wrong. If a frame uses a role for the first time, add that role to the `roles` list in the record beside it.

To edit with a command instead, start from the current file, change only the named frames or areas, and use `read` and `write` of `tools/assets/pixels.mjs`. They keep the palette. Then compare with the last commit. This needs Node.js 22.2 or later:

```sh
node tools/assets/pixels.mjs compare HEAD
```

## Where things are

| Path | Contents |
|---|---|
| `contract.toml` | What every theme supplies, with sizes, pivots and timing. Shared assets. Reserved palette numbers |
| `collision/` | Outlines in cells, written by hand. They belong to the simulation, not to the art |
| `shared/` | Icons, symbols, lettering, cursors, the liquid disc and debug art |
| `walkers/<set>/set.toml` | The set's title, and whether the game uses it. Exactly one set does |
| `walkers/<set>/colours/` | The 12 colours of the set in warm and in cool light |
| `walkers/<set>/sources/walker/` | Every state of the contract |
| `themes/<theme>/palette.toml` | Roles, their purpose, and the ranges that cycle |
| `themes/<theme>/theme.toml` | Scale, layers (`background.near` is optional), and which light of a walker set belongs to each colourway |
| `themes/<theme>/colourways/` | One colour for each entry, except the walker entries |
| `themes/<theme>/sources/` | The theme's own art |
| `themes/<theme>/dressing/` | Where scenery stands in a level |
| `themes/<theme>/music.toml` | The theme's music as notes. `tools/assets/README.md` explains them |
| `shared/sound/` | One file of notes for each effect |
| `proof/` | The scenes that the previews draw: `sandbox.toml` in every theme, and `<theme>.toml` for the props of one theme |
| `options/` | Finished art that nothing uses. The tool does not read it |
| `build/`, `preview/` | Made by the tool, not committed |

## Rules for drawing

- A walker faces right and is mirrored for the other direction. Light it from above only.
- Walkers use only numbers 1 to 12, and nothing else uses those. Icons use no entry that cycles.
- Give every walker frame a dark outline (1) and a rim of light (4) on edges that face up. The two are at least 9:1 apart, so a set stays readable in any theme.
- A lost walker falls asleep. Do not draw it flattened, broken or limp.
- The catapult has seven parts. `arm` fills its collision outline exactly in all 24 frames, 0.05 radians apart. `sling` holds the bucket and rope and never covers the arm. `winding` follows the tension, `arm` and `sling` the angle. `arm-open` takes the place of `arm` while the bucket is open, with the first three frames only, and `side` is the part that lies folded down then. Four lamps use the range `tension`. While the catapult is not fully wound, the latch stands upright in an area of `winding` that the gear and the key leave free. `check` measures the lamps, and that the latch leaves that area in the last frame.
- `terrain.edge-*` holds four strips: top, underside, left and right. `terrain.edge-solid` has a second four without moss, for masonry that digging uncovers. In Lantern Falls the grown edge has grass and moss, and the cut edge only a thin orange rim, so a fresh hole shows. The top strip has 6 cells of air above 6 cells of ground, the underside 4 of ground above 8 of air, and the sides 2 of air beside 4 of ground.
- `liquid.kernel` and `liquid.phase` are greyscale amounts, not palette numbers. In `liquid.phase`, 256 stands for one whole turn of a range.
- Put new palette entries at the end. If a reference colour changes, every PNG of the theme must get the new palette: run `node tools/assets/pixels.mjs palette assets/themes/<theme>`. It changes no pixel's number, and writes nothing if one file has another order of entries.
- A walker is lighter than the edge on which it walks, and the edge is lighter than the ground. The background may be lighter than all of them, as the boss allowed on 29 December 2026: there the outline and the rim keep a walker clear. `check` measures this.
- Icons and counts are ink (`ui-dark`), drawn on light grounds. `hud.tag`, `hud.block` and `hud.plate` are the grounds of skills, of tools, and of time and the menu. Every theme shapes them so that the kinds differ in grey. `check` measures each icon against its ground in all four states, and that the ground behind it is quiet. The bar of an unavailable control ends above the row of the key and the number. The middle rows of `hud.counter` are plain, because a low strip leaves some of them out.
- The silhouettes of any two icons differ in at least 30% of their combined area.
- `hud.refused` and `hud.limit` bring their own dark ground, because they stand on paper, on the dark menu and in the level.
- Everything is original. Do not copy, trace or recolour art from another game or an asset pack.

## Lantern Falls, measured on 22 December 2026

The colours are the vibrant ones from the start. On 27 December 2026 the boss compared them with two muted sets and kept them. Lightness was measured on that day.

| Measure | Value | Limit |
|---|---:|---:|
| Palette entries used, with the red of the wheels since 31 December 2026 | 216 | 216 |
| Palette entries free | 40 | at least 40 |
| Lowest contrast of a walker's outline, body or rim against any other entry | 3.9:1 (Shibas) | 3:1 |
| The same for the travellers, hoppers and newts | 3.2:1, 3.4:1, 4.5:1 | 3:1 |
| A lit lamp of the catapult against an unlit one, on 31 December 2026: at dusk, by moonlight | 8.3:1, 8.8:1 | 3:1 |
| Rim light against outline: Shibas, travellers, hoppers, newts | 14.7:1, 9.8:1, 11.2:1, 19.2:1 | 9:1 |
| Closest two walker states: Shibas (`walker.stand` and `walker.walk`, on 30 December 2026), travellers, hoppers, newts (`walker.stand` and `walker.walk`) | 20%, 21%, 16%, 16% apart | 15% |
| Most flashes in a second, at the fastest cycling | 3 | 3 |
| Ground repeats after | 9,984 × 1,280 cells | 1,024 × 512 |
| Largest spread of the ground's brightness in grey, on 30 December 2026: at dusk, by moonlight | 0.074, 0.063 | 0.075 |
| Lightness (CIE L*) of the front row over the walkable edge, on 30 December 2026: at dusk, by moonlight | 15.9, 23.0 | 15 |
| The same for the walkable edge over the ground below, on 30 December 2026 | 19.2, 19.2 | 15 |
| Lowest contrast of a darker back row of Shibas against any other entry | 3.3:1 | 3:1 |
| Closest two icons, `icon.time-pause` and `icon.time-resume`, on 29 December 2026 | 48% apart | 30% |
| Light of the empty cottage window against the light of the exit, on 23 December 2026. `check` does not measure it | 27% at dusk, 26% by moonlight | 50% |

The options page used 242 entries. `docs/palette-merge.png` shows its scene with its own palette on the left and the merged ramps on the right, at dusk and by moonlight.
