# Spec Delta

## Purpose

Defines how the player ends a level that is decided, by letting all remaining walkers wind down.

## ADDED Requirements

### Requirement: Deliberate start
Clear all SHALL start only when its control is used twice within 3 seconds. After the first use the game SHALL say what a second one does. It SHALL be refused when no walker is active.

#### Scenario: One press
- **WHEN** the player uses the control once and waits 4 seconds
- **THEN** nothing starts, and the next use counts as the first

#### Scenario: Nobody there
- **WHEN** no walker is active and the player uses the control
- **THEN** the game shows that it was refused

### Requirement: Countdown
A countdown of 180 ticks SHALL follow the second use, and the game SHALL show the seconds left. During it, walkers SHALL go on as before and can be rescued, and a spawn SHALL be refused. Another use of the control SHALL call it off. The countdown SHALL stand still while the game is paused.

#### Scenario: Called off
- **WHEN** the player uses the control again after 170 ticks of the countdown
- **THEN** no walker is lost because of it, and a spawn is accepted again

#### Scenario: Rescued at the last moment
- **WHEN** a walker reaches the exit during the countdown
- **THEN** it is counted as rescued

### Requirement: Everybody winds down
When the countdown ends, every active walker that touches ground, a crate or the catapult, or floats, SHALL be lost in that tick. A climbing walker SHALL let go. Every other one SHALL be lost in the first tick in which it touches one of these or floats. Until no walker is active, a spawn SHALL be refused. Clear all SHALL NOT remove ground or move anything. A walker on the ground SHALL be shown with the picture of a hard landing, and a floating one with that of a loss in liquid.

#### Scenario: Blockers that are left
- **WHEN** 5 blocking and 3 walking walkers are active and the countdown ends
- **THEN** the lost count rises by 8 in that tick, no walker is active, and every cell of ground is as before

#### Scenario: In the air
- **WHEN** a walker is flying when the countdown ends
- **THEN** it is lost when it lands, and its picture stands on the ground

#### Scenario: Count adds up
- **WHEN** the simulation is at the end of any tick during and after Clear all
- **THEN** the number of walkers spawned equals the sum of those active, rescued and lost

#### Scenario: Played back
- **WHEN** a session with one countdown that is called off and one that ends is recorded and played back
- **THEN** the state hashes are equal at every tick
