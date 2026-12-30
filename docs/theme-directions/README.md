# Directions of the level themes

The options page of 22 December 2026, from which the boss chose all four worlds. Lantern Falls (D) is built. For the other three, this is the only picture of what the boss accepted:

| World | Second palette | Art pixels per cell | Palette entries | Of which cycle | Pictures |
|---|---|---:|---:|---:|---|
| Copper Coast (E) | Neon night | 1 | 167 | 122 | `e-copper-coast*.png` |
| Toymaker's Bench (F) | Winter morning | 2 | 161 | 81 | `f-toymakers-bench*.png` |
| Glow Deep (G) | Fire season | 2 | 198 | 116 | `g-glow-deep*.png` |

`-variant` shows the second palette and `-crowd` the walkers in a crowd. `index.html` shows all four worlds moving. Open it in a browser. It is one file and uses no network. Its script holds the colours, the cycle ranges and the code that painted each scene.

## What no longer holds

- On 29 December 2026 the boss chose a newer set of concept pictures as the look of all four worlds (decisions 101 and 102 in `docs/game-brief.md`). They are kept outside the repository and are a guide only: every picture is drawn again for the game (decision 108). Where they differ from the pictures here, the newer set wins. The second palettes are shown only here.
- The colours of Lantern Falls stay as vibrant as before (the boss, 27 December 2026). Its new drawings and the redrawn Shibas are in the game, from `openspec/changes/repaint-quiet-valley`, and `docs/screenshots/` shows them. The other three worlds are approved in `add-copper-coast`, `add-glow-deep` and `add-toymakers-bench`, and all four have the same wooden tool strip (decisions 110 and 111).
- The page is a reference for look and colour, not a source. The PNG files under `assets/` are the sources, and a new theme follows `assets/contract.toml`.
- The wind-up Shiba is the walker in every world, not the walkers on the page. The bears of Toymaker's Bench were dropped. The hoppers and newts are finished as walker sets.
- The page lights walkers from one side. Walkers are now lit from above only.
- The catapult has five parts and a tension, and there is more scenery and edge art than on the page.
- The page's level is a stand-in, and so is its physics.
