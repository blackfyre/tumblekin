# liquid-dynamics Specification

## Purpose

Defines how liquid flows and keeps its amount, and how liquid and solid bodies push each other, so that floating, sinking and currents are usable in play.

## Requirements

### Requirement: Liquid acts on bodies
Liquid SHALL push solid bodies through buoyancy and flow. Crates of the sizes and densities below SHALL float or sink according to their density. Verified by F4, except for the limits in "Known limits of buoyancy".

#### Scenario: Light body floats
- **WHEN** a crate of 40 × 40 cells with half the liquid's density is released at the surface of a pool 200 cells wide and 100 cells deep
- **THEN** from 10 to 15 simulated seconds after release, its average submerged area is between 40% and 60%

#### Scenario: Heavy body sinks
- **WHEN** a square crate of 20 to 40 cells with twice the liquid's density, or one of 12 cells with three times its density, is released at the surface of the same pool
- **THEN** it rests at most 2 cells above the floor within 10 simulated seconds

#### Scenario: Small light body floats
- **WHEN** a square crate of 12 to 40 cells with 0.3 to 0.9 times the liquid's density is released at the surface of the same pool
- **THEN** after 25 simulated seconds its submerged share is within 0.1 of its relative density

#### Scenario: Current carries a body
- **WHEN** a floating crate of 12 × 12 cells is in a pool whose side wall is breached
- **THEN** it moves at least 40 cells towards the breach within 5 simulated seconds

### Requirement: Known limits of buoyancy
A level or a tool SHALL offer a crate that is meant to sink or to float only with a size and density named in "Liquid acts on bodies". It SHALL NOT rely on a light crate rising from below the surface. The boss accepted these limits on 23 December 2026. The original F4 stays recorded as a miss.

#### Scenario: Crate only a little denser than the liquid
- **WHEN** a level needs a crate that sinks
- **THEN** it does not use a density of 1.1 or 1.2, because such a crate hangs in calm liquid at every size up to 40 cells
- **AND** it uses a density of at least 1.5 from 32 cells, 2.0 from 20 cells, 2.5 for 16 cells and 3.0 for 12 cells

#### Scenario: Light crate on the floor of a pool
- **WHEN** a level needs a crate that floats
- **THEN** it does not start on the floor of the pool, because it would stay there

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
