# Spec Delta

## ADDED Requirements

### Requirement: Tiring
A walker that cannot swim SHALL be lost when it has floated for 600 ticks in liquid that is at least 8 cells deep from the surface to the ground or crate below. The count SHALL stand still while the walker is a physics body that does not float there, and SHALL restart only when it is on its feet again, on ground, a crate or the catapult. A walker that learns to swim SHALL stop tiring at once.

#### Scenario: Left alone
- **WHEN** a walker that cannot swim floats in a calm, deep pool with its head above the liquid
- **THEN** it is active after 599 ticks afloat and counted as lost after 600

#### Scenario: Bobbing
- **WHEN** a floating walker rises above the surface and sinks back several times
- **THEN** its count does not restart

#### Scenario: Saved in time
- **WHEN** a walker is given Swim after 590 ticks afloat
- **THEN** it is not lost by tiring

#### Scenario: On its feet
- **WHEN** a walker gets out after 500 ticks afloat, walks, and floats again
- **THEN** it is lost only after another 600 ticks afloat

#### Scenario: Shallow water
- **WHEN** a thrown walker floats for 900 ticks in liquid 6.5 cells deep
- **THEN** it is not lost by tiring

## MODIFIED Requirements

### Requirement: Autonomous walking
A walker on the ground SHALL walk in the direction it faces, climb steps of up to 4 cells, and turn round at a higher obstacle, unless one of its skills or a gathering walker says otherwise.

#### Scenario: Low step
- **WHEN** a walker reaches a step 4 cells high
- **THEN** it walks up the step and continues in the same direction

#### Scenario: Wall
- **WHEN** a walker that cannot climb reaches an obstacle 5 cells high
- **THEN** it turns round and walks the other way

#### Scenario: Edge
- **WHEN** a walker walks off an edge
- **THEN** it falls, and continues in the same direction after a landing that it survives

### Requirement: Drowning
A walker SHALL die when its head has been under liquid for 300 consecutive ticks, whether it can swim or not. This count SHALL restart when its head is above the liquid, and SHALL be separate from the count for tiring. While its head is under liquid, a walker that liquid carries SHALL paddle upwards at 20 cells per second.

#### Scenario: Submerged too long
- **WHEN** a walker's head stays under liquid for 300 consecutive ticks
- **THEN** it dies and is counted as lost

#### Scenario: Comes up for air
- **WHEN** the head of a walker that has just begun to float comes above the liquid after 299 ticks and goes under again in the next tick
- **THEN** it survives for at least another 299 ticks under liquid

#### Scenario: Paddles up
- **WHEN** a walker plunges into a pool at 300 cells per second, or liquid 80 cells deep covers it on the floor
- **THEN** its head comes above the liquid before the 300 ticks are over, and it floats

#### Scenario: Held under a ceiling
- **WHEN** a walker is held against a ceiling with liquid round its head for 300 consecutive ticks
- **THEN** it dies and is counted as lost

#### Scenario: Swimmer without air
- **WHEN** a walker that can swim is held under a ceiling in the same way
- **THEN** it dies and is counted as lost
