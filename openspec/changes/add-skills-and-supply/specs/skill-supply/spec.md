# Spec Delta

## Purpose

Defines how many uses of each skill and tool a level offers, so that a puzzle can ask the player to choose.

## ADDED Requirements

### Requirement: Supply of a level
A level SHALL state for each skill and each tool that it is not offered, offered without a limit, or offered with a number from 1 to 99. A main level SHALL offer at most eight kinds of skills, each with a number, and SHALL offer Spawn, Crate, Pour, Remove and Fire only where it says so. Clear all SHALL always be offered, without a number. What is left SHALL be part of the simulation's state, and a reset SHALL restore it.

#### Scenario: Not offered
- **WHEN** a level does not offer Dig, and the player presses its key
- **THEN** no skill is selected, the game says that this level does not offer it, and the strip has no button for it

#### Scenario: Reset
- **WHEN** the player uses three skills and resets the level
- **THEN** every number is back at its start, and the state hash equals that of a newly started level

#### Scenario: Playback
- **WHEN** a session in which a supply runs out is recorded and played back
- **THEN** the state hashes are equal at every tick

### Requirement: What uses one up
Only an action that the simulation accepts SHALL use one up. Ending a block or a gathering SHALL neither use nor return one. A skill that is replaced, interrupted or lost with its walker SHALL NOT be returned. At 0 the action SHALL be refused.

#### Scenario: Refused
- **WHEN** a skill with 3 left is given to a walker that cannot accept it
- **THEN** 3 are left

#### Scenario: Two orders for the last one
- **WHEN** 1 is left and the player gives the skill to two walkers while the game is paused
- **THEN** the first gets it on the next tick, the second is refused, and 0 are left

#### Scenario: End a block at 0
- **WHEN** no Block is left and the player uses Block on a blocking walker
- **THEN** the blocking ends and 0 are left

### Requirement: Numbers can be seen
The button of everything that is offered with a number SHALL show how many are left, in its lower right corner. This number SHALL be larger and bolder than the key in the lower left corner. At 0 it SHALL also look unavailable, in a way that does not depend on colour. A refusal because none is left SHALL say so in words.

#### Scenario: Last one used
- **WHEN** the last Swim is accepted
- **THEN** its button shows 0 and looks unavailable in a greyscale picture

#### Scenario: Two digits
- **WHEN** a skill has 99 left
- **THEN** both digits can be read at 3440 × 1440 and 1920 × 1080, and neither they nor the key cover the icon

#### Scenario: Number and key
- **WHEN** a skill with the key 2 has 2 left, and another one with the key 3 has 0 left
- **THEN** the number and the key differ in size and in thickness of line, at dusk, by moonlight and in grey
