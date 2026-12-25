# Spec Delta

## MODIFIED Requirements

### Requirement: Theme art
The level SHALL be shown with the packed art of the Lantern Falls theme and of the one walker set that is marked as used by the game, the wind-up Shibas. When the packed files are missing or have an unsupported version, the game SHALL show the problem page of `game-status` and no level.

#### Scenario: Library not built
- **WHEN** the game starts and the packed files do not exist
- **THEN** it shows the problem page and no level, and the terminal names the build command

#### Scenario: Another walker set
- **WHEN** the same inputs run with another walker set
- **THEN** the state hashes are equal at every tick and only the walkers look different
