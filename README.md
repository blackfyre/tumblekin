# Tumblekin: Back by Morning

A 2D puzzle game in Rust. A crowd of wind-up Shibas walks on its own, and you give them skills to bring them home: through ground that you can dig away, past a catapult that throws whatever stands on it, and over water that flows, pushes and floats.

![The practice level at dusk: Shibas climb out of a tree house and walk towards a catapult, with a pool, a waterfall and mountains behind](docs/screenshots/lantern-falls-dusk.png)

**Status:** in development. One practice level is playable. It has no goal to win yet, and there are no story levels, no sound and no finished release.

## What is in it

- **Walkers with a mind of their own.** Up to 100 Shibas walk, turn at walls, fall, float and get thrown. A hard impact stops a Shiba for good, so a deep drop needs a bridge or another way.
- **Three skills:** dig, build a bridge, and block the way.
- **Real physics.** Crates fall, stack and float. The catapult is a mechanism, not an animation.
- **Water made of up to 5,000 particles** that flows out when you break its bank.
- **Exact replays.** The same input gives the same result, tick by tick, in the same build.
- **Pixel art with colour cycling.** Water, lights and the exit move because the palette's colours rotate.

| The catapult throws a group | The same level by moonlight |
|---|---|
| ![Shibas in the bucket of the catapult as its arm swings up](docs/screenshots/catapult.png) | ![The level in cool colours, with one Shiba marked for the dig skill](docs/screenshots/moonlight.png) |

The pictures are drawn by the game itself, without a window.

## Play it

You need Linux with a Wayland desktop, a graphics driver that Bevy supports, and [rustup](https://rustup.rs). The game is developed and tested on one Fedora machine only. Rustup installs the right Rust version by itself, because the repository names it.

```sh
git clone https://github.com/blackfyre/tumblekin.git
cd tumblekin
# Pack the art. Needed once, and again after a change in assets/
cargo run --locked --release --manifest-path tools/assets/Cargo.toml -- build
# Start the game
cargo run --locked --release -p game
```

If Cargo reports the wrong Rust version, another tool has set `RUSTUP_TOOLCHAIN`. Unset it.

The game opens in full screen. Press F1 for all keys.

| Key | What it does |
|---|---|
| 1, 2, 3 | Dig, bridge, block |
| 4 | Let a Shiba in |
| 5, 6, 7, 8 | Crate, water, remove ground, fire the catapult |
| Click | Use the skill or the tool |
| W A S D, Tab, Enter | Aim, choose a Shiba and use the tool without a mouse |
| Arrows | Scroll |
| Space, N, R | Pause, one tick while paused, start again |
| F5, F9 | Save a replay, play the newest one |
| C | Dusk or moonlight |
| F11, Ctrl+Q | Window or full screen, quit |

Ready-made builds of the newest code for Linux and Windows, without support: [releases](https://github.com/blackfyre/tumblekin/releases), [how to use them](docs/builds.md). The Windows one has not been tried on a real Windows yet.

## Plans

1. Finish the practice level.
2. More tools, sound, and a round of art for the landscape and the tool strip.
3. Gamepads beside keyboard and mouse: [the proposal](openspec/changes/add-gamepad-controls/proposal.md).
4. Find out whether the game can run on the TrimUI Smart Pro handheld, as a NextUI pak.
5. Show the story. The toymaker has gone out for the night, and the Shibas follow the trail.

## Find your way around

| Path | Contents |
|---|---|
| `crates/sim` | The rules and the physics. Knows nothing about windows or drawing |
| `crates/game` | Window, drawing, input and files, with Bevy |
| `assets/`, `tools/assets/` | The art as indexed PNG files, and the tool that packs and checks it |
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

[MIT](LICENSE), for code, art and documents. Files under `.claude/` and the palette code are adapted from other MIT projects: see `.claude/THIRD-PARTY.md` and `tools/assets/palette/THIRD-PARTY.md`.
