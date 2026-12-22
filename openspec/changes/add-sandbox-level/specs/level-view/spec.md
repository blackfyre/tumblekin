# Spec Delta

## Purpose

Defines how the player sees a level that is larger than the screen, and how the game shows a theme without letting it affect play.

## ADDED Requirements

### Requirement: Scrolling camera
The camera SHALL scroll in both directions, by keyboard and by resting the pointer within 8 art pixels of an edge of the view. It SHALL move by whole art pixels and SHALL NOT show anything outside the level. Every part of the level SHALL be reachable.

#### Scenario: Edge of the level
- **WHEN** the camera is at the right edge of the level and the player scrolls right
- **THEN** the camera does not move

#### Scenario: Keyboard only
- **WHEN** the player uses only the keyboard
- **THEN** the camera can reach all four corners of the level

### Requirement: Controls stay in view
The tool strip, the counts and messages SHALL keep their place on the screen while the camera moves.

#### Scenario: Scroll across the level
- **WHEN** the camera moves from one corner of the level to the opposite corner
- **THEN** no part of the tool strip moves

### Requirement: Camera does not affect the simulation
The simulation SHALL NOT read the camera. An action SHALL store a position in the level, not on the screen.

#### Scenario: Same action, different camera
- **WHEN** the same actions at the same level positions are given with two different camera positions
- **THEN** the state hashes are equal at every tick

### Requirement: Theme art
The level SHALL be shown with the packed art of the Lantern Falls theme. When the packed files are missing or have an unsupported version, the game SHALL stop with a message that names the command that builds them.

#### Scenario: Library not built
- **WHEN** the game starts and the packed files do not exist
- **THEN** it exits with a message that names the build command, and shows no level
