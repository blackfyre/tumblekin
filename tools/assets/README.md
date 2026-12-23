# Asset tool

Turns the sources in `assets/` into the files that the game loads, checks them and draws previews. It has its own Cargo workspace, so its dependencies do not enter the game. The game uses only the two crates in `palette/` and `draw/`.

Run it from the repository's root:

```sh
unset RUSTUP_TOOLCHAIN
export CARGO_BUILD_JOBS=3
cargo +1.100.1 run --locked --release --manifest-path tools/assets/Cargo.toml -- build
cargo +1.100.1 run --locked --release --manifest-path tools/assets/Cargo.toml -- check
cargo +1.100.1 run --locked --release --manifest-path tools/assets/Cargo.toml -- preview
```

`build` writes `assets/build/` and `docs/assets.md`. `check` changes nothing. `preview` reads only `assets/build/` and the scene in `assets/proof/`, and writes `assets/preview/`.

The level, the screen, the crowd and the cycling page show the walker set that the game uses. `assets/preview/walkers/<set>/` shows each set in every theme and on plain ground, and `catapult-<colourway>.png` shows the catapult's four poses.

A theme with a scene `assets/proof/<theme>.toml` also gets `props-<colourway>-*.png`, at rest and at three moments of its cycles, and `props-catapult-<colourway>.png`. For Lantern Falls they show the story props.

The toolchain is named in the command because `rust-toolchain.toml` and `.cargo/config.toml` apply only inside `tools/assets/`. Resolve or update dependencies from that folder, so that the 7-day release age is enforced.

## Parts

| File | Contents |
|---|---|
| `palette/` | Colour cycling, without dependencies. The game uses it too |
| `draw/` | How ground and liquid become palette numbers, without dependencies. The game uses it too |
| `src/model.rs` | The files that people write |
| `src/check.rs` | Faults in files, and measurements of the art |
| `src/pack.rs` | Atlas pages, palettes and metadata |
| `src/preview.rs`, `src/page.html` | Pictures and the cycling page |
| `pixels.mjs` | Helper for edits by command: shows, compares and rewrites the numbers of a PNG. The tool does not use it |

## Dependencies

Each direct dependency is justified under ADR 0044 (Accepted). The lockfile and the 7-day release age follow ADR 0061 (Proposed, adopted here as a project choice).

| Crate | Why |
|---|---|
| `png` | Reads and writes indexed PNG and keeps the palette order. Compression is not worth writing here |
| `serde` | Reads and writes the data files |
| `serde_json` | Metadata for the game |
| `toml` | Contract, palettes, records and scenes |
| `sha2` | Hashes of reused sources |
