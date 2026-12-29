# Proposal

## Why

On 23 December 2026 the boss asked for the game to be playable with gamepads as well as with keyboard and mouse. The game also has to run on the TrimUI Smart Pro, which has buttons and sticks only. One layout that works on both lets the boss try it on the desktop before any port exists.

**Depends on** `add-sandbox-level`, which must be complete first. It does not reopen that change. It is built after `add-skills-and-supply` and `add-necromancer-mode`, and its layout is designed for both modes at once (decision 96 in `docs/game-brief.md`).

**Status:** approved by the boss on 23 December 2026.

## What Changes

- Every command of the game gets a gamepad control, so that the practice level can be played without mouse and keyboard.
- One stick moves the aim and the other scrolls, faster the further the stick is pushed.
- Buttons step through the tools and through the Shibas.
- The help page and the short messages name the controls of the device that the player used last.
- The game pauses when the gamepad in use is disconnected.

Out of scope: changing the layout in the game, rumble, motion sensors, touch input, several players, a new or larger tool strip, a zoom for small screens, and anything that runs on the TrimUI Smart Pro itself. The last two belong to the feasibility test on that device.

## Capabilities

### New Capabilities

- `gamepad-controls`: what a gamepad can do in the game, how sticks and buttons behave, and what happens when a gamepad comes or goes.

### Modified Capabilities

None. The rules of `add-sandbox-level` for mouse and keyboard stay as they are.

## Impact

- `crates/game`: a module that turns the state of a gamepad into the commands that keys already give, variable speed for aim and scrolling, and texts for each device. `crates/sim`, the level and the replay format do not change.
- Dependencies: Bevy's own feature `bevy_gilrs`, which brings in `gilrs`. On Linux it needs the system library `libudev` to build and to run.
- `docs/dependency-inventory.md` and `README.md`.
