# Spec Delta

## MODIFIED Requirements

### Requirement: Theme art
The level SHALL be shown with the packed art of one theme and of the one walker set that is marked as used by the game, the wind-up Shibas. The theme SHALL be Lantern Falls, unless the start option `--theme` names another. An unknown name SHALL be refused with a message that lists the known ones. When the packed files are missing or have an unsupported version, the game SHALL show the problem page of `game-status` and no level.

#### Scenario: Library not built
- **WHEN** the game starts and the packed files do not exist
- **THEN** it shows the problem page and no level, and the terminal names the build command

#### Scenario: Another walker set
- **WHEN** the same inputs run with another walker set
- **THEN** the state hashes are equal at every tick and only the walkers look different

#### Scenario: Another theme
- **WHEN** the game is started with `--theme copper-coast`, and in another run without it, and both get the same inputs
- **THEN** the first shows Copper Coast and the second Lantern Falls, and the state hashes are equal at every tick

#### Scenario: Theme without music
- **WHEN** the game is started with a theme that has no music
- **THEN** the level starts, effects can be heard, and no error is shown
