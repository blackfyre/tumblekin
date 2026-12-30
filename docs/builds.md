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
3. Wait about 2 minutes, worked out from the times below. The screen shows how far the test is.
4. Wait for the page **FINISHED**. If a red page comes instead, do what it says.
5. Press any button, or wait 2 minutes. NextUI's menu returns.
6. Switch the device off, and take the card out.
7. Read `Tumblekin speed test.txt` on the root of the SD card. Its last line is `finished` only if every part succeeded.

### What the screen shows

Both tests for the device follow the boss's rule on feedback (decision 77 in `docs/game-brief.md`). They share `packaging/trimui/common.sh` and `packaging/trimui/screen.rs`. The letters on the pages are drawn from the font Liberation Mono and stay under its licence, `packaging/trimui/LETTERS-LICENCE.txt`.

- **At once:** a page with the name of the test, how long it takes, and when to call it a hang.
- **During the test:** a line with the part, the step and the time, and a bar. It changes about every 2 seconds, and about every 5 in the heat part.
- **At the end:** FINISHED, THE TEST STOPPED EARLY with the error and its part, A FILE OF THE TEST IS DAMAGED, or THE CARD CANNOT BE WRITTEN. The red pages say what to do.

`… log.txt` beside the result has each step with its time. The log of the run before is `… log before.txt`. The start script compares its files with `files.sha256` first, and measures nothing if one is damaged. If the script itself is damaged, no page can appear and no log exists: copy the folder again.

NextUI's program `show2.elf` draws the pages. It is frozen while a tick or a picture is measured, and woken for about 0.1 seconds between two of them. The tick after such a pause can be slower than the others, which is not measured. If `show2.elf` is missing or ends, the pages go straight to the framebuffer. If that fails too, the log says `NOTHING CAN BE SHOWN`.

**Tested on 24 December 2026** through both start scripts, with the programs for the device under emulation and with NextUI's `show2` built for a computer. **Only the device can prove** that its own `show2.elf` behaves the same and keeps the picture while it is frozen, that the framebuffer is visible, that its buttons end the last page, and what a change of the line costs there.

It runs 30 seconds of the practice level with 4, 2 and 1 threads. The scene is light: up to 36 walkers, about 25 on average, and 905 liquid particles. The level allows 100 walkers, 30 crates and 5,000 particles. A tick must take less than 16.7 ms for full speed, and drawing has to fit in that time too.

### Result of the light scene, 23 December 2026

The boss ran the pak of `ba99ed2` on a Smart Pro, with the processor at 2.0 GHz. Another program was probably running in the background.

| Threads | Median | 99th percentile | Maximum |
|---|---|---|---|
| 4 | 11.67 ms | 21.75 ms | 27.93 ms |
| 2 | 16.36 ms | 22.75 ms | 32.33 ms |
| 1 | 27.32 ms | 33.53 ms | 35.43 ms |

26 pictures per second are the minimum that has to hold, so each picture has at most 38 ms. In that time the game runs two or three ticks. Three median ticks take 35 ms with 4 threads, and slow ones more. **So this result does not show that the minimum holds**, even before drawing. The test now also prints the slowest three ticks in a row, and starts with two more crates, because the drop from the ledge kills since then. The stress test below measured drawing and heat.

## Stress test for the TrimUI Smart Pro

The boss approved it on 23 December 2026: "We can stress test the Trimui". It measures what the speed test leaves open: full load, how the load divides, drawing, and heat. No release contains it.

### Run it

`tools/stress/` holds the program, its start script and `pack.sh`, in a Cargo workspace of its own. Pack the art first, as `tools/assets/README.md` describes. Then build the folder for the card on a Linux machine with Rust:

```sh
tools/stress/pack.sh <new folder>
```

1. Stop other programs in the background of the device.
2. Connect the device to its charger and leave it there. On battery, NextUI goes to sleep by itself soon after the test, and the device then looks switched off.
3. Copy the folder `Tools` from the new folder onto the root of the SD card, so that it joins the one there.
4. Start **Tumblekin Stress Test** from Tools.
5. Wait about 6 minutes for the page **FINISHED**. "What the screen shows" above describes the pages. If a red page comes instead, do what it says.
6. Press any button, or wait 2 minutes. NextUI's menu returns.
7. Switch the device off, and take the card out.
8. Read `Tumblekin stress test.txt` on the root of the SD card. Its last line is `finished` only if every part succeeded.

Good to know:

- Each measurement ends after a fixed time, so a slow device gets through fewer ticks. All of them start with the first tick of the reference scene and stop after 300.
- The heat part no longer runs without any pause: the screen changes every 5 seconds, for about 0.1 seconds. The result below is from before that.
- A smaller load is the reference scene with fewer walkers, crates and particles. The same share of the walkers can swim, and new walkers replace those that tire or are lost in another way.
- The program compiles the drawing code of `crates/game` a second time, without Bevy. A new link from that code to another file breaks its build, and no automatic run checks this.
- The release job builds for the same target on an ARM machine with that system's linker. `pack.sh` uses `rust-lld` instead. Compiler, target and options are the same, so only a small difference in speed is expected. It is not measured.

