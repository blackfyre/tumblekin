# walker-skills Specification

## Purpose

Defines how the player gives a skill to a walker, and what the first three skills do to the walker and the level.

## Requirements

### Requirement: Skill assignment
The player SHALL assign the selected skill to a single walker by clicking on it. An assignment that is not possible SHALL change nothing and SHALL be shown as refused.

#### Scenario: Valid assignment
- **WHEN** the player selects a skill and clicks on a walker that is on the ground
- **THEN** that walker, and no other, starts the skill on the next tick

#### Scenario: Overlapping walkers
- **WHEN** several walkers are under the pointer
- **THEN** the walker that will receive the skill is highlighted before the click

#### Scenario: Refused assignment
- **WHEN** the player clicks on a walker that is falling, thrown or floating
- **THEN** the walker does not change and the game shows that the assignment was refused

### Requirement: Dig
A digging walker SHALL remove the ground below it and move down until it breaks through or meets ground that cannot be removed.

#### Scenario: Breaks through
- **WHEN** a digging walker breaks through a floor 20 cells thick
- **THEN** it falls through the hole and is a normal walker again

### Requirement: Bridge
A bridging walker SHALL build a rising bridge of 12 solid steps in the direction it faces, then continue walking. It SHALL stop early at an obstacle, at a blocking walker, at the place of the resting arm of a catapult, and at the place where walkers enter.

#### Scenario: Complete bridge
- **WHEN** a walker builds without an obstacle
- **THEN** 12 steps are added to the terrain and other walkers can walk up them

#### Scenario: Blocked bridge
- **WHEN** the next step would overlap solid ground
- **THEN** no further step is added and the walker turns round

#### Scenario: Bridge at the hatch
- **WHEN** the next step would reach into the place where walkers enter
- **THEN** it is not laid and the walker turns round

#### Scenario: Bridge on the catapult
- **WHEN** a walker on the catapult's arm is told to bridge
- **THEN** no step is built there and the walker turns round

### Requirement: Bridge among other walkers
A bridging walker SHALL NOT lay a step that would shut another walker in. It SHALL wait for one that passes, and turn round when one stays there or when it has waited 300 ticks without a break. While it waits, walkers outside the place of that step SHALL turn round before it, and those inside SHALL walk out.

#### Scenario: Somebody below the next step
- **WHEN** a bridging walker works in a crowd of 30, or before a walker that blocks
- **THEN** no walker is shut in by a step or becomes a physics body because of it

#### Scenario: Steady crowd
- **WHEN** a walker bridges near a wall while a new walker enters every 30 ticks, until there are 30
- **THEN** the builder waits at most 60 ticks in total

#### Scenario: Shut in before the builder
- **WHEN** another walker goes to and fro between a wall and the steps, always in the place of the next step
- **THEN** the builder turns round after 300 ticks

### Requirement: Block
A blocking walker SHALL stand still and make other walkers turn round, until the ground below it is removed, a body or liquid moves it, or the player releases it.

#### Scenario: Turns the crowd
- **WHEN** another walker, walking or bridging, reaches a blocking walker
- **THEN** the other walker turns round

#### Scenario: Liquid moves it
- **WHEN** deep liquid reaches a blocking walker
- **THEN** the liquid carries it like any other walker

#### Scenario: Ground removed
- **WHEN** the ground below a blocking walker is removed
- **THEN** it falls and is a normal walker again
