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
A thrown walker SHALL return to being a grid-guided agent after it has stayed below 8 cells per second on supporting ground for 30 consecutive ticks, when the liquid there is less than 6 cells deep. Verified by F8 on flat ground.

#### Scenario: Recovery on flat ground
- **WHEN** 10 walkers have been thrown onto flat ground
- **THEN** all 10 are grid-guided agents, upright and outside solid terrain, within 10 simulated seconds of the throw

#### Scenario: Recovery in a crater
- **WHEN** 10 walkers have been thrown into a crater of 32 cells radius cut by terrain removal
- **THEN** all 10 are grid-guided agents within 10 simulated seconds of the throw

#### Scenario: Lying in shallow water
- **WHEN** a walker lies still on the ground in liquid 4 cells deep
- **THEN** it gets up

### Requirement: Every load flies alike
The arm SHALL turn at the same speed whatever it carries, so that the player can learn how far a shot goes. Walkers in the bucket, the part of the arm between its lips, SHALL first touch flat ground 75 to 260 cells from the hinge, wherever they stand in it. They SHALL survive a landing on ground at the height of the catapult's ground.

#### Scenario: Alone and in a group
- **WHEN** a catapult throws one walker, and in other runs groups of 5, 10 and 20, from several places in its bucket over flat ground
- **THEN** each first touches the ground 75 to 260 cells from the hinge, and all survive

#### Scenario: Landing far below
- **WHEN** the same walkers land on ground 100 cells below the catapult's ground
- **THEN** all die

### Requirement: The arm is no obstacle from below
The resting arm SHALL carry walkers that come onto it. No part of the arm SHALL stop or push a walker whose middle is below it, on the ground or as a physics body, while the arm rests, is raised or returns: the walker passes before the catapult. While the arm throws, it catches every walker that it meets.

#### Scenario: Below the arm
- **WHEN** a walker lands below the raised or returning arm
- **THEN** it gets up and walks out, and the catapult becomes ready again

#### Scenario: Afloat below the resting arm
- **WHEN** liquid lifts walkers that are below the resting arm
- **THEN** they rise past the arm to the surface, and none has its head under liquid for 100 ticks

### Requirement: The catapult always winds itself again
After every shot the arm SHALL come back to rest, and the catapult SHALL become ready. When the returning arm comes down by less than 0.01 radians in 60 ticks, a crate below it that it touches SHALL break: the crate leaves the level, and the game shows its pieces and a message. When liquid carries the arm, the winch SHALL pull harder. Walkers SHALL NOT hold the arm, and it SHALL NOT kill them or shut them in.

#### Scenario: Crate that falls below the arm
- **WHEN** a crate is placed above the resting arm, and the catapult fires before it lands
- **THEN** the catapult becomes ready again within 600 ticks, and the crate is whole or has broken

#### Scenario: Water below the arm
- **WHEN** poured liquid collects round the arm and the catapult fires twice
- **THEN** it becomes ready again after each shot

#### Scenario: Walkers afloat round the arm
- **WHEN** water fills the ground round the catapult, a crowd floats in it, and the catapult fires 8 times
- **THEN** it becomes ready again within 1,500 ticks after each shot, and no walker is lost at the arm

### Requirement: Walkers get up wherever there is a way
Any contact with ground or a crate SHALL count as support for a landed walker. When there is no ground below its middle, the walker SHALL slip into the gap with its feet first. When there is no room to stand up, it SHALL push itself along until there is room, and turn round when something stops it, however low or high that is. In a tunnel that is closed at both ends, also by a low step, it stays down until the player removes ground.

#### Scenario: Lying across a gap
- **WHEN** a walker comes to rest across a shaft 4 to 8 cells wide
- **THEN** it is a grid-guided agent within 4 simulated seconds

#### Scenario: No room to get up
- **WHEN** a walker comes to rest in a tunnel 8 cells high that is open at one end
- **THEN** it comes out of the tunnel and gets up within 30 simulated seconds

#### Scenario: Low step before the way out
- **WHEN** walkers slide below the low end of a bridge at 80 to 212 cells per second
- **THEN** all are grid-guided agents within 30 simulated seconds
