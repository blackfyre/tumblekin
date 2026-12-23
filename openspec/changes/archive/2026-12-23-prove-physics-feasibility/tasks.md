# Tasks

## 1. Workspace

- [x] 1.1 Create `spikes/physics/` as a separate Cargo workspace with `sim` and `viewer` crates, the Rust 1.100.1 pin, a committed lockfile and the 7-day release-age setting; verify that `cargo build --locked --release --workspace` passes and that `cargo tree -p sim` lists no Bevy crate
- [x] 1.2 Disallow default `HashMap` and `HashSet` in `sim` through Clippy; verify that `cargo clippy --locked --all-targets -- -D warnings` passes, and fails when one is added temporarily
- [x] 1.3 Write `spikes/physics/README.md` with the purpose, the "not shipped" notice, the reason for each direct dependency and one command per gate; verify that each listed command exists

## 2. Terrain and repeatability

- [x] 2.1 Implement the fixed tick, the input list and the state hash; verify with a test that moving one input by one tick is reported at the first differing tick
- [x] 2.2 Implement the terrain grid, circular removal and merged box colliders per chunk; verify with the F7 tests for exact cells, free passage and a falling crate
- [x] 2.3 Implement the F1 runner, which compares separate processes and thread counts; verify that it passes on a scene with terrain and crates only

## 3. Liquid

- [x] 3.1 Implement the particle solver against the terrain grid, without bodies; verify with the F6 tests for conservation, resting depth and the wall 4 cells thick, and the F7 dam breach test
- [x] 3.2 Add two-way coupling with crates; verify with the F4 tests (float, sink, current) within the limits that the boss accepted on 23 December 2026, and the F5 test (level rise). The original F4 is a miss: small crates hang, and that test stays in the code, ignored
- [x] 3.3 Measure tick cost with 5,000 particles and 30 crates; verify that `docs/physics-spike/results.md` records the 50th and 99th percentiles and the maximum
- [x] 3.4 Rerun F1 with liquid; verify that all hashes match across 10 processes and with 1, 4 and 16 threads
- [x] 3.5 Apply the stop rule in design.md if F2, F4, F5 or F6 fails after two tuning rounds; verify that the results record either "fallback not needed" or the fallback's result for each gate

## 4. Catapult and walkers

- [x] 4.1 Implement the catapult and the walker handover in both directions; verify with the F8 tests for group throw, no passage through ground, handover distance and recovery

## 5. Display

- [x] 5.1 Implement `viewer` with the reference scene, simple shapes, pause, single step and frame-interval logging; verify that it starts as a native Wayland client on the Intel Arc Pro B50

## 6. Gates and decision

- [x] 6.1 Run F1 and F4 to F8 on the complete reference build; verify that `docs/physics-spike/results.md` lists each gate, command, limit and result
- [x] 6.2 Run F2 three times and F3 once on the boss's machine; verify that the results record every run, the system load and the versions of the kernel, Mesa, COSMIC and Rust
- [x] 6.3 Write `docs/physics-spike/decision.md` with pass or fail per gate, the chosen stack, the limits found and what was not tested; verify that every statement cites a result
- [x] 6.4 (boss) Watch the displayed scene and accept or reject the decision record; verify that the answer and its date are recorded in `docs/physics-spike/decision.md`
