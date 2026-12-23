# Spec Delta

## ADDED Requirements

### Requirement: Every load flies alike
The arm SHALL turn at the same speed whatever it carries, so that the player can learn how far a shot goes. Walkers in the bucket, the part of the arm between its lips, SHALL first touch flat ground 90 to 250 cells from the hinge. They SHALL survive a landing on ground up to 60 cells below the ground that the catapult stands on.

#### Scenario: Alone and in a group
- **WHEN** a catapult throws one walker, and in another run a group of 10, from its bucket over flat ground
- **THEN** each first touches the ground 90 to 250 cells from the hinge, and all survive

#### Scenario: Landing below the catapult
- **WHEN** the same walkers land on ground 60 cells below the catapult's ground
- **THEN** all survive

### Requirement: The arm is no obstacle from below
The resting arm SHALL carry walkers that come onto it. It SHALL NOT stop walkers that are below it: they pass before the catapult.

#### Scenario: Below the arm
- **WHEN** a walker lands below the raised or returning arm
- **THEN** it gets up and walks out, and the catapult becomes ready again

### Requirement: Walkers get up wherever there is a way
Any contact with ground or a crate SHALL count as support for a landed walker. When there is no ground below its middle, the walker SHALL slip into the gap with its feet first. When there is no room to stand up, it SHALL push itself along until there is room. In a tunnel that is closed at both ends it stays down until the player removes ground.

#### Scenario: Lying across a gap
- **WHEN** a walker comes to rest across a shaft 4 to 8 cells wide
- **THEN** it is a grid-guided agent within 4 simulated seconds

#### Scenario: No room to get up
- **WHEN** a walker comes to rest in a tunnel 8 cells high that is open at one end
- **THEN** it comes out of the tunnel and gets up within 30 simulated seconds

## MODIFIED Requirements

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
