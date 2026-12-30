# Trial for saved games

**Not shipped.** This workspace answers one question: can a level in play be saved and loaded fast and exactly, and still be loaded by a later version? It belongs to task 4.1 of the OpenSpec change `add-game-menu`. The results are in `docs/sandbox-results.md`, "Trial for saved games". If saved games are built, their code is written again in the game.

- `build.rs` copies the shipped simulation from `crates/sim/src` and adds one module to the end of some files, from `src/access`. It changes no shipped line, except one call for the older physics library. So the trial always measures the present simulation.
- `src/save.rs` is the file of way B. The lasting part is JSON in the game's own words, with every number stored as its bits. The exact part is the physics library's own state, packed with `postcard`.
- `src/main.rs`, `session.rs`, `settle.rs` and `old_files.rs` are the measuring program `trial`.
- `older-physics/` builds the same program with `rapier2d` 0.35.3, to write files that `trial` then reads.

The program does not check files as carefully as the game must. It is not a model for reading files from strangers.

## Run it

From this folder. The recordings belong to one build, so record again after a change.

```sh
export CARGO_BUILD_JOBS=3; unset RUSTUP_TOOLCHAIN
cargo build --locked --release
(cd older-physics && cargo build --locked --release --target-dir ../target/older)
trial=target/release/trial; older=target/older/release/trial; s=target/sessions

# Six minutes of both scenes. The reference scene takes a few minutes.
$trial record practice 21700 $s/practice
$trial record reference 21700 $s/reference
# Questions 1 and 2: sizes, then times. Each call of `time` is a new process.
$trial save $s/practice 127 600 1158 1460 1600 1701 2268 3601 7200 18000
$trial save $s/reference 60 200 300 700 920 1240 1850 2500 3600 18000
./times.sh load
./times.sh a
# Question 3: new processes with 1, 4 and 16 threads. Then many more moments in one process.
./resume.sh $s/practice b 127 600 1158 1460 1600 1701 2268 3601 7200 18000
./resume.sh $s/practice a 1701 18000
./resume.sh $s/reference b 60 200 300 700 920 1240 1850 2500 3600 18000
./resume.sh $s/reference a 920 18000
$trial sweep $s/practice 1 3600 37 60
$trial sweep $s/reference 1 2000 53 60
# Question 4: the shipped measuring program with the new dependencies, beside the shipped one.
(cd ../.. && cargo build --locked --release -p sim)
./times.sh cost 12
# Question 5.
$trial settle $s/practice 127 600 1158 1460 1600 1701 2268 3601 7200 18000
$trial settle $s/reference 60 200 300 700 920 1240 1850 2500 3600 18000
# Question 6.
$trial old $s/practice 7200
$older record practice 1900 $s/older-practice
$older save $s/older-practice 127 600 1158 1460 1600 1701
$trial foreign $s/older-practice 127 600 1158 1460 1600 1701
$older record reference 2000 $s/older-reference
$older save $s/older-reference 60 200 300 700 920 1850
$trial foreign $s/older-reference 60 200 300 700 920 1850
```

`cargo test --locked --release` is a quick check of the trial itself. `trial events <folder>` lists what happens in a session, to choose moments.

## Direct dependencies (ADR 0044)

| Crate | Reason |
|---|---|
| `rapier2d` 0.36.1 with `enhanced-determinism` and `serde-serialize`, `rayon` 1 | The shipped simulation needs both. `serde-serialize` gives access to the physics library's inner state, which nothing else can read or restore |
| `serde` 1.0.230 with `derive`, `serde_json` 1.0.157 | The lasting part. The game already uses both in the same versions |
| `postcard` 1.2.0 | Packs the exact part and keeps every bit of a number. JSON would be larger and cannot hold special numbers. Writing a format for all types of the physics library by hand is far more work |
