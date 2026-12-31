# Spec Delta

## Purpose

Defines how a player controls the game with a gamepad, beside mouse and keyboard.

## ADDED Requirements

### Requirement: Playable with a gamepad alone
Every command SHALL have a gamepad control. Mouse, keyboard and gamepad SHALL work side by side, without a setting to choose between them. No command SHALL need a stick to be pressed in.

#### Scenario: Gamepad only
- **WHEN** the player uses only a gamepad
- **THEN** they can choose a walker, assign each skill, use each tool, scroll to every part of the level, pause, start again, save and open a replay, read the help and quit

#### Scenario: Change of device
- **WHEN** the player selects a tool with the gamepad and then clicks in the level with the mouse
- **THEN** the tool is used at the place of the click

#### Scenario: Basket of the catapult
- **WHEN** no skill or tool is chosen, the aim is on the basket of the resting catapult and the player presses the button for use
- **THEN** the basket opens, and closes when the button is pressed again

### Requirement: Sticks
One stick SHALL move the aim and the other SHALL scroll. Speed SHALL grow with the deflection of the stick. A deflection of less than 0.2 SHALL do nothing.

#### Scenario: Half and full deflection
- **WHEN** the aim stick is held at 0.6 and then at 1.0 for one second each
- **THEN** the aim moves in both seconds, and further in the second one

#### Scenario: Stick at rest
- **WHEN** a stick reports 0.15 for 10 seconds
- **THEN** neither the aim nor the view moves

### Requirement: Deliberate commands
Starting again, opening a replay, and quitting SHALL each need two buttons held together. The button that opens the help SHALL do so only when it is released without another button having been pressed.

#### Scenario: One button of a pair
- **WHEN** the player presses only one of the two buttons for starting again
- **THEN** the level does not start again

#### Scenario: Pair with the help button
- **WHEN** the player holds the help button, presses a second button and releases both
- **THEN** only the command of the pair happens, and the help does not open

### Requirement: Texts follow the device
The help page and every message that names a control SHALL name the control of the device that gave the last input. Buttons of a gamepad SHALL be named by their place or by a name that all makers share, not by a letter.

#### Scenario: Help with a gamepad
- **WHEN** the player opens the help with a gamepad
- **THEN** the page lists the gamepad's control for every command, and is shown complete at 1920 × 1080 and 3440 × 1440

#### Scenario: Back to the keyboard
- **WHEN** the player then presses a key
- **THEN** the page lists the keys

### Requirement: Gamepads come and go
A gamepad SHALL work when it is connected while the game runs. When the gamepad that gave the last input is disconnected, the game SHALL pause, say so, and release everything that the gamepad held.

#### Scenario: Disconnected while pouring
- **WHEN** the gamepad is disconnected while its button for water is held
- **THEN** the game pauses with a message, and no more water is poured after the game goes on

#### Scenario: Another gamepad
- **WHEN** a gamepad that did not give the last input is disconnected
- **THEN** the game goes on

### Requirement: The device does not matter to the simulation
A command SHALL have the same effect on the simulation whichever device gave it. A replay SHALL NOT record the device.

#### Scenario: Same actions from another device
- **WHEN** the same actions are given at the same ticks once by keyboard and once by gamepad
- **THEN** the state hashes are equal at every tick
