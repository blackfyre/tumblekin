# level-view Specification

## Purpose

Defines how the player sees a level that is larger than the screen, and how the game shows a theme without letting it affect play.

## Requirements

### Requirement: Scrolling camera
The camera SHALL scroll in both directions, by keyboard and by resting the pointer within 8 art pixels of an edge of the view. It SHALL move by whole art pixels and SHALL NOT show anything outside the level. Every part of the level SHALL be reachable.

#### Scenario: Edge of the level
- **WHEN** the camera is at the right edge of the level and the player scrolls right
- **THEN** the camera does not move

#### Scenario: Keyboard only
- **WHEN** the player uses only the keyboard
- **THEN** the camera can reach all four corners of the level

### Requirement: Controls stay in view
The tool strip, the counts and messages SHALL keep their place on the screen while the camera moves. Every control, count and message SHALL be shown completely at every window size of at least 1,280 × 400 screen pixels. Where one row is too narrow, the message SHALL get a row of its own, and the controls SHALL take as many more as they need.

#### Scenario: Scroll across the level
- **WHEN** the camera moves from one corner of the level to the opposite corner
- **THEN** no part of the tool strip moves

#### Scenario: Smaller screen
- **WHEN** a tool is refused at 3440 × 1440, 1920 × 1080, or in a window of 1720 × 1440 or 1280 × 400
- **THEN** the whole reason, all three counts and all controls can be read in the picture

### Requirement: Camera does not affect the simulation
The simulation SHALL NOT read the camera. An action SHALL store a position in the level, not on the screen.

#### Scenario: Same action, different camera
- **WHEN** the same actions at the same level positions are given with two different camera positions
- **THEN** the state hashes are equal at every tick

### Requirement: Theme art
The level SHALL be shown with the packed art of the Lantern Falls theme and of the one walker set that is marked as used by the game, the wind-up Shibas. When the packed files are missing or have an unsupported version, the game SHALL stop with a message that names the command that builds them.

#### Scenario: Library not built
- **WHEN** the game starts and the packed files do not exist
- **THEN** it exits with a message that names the build command, and shows no level

#### Scenario: Another walker set
- **WHEN** the same inputs run with another walker set
- **THEN** the state hashes are equal at every tick and only the walkers look different

### Requirement: Catapult shows its state
The game SHALL give the art two values from 0 to 1 that the simulation owns: the catapult's tension and the share of its full angle by which the arm is raised. The player SHALL be able to tell from the picture, also without colour, whether the catapult is at rest, being wound, loaded or released, whether its bucket is open, and whether it is ready to fire.

#### Scenario: Fire
- **WHEN** a fully wound catapult is fired
- **THEN** the arm rises with the simulated angle and bounces off the crossbar, the tension falls to 0, and the lamps, latch and winch show it

#### Scenario: Ready in grey
- **WHEN** the catapult is shown in greyscale, half wound and in another picture ready to fire
- **THEN** the player can tell which one is ready

#### Scenario: Open in grey
- **WHEN** the catapult is shown in greyscale with a closed bucket and in another picture with an open one
- **THEN** the outer side stands in the first and lies on the bank in the second

### Requirement: Scenery goes with its ground
Scenery SHALL NOT hang in the air after digging. The ground that carries a piece is, for each column of its base, the first ground cell at or up to 4 cells below the base when the level starts. When more than half of these cells are gone, the piece SHALL disappear in the next picture and stay away until the level is reset. It SHALL NOT fall or move. A piece without such ground, such as a hanging lantern or a boat afloat, stays. The hatch, the exit and the catapult are not scenery.

#### Scenario: Lantern post undermined
- **WHEN** digging removes more than half of the ground cells that carry a lantern post
- **THEN** the post is not in the next picture, the state hashes equal those of a run without scenery, and the post is back after a reset

#### Scenario: Ground partly dug
- **WHEN** exactly half of the ground cells that carry a cottage are gone
- **THEN** the whole cottage is still shown at its place

### Requirement: Lost walker leaves the view
The simulation SHALL remove a lost walker at once and count it as lost. Only its picture SHALL stay, at the place of the loss, until the last frame ends: 75 ticks for `walker.impact` after a hard landing and 75 ticks for `walker.lost-in-water`. The game SHALL then fade the picture out and take it away. The picture SHALL NOT affect the simulation.

#### Scenario: Picture of a loss ends
- **WHEN** a walker is lost in a hard landing or in liquid
- **THEN** the lost count rises at that tick, its picture is shown for 75 ticks and then fades, and afterwards nothing of that walker is in the view

### Requirement: Word for the lost count
The tool strip SHALL show the word "Stopped" beside the moon, on the plate of the lost count and above its number. It SHALL use the shared typeface at its own size, 10 art pixels for each line, with at least 4.5:1 contrast against the plate. The word SHALL NOT touch the moon, the number or the frame of the plate. The plates and controls SHALL keep their size and place. The rule for the count does not change.

#### Scenario: Readable at real size
- **WHEN** the strip is shown at 3440 × 1440 in each colourway, with each art pixel as 2 × 2 screen pixels and a count of 100
- **THEN** the word is complete and no pixel of it is covered

#### Scenario: A walker is lost
- **WHEN** a walker is lost
- **THEN** the number under "Stopped" rises by one, and no other word is shown for this count

### Requirement: Opening the bucket by hand
When no skill, tool or walker is chosen, a click on the bucket, or Enter with the aim on it, SHALL open or close it, also when a walker is under the pointer. When a skill or tool is chosen, using it SHALL NOT open or close the bucket. This SHALL need no key and no control of its own.

#### Scenario: Click and Enter
- **WHEN** the player clicks on the full bucket without a tool, and in another session moves the aim there by keys and presses Enter
- **THEN** the bucket opens in the next tick, and the same again closes it

#### Scenario: Skill for a walker in the bucket
- **WHEN** Block is chosen and the player clicks on a walker in the bucket
- **THEN** the walker blocks and the bucket stays closed

#### Scenario: Tool chosen, nobody there
- **WHEN** Block is chosen and the player clicks on the empty bucket
- **THEN** the bucket stays closed, and the message says how to open it

#### Scenario: Fire at an open bucket
- **WHEN** the bucket is open and the catapult is wound
- **THEN** the control for Fire is shown as available, and one press closes the bucket and shoots, without a message that asks to close it first

### Requirement: The player learns that the bucket opens
The game SHALL say once in a session, when a walker first stays in the bucket, that a click lets them out. While the player points at the bucket with nothing chosen, the message area SHALL say what a click does. The help page SHALL name it.

#### Scenario: First walker aboard
- **WHEN** a walker stays in the bucket for the first time in a session, and later others do
- **THEN** the message appears once, and is shown completely at every supported window size

#### Scenario: Pointing at it
- **WHEN** the player points at a closed and at an open bucket without a tool
- **THEN** the message area says that a click opens it, and that a click closes it
