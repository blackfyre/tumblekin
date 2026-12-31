# Design

## Context

`crates/game` already separates what a key means from the key itself: a table maps keys to `Command`, and `Held` carries directions and the held use button (`crates/game/src/shell.rs`, `crates/game/src/play.rs`). The keyboard moves an aim that works without a mouse. A gamepad is therefore a third source of the same commands.

## Goals / Non-Goals

**Goals:** play the whole practice level with a gamepad; use a layout that also fits the TrimUI Smart Pro; keep mouse and keyboard exactly as they are.

**Non-Goals:** a layout that the player can change, rumble, a port, and a different tool strip.

## Decisions

### Layout

Buttons are named by their place, because their letters differ between makers. The boss approved this layout on 23 December 2026, and judges it again by playing.

| Control | Command |
|---|---|
| Left stick | Move the aim |
| Right stick | Scroll |
| Bottom button | Use the skill or the tool. Hold to go on with water and removing ground. With nothing chosen, open or close the basket of the catapult under the aim, as Enter does |
| Right button | Close the help, stop a replay, or put the tool away |
| Left button | Let a Shiba in |
| Top button | Fire the catapult |
| Left and right shoulder | Previous and next skill or tool, in the order of the strip. Hold to step on. See "Stepping" |
| Left and right trigger | Previous and next Shiba |
| Start | Pause, or go on |
| Select, pressed alone | Help |
| D-pad right | One tick while paused |
| D-pad up | Crate, and again to change between light and heavy |
| D-pad down | Dusk or moonlight |
| D-pad left | Moving colours on or off |
| Select held + Start | Start again |
| Select held + left or right shoulder | Save a replay, play the newest one |
| Select held + top button | Window or full screen |
| Select held + right button | Quit |
| Select held + left button | Clear all. It needs a second use within 3 seconds, as with every device |

Commands that throw away the running session or leave the game need two buttons, so that a slip of the thumb does not cause them. No command needs a stick to be pressed in, so the layout also works on a device whose sticks cannot be pressed. The buttons that the TrimUI Smart Pro really reports are not checked yet. That belongs to the feasibility test.

Select acts when it is released, and only if no other button was pressed meanwhile. Otherwise each combination would also open the help.

### Stepping

Taken over from `add-skills-and-supply` on 31 December 2026, which the boss approved with these rules. With ten skills there are 13 steps, because Spawn, Fire and Clear all have buttons of their own. Going round at both ends keeps every one within 6 presses.

What a level does not offer, or has used up, is left out. With eight skills and no tools, 4 presses are enough. Ending a block or a gathering uses none up, so a skill at 0 stays in the steps while a walker does it.

A held shoulder button steps on 6 times per second after 0.4 seconds. Both numbers are guesses and are tuned on a real gamepad.

### The mapping does not know Bevy

A module of its own takes a plain description of a gamepad (sticks, triggers, buttons) and gives commands and directions. `shell.rs` fills that description from Bevy. Tests need no device, and a later shell without Bevy can use the same mapping. Reading Bevy's types directly in the mapping was rejected, because the display found on the TrimUI Smart Pro probably rules Bevy out there.

### Variable speed

`Held::scroll` and `Held::aim` become fractions from -1 to 1 instead of -1, 0 or 1. Keys keep giving full steps, so their speed does not change. A stick at full deflection moves the aim at the fast speed that Shift gives.

The dead zone is round, 0.2 of the way, and speed starts from zero at its edge. A trigger counts as pressed above 0.5 and as released below 0.4. These numbers are proposals to be tuned on a real gamepad.

### Device used last

The game remembers whether the last input came from the mouse, the keyboard or a gamepad. Only texts and the pointer depend on it. A stick inside its dead zone is no input, so a worn stick does not change the texts.

### Dependency

Bevy's feature `bevy_gilrs` is preferred to a second gamepad library, because Bevy already wraps it and the version comes with the pinned Bevy. It is justified under ADR 0044 (Accepted): reading gamepads and their button maps needs deep knowledge of many devices. The lockfile and the 7-day release age follow ADR 0061 (Proposed, adopted here as a project choice).

### Note: the menu

`add-game-menu` is built before this change (decision 65). Whoever carries this change adds the following to its specification before building:

- **On a page of the menu:** D-pad or left stick moves and changes values, the bottom button chooses, the right button goes back. Triggers, shoulders and the other buttons do nothing.
- **In the level:** the right button is Escape. It opens the menu when nothing is left to close, stop or put away.
- **"Deliberate commands":** starting again, opening a replay and quitting need no pair of buttons in the menu, because opening the menu is already the first step.
- **Sound:** V and B have no button. The options page covers both.
- **Texts:** the menu names no keys of the keyboard while a gamepad gave the last input.

### Note: the skills and the second mode

`add-skills-and-supply` and `add-necromancer-mode` are built before this change (decision 96). The layout above was approved for the first mode with seven tools. Whoever carries this change designs it for both modes at once, and takes in these points from the two changes:

- **Skills:** done on 31 December 2026. The layout has Clear all, and stepping has a section here and a requirement in the specification. The strip has 13 steps only when all ten skills are built.
- **Second mode:** the shoulder buttons step through the skills of the active side and the tools, in the order of the strip. D-pad down changes sides, in place of dusk or moonlight.
- **Open:** F2 starts the practice level in the other mode, and the layout has no control for it. The specification asks for one for every command.

### Note: the catapult's basket

From `rebuild-catapult`, answered on 31 December 2026. With no skill or tool chosen, Use on the basket opens or closes it. The bottom button gives the same command as Enter, so it needs no button of its own. The hint about the basket names the control of the device that gave the last input, as "Texts follow the device" asks.

### Note: the new strip

Round 2 of `repaint-quiet-valley` replaces the tool strip for which the layout above was approved. Before this change starts, whoever carries it compares the layout with the new strip, in both modes: whether every control of the strip can be reached, whether stepping follows its order, and whether what it shows and names fits a gamepad. A difference that changes the approved layout goes to the boss.

## Risks / Trade-offs

- **Many commands, few buttons.** Four pairs with Select have to be learnt. The help page shows them, and none is needed in the middle of play.
- **Aiming with a stick is slower than with a mouse.** Stepping through the Shibas and pausing make up for it. The boss judges this by playing.
- **Gamepads differ.** An unknown device can report its buttons in the wrong place. The task list names the gamepad that was tested.
- **`libudev` becomes a system requirement.** It was found on the boss's machine, and the README must name it.