### Result of the stress test, 23 December 2026

Measured on a Smart Pro whose processor stayed at 2.0 GHz. All parts ran to the end. **The build is older than Swim, tiring and the third layer of the background:** it is `30e2e63` with later changes that were not committed yet. Its reference scene had no swimmers. A program in the background was probably running.

Time of a tick in ms:

| Threads | Walkers | Crates | Particles | Median | 99th percentile | Maximum | Slowest three in a row |
|---|---|---|---|---|---|---|---|
| 4 | 100 | 30 | 5,000 | 69.23 | 83.37 | 90.34 | 242.45 |
| 2 | 100 | 30 | 5,000 | 107.17 | 124.49 | 126.62 | 364.10 |
| 1 | 100 | 30 | 5,000 | 185.06 | 202.66 | 203.33 | 607.55 |
| 4 | 100 | 30 | 2,500 | 37.28 | 45.99 | 50.97 | 133.79 |
| 4 | 100 | 30 | 1,000 | 16.29 | 19.75 | 22.80 | 57.21 |
| 4 | 100 | 30 | 0 | 1.62 | 2.13 | 6.30 | 9.40 |
| 4 | 50 | 15 | 2,500 | 35.47 | 40.29 | 41.47 | 119.94 |
| 4 | 50 | 15 | 1,000 | 15.10 | 18.76 | 20.12 | 56.10 |
| 4 | 25 | 8 | 5,000 | 65.95 | 77.45 | 81.29 | 228.77 |
| 4 | 25 | 8 | 2,500 | 35.03 | 39.61 | 41.05 | 118.01 |
| 4 | 25 | 8 | 1,000 | 13.86 | 16.62 | 20.73 | 49.90 |
| 4 | 25 | 8 | 0 | 0.79 | 1.49 | 5.15 | 6.32 |
| 4 | 10 | 3 | 1,000 | 14.00 | 16.44 | 19.76 | 50.23 |

The liquid takes 65 of the 69 ms at full load. Fewer walkers hardly help.

Time to compose a picture for 1280 × 720 in ms, without showing it:

| Zoom | View | 25 walkers, no liquid: median, maximum | 100 walkers, no liquid: median, maximum | Full load: median, maximum |
|---|---|---|---|---|
| 2 | Still | 3.15, 3.25 | 4.44, 4.56 | 64.37, 66.81 |
| 2 | Scrolling | 4.34, 4.61 | 5.86, 6.01 | 68.40, 70.73 |
| 2 | Still, ground removed | Not measured | Not measured | 69.63, 73.46 |
| 1 | Still | 3.72, 3.78 | 5.21, 5.32 | 67.22, 68.95 |
| 1 | Scrolling | 10.55, 10.87 | 12.39, 12.89 | 76.20, 78.50 |
| 1 | Still, ground removed | Not measured | Not measured | 71.42, 81.37 |

At full load, 61 to 62 ms of a still picture go into finding the pixels of the liquid. At zoom 2 the tool strip took 144 of the 360 rows of art pixels.

Heat: in 3 minutes at full load, the median of each half minute stayed between 69.4 and 71.4 ms. The processor kept its speed and all four cores, and went from 45 to 68 °C. One half minute had single ticks of up to 142 ms, probably because of a program in the background.

### What holds 26 pictures per second

A picture has at most 38.4 ms. In that time the game runs two or three ticks, because 60 ticks fall on 26 pictures. The slowest three ticks in a row and the slowest picture have to fit together.

- **Holds, before the picture is shown:** the measured loads without liquid. With 100 walkers, 9.4 ms of ticks and at most 12.9 ms of drawing leave 16 ms at zoom 1, and 23 ms at zoom 2.
- **Does not hold:** every measured load with liquid. With 1,000 particles, even 10 walkers need 50 ms for the slowest three ticks alone.
- **Estimate, not a measurement:** about 250 to 400 particles might fit with 100 walkers, if the cost grows evenly between the measured points. Showing the picture is not part of that. The practice level has 905 particles.

**Not proven:** the time to show a picture on the device's screen, colours on its graphics chip, drawing with 1,000 or 2,500 particles, sound, swimmers, the new look of Lantern Falls with its third layer, back row and tool strip, and play for longer than 3 minutes.

**The way forward:** smaller crowds alone do not help. On 24 December 2026 the boss approved an experiment with a cheaper simulation of the liquid: a simpler calculation of its pressure, and special instructions of ARM processors (decision 76 in `docs/game-brief.md`). It runs in a separate copy, and nothing in the game changes yet.

### Result of the experiment with a cheaper liquid, 24 December 2026

Measured on a Smart Pro with 4 threads, 100 walkers and 30 crates, for 300 ticks. Times in ms. Each load ran three times: the median is the middle run, and the slowest three ticks in a row are the worst run. **The picture is not included.**

