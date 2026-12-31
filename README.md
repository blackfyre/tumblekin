# Tumblekin: Back by Morning

A 2D puzzle game in Rust. A crowd of wind-up Shibas walks on its own, and you give them skills to bring them home: through ground that you can dig away, past a catapult that throws whatever stands on it, and over water that flows, pushes and floats.

![The practice level at dusk: Shibas come out of a small hanging house and drop past a ledge, with a great tree, a catapult, a pool, and behind them a lake with a clock tower and lit houses on a cliff](docs/screenshots/lantern-falls-dusk.png)

**Status:** in development. A practice level and two small trial levels, for swimming and for landing softly, are playable. They have no goal to win yet, and there are no story levels and no finished release.

## What is in it

- **Walkers with a mind of their own.** Up to 100 Shibas walk, turn at walls, fall, float and get thrown. A hard impact stops a Shiba for good, so a deep drop needs a bridge or another way.
- **Five skills:** dig, build a bridge, block the way, swim, and land softly after a long fall. A Shiba that cannot swim tires in deep water.
- **Real physics.** Crates fall, stack and float. The catapult is a mechanism, not an animation.
- **Water made of up to 5,000 particles** that flows out when you break its bank.
- **Exact replays.** The same input gives the same result, tick by tick, in the same build.
- **Pixel art with colour cycling.** Water, lights and the exit move because the palette's colours rotate.

| The catapult throws a group | The same level by moonlight |
|---|---|
| ![Shibas in the bucket of the catapult as its arm swings up](docs/screenshots/catapult.png) | ![The level in cool colours, with the dig skill chosen on the tool strip of paper tags, wooden blocks and brass plates](docs/screenshots/moonlight.png) |

The pictures are drawn by the game itself, without a window.

## Play it

You need Linux with a Wayland desktop, a graphics driver that Bevy supports, the ALSA library with its development files (`alsa-lib-devel` on Fedora, `libasound2-dev` on Ubuntu), and [rustup](https://rustup.rs). The game is developed and tested on one Fedora machine only. Rustup installs the right Rust version by itself, because the repository names it.

```sh
git clone https://github.com/blackfyre/tumblekin.git
cd tumblekin
# Pack the art and the sound. Needed once, and again after a change in assets/
cargo run --locked --release --manifest-path tools/assets/Cargo.toml -- build
# Start the game
cargo run --locked --release -p game
```

If Cargo reports the wrong Rust version, another tool has set `RUSTUP_TOOLCHAIN`. Unset it.

The game opens in full screen. It says what it is loading and for how long, which can be over in a blink, and then shows its menu. Enter starts the practice level, "Levels" also has "Trial: Swim", "Trial: Soft landing" and "Trial: Tunnel", and Esc or the button with three bars opens the menu again. The menu has the levels, the options, the controls and the replays, and works by mouse alone and by keyboard alone.

If a file of the art or the sound is missing or damaged, the window says "The game cannot start" and names the file. With a download, unpack all of it again into a new folder. In the repository, pack the art again with the first `cargo run` command above. The terminal shows that command too. Without a graphics driver or a Wayland desktop no window can open, and the reason is only in the terminal.

"Running slow" on the tool strip means that the computer cannot keep up, so time in the level passes more slowly. The result stays the same. Without a sound device the game says so once, and on the options page.

| Start option | What it does |
|---|---|
| `--level sandbox`, `--level trial-swim`, `--level trial-soft-landing`, `--level trial-tunnel`, or a replay file | Opens the practice level, a trial level for one skill, or the replay at once, without the menu. An unknown name lists the known ones |
| `--window`, `--mute`, `--still` | Start in a window, with the sound off, or with the moving colours still. They win over saved settings and are not saved |

Press F1 for all keys. What you change in the options is saved in `tumblekin/settings.json` in your configuration folder, `~/.config` unless `XDG_CONFIG_HOME` names another. Delete the file to get the defaults back. Replays are saved in `tumblekin/replays` in your user data folder, which `XDG_DATA_HOME` can change. A replay from another build is refused, so an update makes saved replays unusable.

| Key | What it does |
|---|---|
| 1, 2, 3 | Dig, bridge, block |
| 4 | Let a Shiba in |
| 5, 6, 7, 8 | Crate, water, remove ground, fire the catapult |
| 9 | Swim. A Shiba keeps it, and you can give it in any state, also afloat |
| 0 | Soft landing. A Shiba keeps it, and in a long fall it sinks below its scarf. You can give it while it falls |
| G | Tunnel. The Shiba walks up to the ground ahead and digs a level way through it with its paws |
| X, twice | Clear all: every Shiba that is left winds down after 3 seconds. X again calls it off |
| Click | Use the skill or the tool. The large number on its button says how often it can still be used, the small sign at its left is the key |
| W A S D, Tab, Enter | Aim, choose a Shiba and use the tool without a mouse |
| Arrows | Scroll |
| Space, N, R | Pause, one tick while paused, start again |
| F5, F9 | Save a replay, play the newest one |
| Esc | Stop the replay, or put the tool away, or open the menu |
| C | Dusk or moonlight |
| M | Moving colours on or off |
| V | Sound on or off |
| B | Music off, or on again. Effects stay |
| F11, Ctrl+Q | Window or full screen, quit |
| F1 | All keys |

Ready-made builds of the newest code for Linux and Windows, without support: [releases](https://github.com/blackfyre/tumblekin/releases), [how to use them](docs/builds.md). The Windows one has not been tried on a real Windows yet.

## Plans

1. More skills.
2. A second mode for the practice level, in which a lost Shiba leaves something that can still help the others: [the approved plan](openspec/changes/add-necromancer-mode/proposal.md) for the necromancer mode.
3. Gamepads beside keyboard and mouse, for both modes: [the proposal](openspec/changes/add-gamepad-controls/proposal.md).
4. Find out whether the game can run on the TrimUI Smart Pro handheld, as a NextUI pak.
5. Show the story. The toymaker has gone out for the night, and the Shibas follow the trail.

## Find your way around

| Path | Contents |
|---|---|
| `crates/sim` | The rules and the physics. Knows nothing about windows or drawing |
| `crates/game` | Window, drawing, input and files, with Bevy |
| `assets/`, `tools/assets/` | The art as indexed PNG files, and the tool that packs and checks it |
| `tools/stress/` | A stress test for the TrimUI Smart Pro: see `docs/builds.md` |
| `tools/trimui-sim/` | A simulated TrimUI Smart Pro, to try a pak without the device: see `tools/trimui-sim/README.md` |
| `openspec/` | What the game is specified to do, and the planned changes |
| `docs/game-brief.md` | What the game is, and who decided what |
| `docs/story/` | The worlds and their story |
| `docs/technical-comparison.md`, `docs/physics-spike/` | Why these technologies, with measurements |

`AGENTS.md` has the rules for working on the code, and the checks to run.

## How it is made

AI agents write most of the code, the art and the documents. A person directs the work and decides what the game is. The record of each asset says how it was made: `docs/assets.md`.

## Name and inspiration

The game is inspired by *Lemmings 2: The Tribes*. It is not connected with that game or its owners, and uses none of its art, levels or code. It is also not connected with the tabletop game *Tumblekin* by AI_Error_404.

## Licence

[MIT](LICENSE), for code, art and documents. Files under `.claude/` and the palette code are adapted from other MIT projects: see `.claude/THIRD-PARTY.md` and `tools/assets/palette/THIRD-PARTY.md`. The letters that the tests for the handheld show stay under the licence of their font: see `packaging/trimui/LETTERS-LICENCE.txt`.
