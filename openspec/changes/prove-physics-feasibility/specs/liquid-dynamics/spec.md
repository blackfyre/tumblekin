# Spec Delta

## Purpose

Defines how liquid flows and keeps its amount, and how liquid and solid bodies push each other, so that floating, sinking and currents are usable in play.

## ADDED Requirements

### Requirement: Liquid acts on bodies
Liquid SHALL push solid bodies through buoyancy and flow, according to each body's density relative to the liquid. Verified by F4.

#### Scenario: Light body floats
- **WHEN** a crate of 40 × 40 cells with half the liquid's density is released at the surface of a pool 200 cells wide and 100 cells deep
- **THEN** from 10 to 15 simulated seconds after release, its average submerged area is between 40% and 60%

#### Scenario: Heavy body sinks
- **WHEN** a crate with twice the liquid's density is released at the surface of the same pool
- **THEN** it rests on the floor within 10 simulated seconds

#### Scenario: Current carries a body
- **WHEN** a floating crate of 12 × 12 cells is in a pool whose side wall is breached
- **THEN** it moves at least 40 cells towards the breach within 5 simulated seconds

### Requirement: Bodies act on liquid
Solid bodies SHALL displace liquid. Verified by F5.

#### Scenario: Floating body raises the level
- **WHEN** the 40 × 40 cell crate with half the liquid's density floats at rest in the pool 200 cells wide
- **THEN** the average liquid level is 3 to 5 cells higher than before the crate was added

### Requirement: Liquid is conserved
Liquid SHALL be created or removed only by an explicit source, drain or level boundary, and its state SHALL remain finite. Verified by F6.

#### Scenario: Closed pool under disturbance
- **WHEN** crates are dropped into a closed pool of 5,000 particles for 3,600 ticks
- **THEN** exactly 5,000 particles remain
- **AND** no position or velocity is infinite or not a number

#### Scenario: Liquid at rest keeps its volume
- **WHEN** the undisturbed pool has settled for 10 simulated seconds
- **THEN** its average depth is within 5% of its initial depth

### Requirement: Liquid stays outside solid ground
Liquid SHALL NOT pass through terrain that is at least 4 cells thick. Verified by F6.

#### Scenario: Thin wall holds
- **WHEN** the closed pool is held by walls 4 cells thick for 3,600 ticks while crates are dropped into it
- **THEN** no particle is outside the pool
- **AND** no particle centre is more than 1 cell inside solid terrain at the end of any tick
