# Builds

GitHub builds a release whenever a code change reaches `main`, with `.github/workflows/release.yml`. The boss asked for this on 23 December 2026, instead of a build every night.

A code change is one that touches a package or its build: `crates/`, `assets/`, `tools/assets/`, `packaging/`, `.cargo/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `about.toml`, `about.hbs`, `LICENSE` or the workflow. Markdown files, `assets/options/` and `assets/proof/` do not count, because they are not packed. The list stands in the workflow.

| Package | Contents | State |
|---|---|---|
| `…-linux-x86_64.tar.gz` | The game with its art and sound. Needs a Wayland desktop, glibc 2.39 or later, and the ALSA library `libasound.so.2` | Developed on Linux |
| `…-windows-x86_64.zip` | The game with its art and sound | The tests of the simulation pass on Windows, and the first build started under Wine on Linux. **Nobody has started it on a real Windows yet** |
| `…-trimui-smart-pro-speed-test.zip` | A NextUI pak that measures the speed of the practice level | **Not the game.** An earlier build ran on one device: see the result below |

## Download

1. Open <https://github.com/blackfyre/tumblekin/releases>. No account is needed.
2. Choose a package under "Assets" of the newest build.

Every build is marked as a pre-release, because none of them is a finished version. Its tag is `build-<date>-<time>-<commit>`, with the time of the commit in UTC. The file that ends in `-sha256.txt` lists the SHA-256 of each package.

The packages are not signed, so Windows can warn before the first start. On Windows, replays are in `%LOCALAPPDATA%\tumblekin\replays` and settings in `%LOCALAPPDATA%\tumblekin\settings.json`, and the system's setting for reduced motion is not read: start the game with `--still` instead.

If the game says "The game cannot start", a file is missing or damaged. Unpack the whole package again into a new folder. Settings and replays are kept, because they are elsewhere.

## Sound on Linux

The game does not start without the library `libasound.so.2`, even with `--mute`. Most desktops have it. Its package is `alsa-lib` on Fedora and `libasound2t64` on Ubuntu 24.04. Building the game also needs its development files: `alsa-lib-devel` on Fedora, `libasound2-dev` on Ubuntu.

A sound device is not needed. Without one the game says so once, and on its options page, and stays silent.

Two tests need a certain sound device, so `cargo test` leaves them out. Give ALSA a configuration of its own, so that nothing is heard:

```sh
# A device that swallows everything
echo 'pcm.!default { type null }' > /tmp/null.conf
ALSA_CONFIG_PATH=/tmp/null.conf cargo test --locked -p game a_silent_device -- --ignored
# No device at all
echo '# nothing' > /tmp/none.conf
ALSA_CONFIG_PATH=/tmp/none.conf cargo test --locked -p game without_a_device -- --ignored
```

## Use the pak

The game cannot draw on the TrimUI Smart Pro yet, because its window needs a desktop that the device does not have. The pak answers the first question of a port: is the processor fast enough?

1. Unpack the zip onto the root of the SD card, so that its `Tools` folder joins the one on the card.
2. Start **Tumblekin Speed Test** from Tools on the device.
3. Wait until NextUI's menu returns. The screen shows no progress. If the estimate of 30 ms for a tick is right, it takes about 3 to 5 minutes.
4. Read `Tumblekin speed test.txt` on the root of the SD card.

It runs 30 seconds of the practice level with 4, 2 and 1 threads. The scene is light: up to 36 walkers, about 25 on average, and 905 liquid particles. The level allows 100 walkers, 30 crates and 5,000 particles. A tick must take less than 16.7 ms for full speed, and drawing has to fit in that time too.

### Result of 23 December 2026

The boss ran the pak of `ba99ed2` on a Smart Pro, with the processor at 2.0 GHz. Another program was probably running in the background.

| Threads | Median | 99th percentile | Maximum |
|---|---|---|---|
| 4 | 11.67 ms | 21.75 ms | 27.93 ms |
| 2 | 16.36 ms | 22.75 ms | 32.33 ms |
| 1 | 27.32 ms | 33.53 ms | 35.43 ms |

26 pictures per second are the minimum that has to hold, so each picture has at most 38 ms. In that time the game runs two or three ticks. Three median ticks take 35 ms with 4 threads, and slow ones more. **So this result does not show that the minimum holds**, even before drawing. The test now also prints the slowest three ticks in a row, and starts with two more crates, because the drop from the ledge kills since then. Drawing on the device, heat and long sessions are not measured.

**The full level is far from running at full speed there.** The table is for the light scene only. This is a rough estimate for full load, not a measurement:

| Scene | Median on the boss's desktop | Median on the Smart Pro, 4 threads |
|---|---|---|
| Light scene of the test | About 1.03 ms | 11.67 ms, measured |
| Reference scene: 100 walkers, 30 crates, 5,000 particles | About 5.5 ms, about 5 times as much | **About 60 ms, estimated** |

Full speed needs a tick in less than 16.7 ms, before drawing. The estimate assumes that full load costs about 5 times as much on the device too, which nobody has checked.

**Open question for the later Smart Pro change:** smaller crowds, less water or a cheaper simulation? Nothing is decided.

## Start a build by hand

```sh
gh workflow run release.yml
```

On `main` this publishes the newest commit, unless it is already published. On another branch, add `--ref <branch>`: nothing is published, and the packages stay attached to the run for 30 days.

## Good to know

- A replay belongs to one build, so a build cannot open the replays of another one.
- The run tests the whole workspace on Linux and the simulation on Windows. It does not replace the checks in `AGENTS.md`: it runs no formatter, no lint and no `cargo deny`.
- If one package fails, nothing is published.
- Actions are pinned to a commit. Only the last job, which publishes, can write to the repository, and it runs no code from it.
- Releases are not deleted automatically.
- `about.toml` lists the accepted licences for `THIRD-PARTY-LICENCES.txt` in the packages. Keep it equal to the list in `deny.toml`. The run fails when a crate has another licence.
