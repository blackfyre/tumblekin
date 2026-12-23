# Spec Delta

## Purpose

Defines how walkers move without player control, what kills them and how they are rescued, so that the player can predict the crowd.

## ADDED Requirements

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
A walker SHALL die when it hits the ground at more than 250 cells per second, whether it fell or was thrown, and SHALL survive a slower landing.

#### Scenario: Survivable landing
- **WHEN** a walker lands at 240 cells per second
- **THEN** it survives

#### Scenario: Deadly landing
- **WHEN** a walker lands at 260 cells per second
- **THEN** it dies and is counted as lost

### Requirement: Drowning
A walker SHALL die when its head has been under liquid for 300 consecutive ticks. The count SHALL restart when its head is above the liquid. While its head is under liquid, a walker that liquid carries SHALL paddle upwards at 20 cells per second.

#### Scenario: Submerged too long
- **WHEN** a walker's head stays under liquid for 300 consecutive ticks
- **THEN** it dies and is counted as lost

#### Scenario: Comes up for air
- **WHEN** a walker's head comes above the liquid after 299 ticks and goes under again
- **THEN** it survives for at least another 299 ticks under liquid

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
