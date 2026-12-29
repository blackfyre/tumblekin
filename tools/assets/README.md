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
| `src/lightness.rs` | What stays clearest in play: walkers, walkable edges, then the ground |
| `src/pack.rs` | Atlas pages, palettes and metadata |
| `src/preview.rs`, `src/page.html` | Pictures and the cycling page |
| `src/sound.rs` | Files with notes, WAV files, and the checks for sound |
| `src/synth.rs` | The synthesiser |
| `pixels.mjs` | Helper for edits by command: shows, compares and rewrites the numbers of a PNG, and puts new reference colours into all files of a theme. The tool does not use it. Its tests run with `node --test tools/assets/` |

## Sound

The music of a theme is `assets/themes/<theme>/music.toml`, and each effect is a file in `assets/shared/sound/`. `build` turns them into `<theme>/music.wav` and `shared/sound/<effect>.wav` inside `assets/build/`, which any player can play, and lists them in `shared/sounds.json`. `check` states the length, the loudest sample and the most notes at once for each sound.

A file has a head, a record, instruments and tracks. The fields of an instrument are described in `src/synth.rs`. A track is one line of notes for one instrument:

| Written | Means |
|---|---|
| `F#4:1.5` | The note F sharp in octave 4 for 1.5 beats. `A4` has 440 Hz. Flats are written `Bb3` |
| `D3+A3+F#4:3` | Several notes at once |
| `-:0.5` | A rest |
| `A4:1*0.8` | At 80% of its strength |
| `\|` | The end of a bar. The build fails if the bar is too long or too short |

- Every track of a piece of music must reach its end exactly. What still rings there is mixed into the beginning.
- `sketch = true` allows music shorter than 60 s. Finished music does not have it.
- Music may use at most 6 instruments and 9 notes at once, each counted until it is silent. Repeats of the echo are not counted.
- The checks cannot say whether a sound is good. A person has to listen.

## Dependencies

Each direct dependency is justified under ADR 0044 (Accepted). The lockfile and the 7-day release age follow ADR 0061 (Proposed, adopted here as a project choice).

| Crate | Why |
|---|---|
| `png` | Reads and writes indexed PNG and keeps the palette order. Compression is not worth writing here |
| `serde` | Reads and writes the data files |
| `serde_json` | Metadata for the game |
| `toml` | Contract, palettes, records and scenes |
| `sha2` | Hashes of reused sources |
