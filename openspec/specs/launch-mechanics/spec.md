# launch-mechanics Specification

## Purpose

Defines how a catapult throws walkers, and how a walker changes from a grid-guided agent to a physics body and back.

## Requirements

### Requirement: Catapult throws what stands on it
A catapult SHALL throw every walker on its arm through physical contact with the moving arm. Verified by F8.

#### Scenario: Group throw
- **WHEN** a catapult fires with 10 walkers on its arm, over flat ground
- **THEN** all 10 walkers leave the arm
- **AND** each first touches the ground at least 100 cells from the catapult's pivot

### Requirement: Thrown walkers are physics bodies
A walker SHALL behave as a physics body from the tick in which it is thrown, and SHALL collide with terrain, crates and liquid while it is one. Verified by F8.

#### Scenario: No passage through ground
- **WHEN** a thrown walker hits terrain 4 cells thick at up to 960 cells per second
- **THEN** it does not appear on the other side

#### Scenario: Handover keeps position
- **WHEN** a walker changes to a physics body or back
- **THEN** the position of its feet changes by at most 1 cell because of the handover

### Requirement: Landed walkers recover
A thrown walker SHALL return to being a grid-guided agent after it has stayed below 8 cells per second on supporting ground for 30 consecutive ticks. Verified by F8.

#### Scenario: Recovery on flat ground
- **WHEN** 10 walkers have been thrown onto flat ground
- **THEN** all 10 are grid-guided agents, upright and outside solid terrain, within 10 simulated seconds of the throw