| Particles | Liquid | Median | Slowest three in a row |
|---|---|---|---|
| 1,000 | Today's | 20.5 | 107.5 |
| 1,000 | Simpler pressure | 9.5 | 41.5 |
| 1,000 | Vector instructions | 18.7 | 74.4 |
| 1,000 | Both | 8.2 | 36.0 |
| 2,500 | Both | 11.3 | 48.2 |

- **No load with liquid holds 26 pictures per second once drawing is added.** This is a calculation: the slowest three ticks plus the slowest picture without liquid from the stress test. With 1,000 particles and both methods that is at least about 42 ms at zoom 2 and 49 ms at zoom 1, and a picture has at most 38.4 ms. Finding the liquid's pixels comes on top, and was not measured with 1,000 or 2,500 particles.
- Today's liquid was slower here than in the stress test above, which used an older build. The reason is not known, so compare the methods only within this table.
- With both methods, some large crates of density 0.9 lie deeper than `liquid-dynamics` allows. The game has no such crates today.

**Second round:** on the same day the boss approved finding and reducing the slowest ticks, and cheaper drawing of the liquid, again only in the separate copy (decision 79). On 25 December 2026 the boss added a trial in the same copy: calm liquid sleeps until something touches it, on or off the screen, also in parts of a pool (decision 80). The view never influences the simulation: liquid outside it is not drawn, but still calculated.

Both are measured, in the copy only. Finding and painting the liquid's pixels takes about a quarter of the time on the development computer, with the same pixels. With three ticks, the picture and the way to the screen, the full scene with 1,000 particles at zoom 2 and a still view took 36.4 ms at the median and 58.4 ms at most on a Smart Pro, and 11% of the units were over 38.4 ms. Sleep makes calm water cheap: three ticks of a calm pool take 1.8 instead of 9.4 ms with 1,000 particles. While the water moves, three ticks take 0.5 to 1.2 ms longer with it.

**Third round:** on 25 December 2026 the boss approved it on one condition, again only in a separate copy (decision 82). Each picture is drawn while the next ticks already run, and only the ground that was dug is drawn again. The condition was that tests started over USB on a connected Smart Pro give the same numbers as tests started from the card. **It is met only in part:** medians and pictures agree, but with 4 threads the slowest three ticks in a row are 12 to 15% longer over USB. The likely cause is the device's menu.

### Result of the third round, 26 December 2026

Measured over USB on a Smart Pro that was charging, with both parts together, sleeping liquid, 4 threads, 100 walkers and 30 crates in the full scene. A unit is three ticks, the picture, its colours and the way to the screen. **The 3.3 ms for the way to the screen are added by calculation.** Each value is the middle of three runs, in ms. The limit is 38.4 ms.

| Particles | Zoom | View | Median | Maximum | Units over the limit |
|---|---|---|---|---|---|
| 1,000 | 2 | Still | 26.1 | 37.8 | 0.0% |
| 1,000 | 2 | Scrolling | 26.9 | 38.1 | 0.0% |
| 1,000 | 1 | Still | 27.0 | 40.4 | 0.3% |
| 1,000 | 1 | Scrolling | 30.6 | 42.3 | 1.0% |
| 2,500 | 2 | Still | 38.2 | 51.4 | 46.8% |

- **26 pictures per second do not hold at all times yet.** With 1,000 particles, 99.6% of all units of the full scene hold. The worst unit at zoom 2 in any run took 41.3 ms. Digging large holes at zoom 1 while the view scrolls is over in 8.3% of the units.
- **2,500 particles do not hold.** Three ticks alone take 37 ms.
- **The level is seen one picture later,** at 26 pictures per second 38.4 ms. An action still takes effect in the next tick. Nobody has judged how that feels in play.
- The pictures and the states of the simulation stay the same as without this round.
- With the new liquid, five known tests fail in the copy, among them the recorded solution of the practice level.

**Not proven:** a run from the card with every picture really shown, the real game on the device, and play on battery. There was no independent review.

**Still open for the later Smart Pro change:** whether the game takes over anything from the experiment, fewer or larger drops, fewer small steps for the liquid, a liquid on a grid, moving drawing to the graphics chip, and separate levels for the Smart Pro.

## Try a pak without the device

```sh
tools/trimui-sim/sim.py <folder with Tools in it>
```

This opens a window with a simulated Smart Pro: its screen, its buttons and the log of the pak. The arrow keys are the D-pad, A, B, X and Y are themselves, Enter is Start, Space is Select, M is Menu, and a gamepad works too. Closing the window ends everything. `--damage <file>` and `--remove <file>` show what happens with a bad copy. The boss asked for it on 25 December 2026.

**It says nothing about speed, heat or battery**, and it cannot run programs that need the device's own libraries. `tools/trimui-sim/README.md` has all keys and options, and the rest of what it cannot show.

**The speed test of the published release, until the next one:** its line and bar do not move, and its last page closes at once. Its measurements and its result file are not affected.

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
