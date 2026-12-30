# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
