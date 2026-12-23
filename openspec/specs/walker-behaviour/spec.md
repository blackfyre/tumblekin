# walker-behaviour Specification

## Purpose

Defines how walkers move without player control, what kills them and how they are rescued, so that the player can predict the crowd.

## Requirements

### Requirement: Autonomous walking
A walker on the ground SHALL walk in the direction it faces, climb steps of up to 4 cells, and turn round at a higher obstacle.

#### Scenario: Low step
- **WHEN** a walker reaches a step 4 cells high
- **THEN** it walks up the step and continues in the same direction

#### Scenario: Wall
- **WHEN** a walker reaches an obstacle 5 cells high
- **THEN** it turns round and walks the other way

#### Scenario: Edge
- **WHEN** a walker walks off an edge
- **THEN** it falls, and continues in the same direction after a landing that it survives

### Requirement: Impact death
A walker SHALL die when it hits something solid at more than 207 cells per second, measured towards the surface, and SHALL survive a softer impact. Only the impact counts, not the height of the fall or how the walker came to move.

#### Scenario: Survivable landing
- **WHEN** a walker lands at 200 cells per second
- **THEN** it survives

#### Scenario: Deadly landing
- **WHEN** a walker lands at 215 cells per second
- **THEN** it dies and is counted as lost

### Requirement: Drowning
A walker SHALL die when its head has been under liquid for 300 consecutive ticks. The count SHALL restart when its head has open air over it. A crate on the head SHALL NOT count as air, nor a gap in moving liquid that is no larger than the liquid over it, up to 12 cells of open space above the head. Liquid behind ground SHALL NOT count. While liquid is directly over its head, a walker that liquid carries SHALL paddle upwards at 20 cells per second.

#### Scenario: Submerged too long
- **WHEN** a walker's head stays under liquid for 300 consecutive ticks
- **THEN** it dies and is counted as lost

#### Scenario: Comes up for air
- **WHEN** a walker's head comes above the liquid after 299 ticks and goes under again
- **THEN** it survives for at least another 299 ticks under liquid

#### Scenario: Buried under crates
- **WHEN** crates hold a walker down at the bottom of a flooded shaft, and one of them lies on its head
- **THEN** it dies as if only liquid were over its head

#### Scenario: Air beside liquid
- **WHEN** a walker stands for more than 300 ticks in a tunnel below a pool, beside a thin wall with liquid behind it, or in a thin stream that falls on it
- **THEN** it does not drown

#### Scenario: Paddles up
- **WHEN** a walker plunges into a pool at 300 cells per second, or liquid 80 cells deep covers it on the floor
- **THEN** its head comes above the liquid and it survives

#### Scenario: Held under a ceiling
- **WHEN** a walker is held against a ceiling with liquid round its head for 300 consecutive ticks
- **THEN** it dies and is counted as lost

### Requirement: Liquid carries walkers
Liquid 8 cells deep SHALL turn a walker on the ground into a physics body that the liquid can push and lift. In shallower liquid the walker SHALL keep walking.

#### Scenario: Swept away
- **WHEN** a dam breaks and the liquid reaches a depth of 8 cells at a walker
- **THEN** the walker is moved by the current instead of walking

#### Scenario: Shallow water
- **WHEN** a walker walks through still liquid 6 cells deep
- **THEN** it keeps walking

### Requirement: Rescue
A walker that reaches the exit under its own control SHALL leave the level and be counted as rescued exactly once.

#### Scenario: Reaches the exit
- **WHEN** a walking walker touches the exit
- **THEN** it disappears from the level and the rescued count rises by one

#### Scenario: Count adds up
- **WHEN** the simulation is at the end of any tick
- **THEN** the number of walkers spawned equals the sum of those active, rescued and lost
