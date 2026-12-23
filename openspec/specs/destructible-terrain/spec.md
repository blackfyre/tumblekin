# destructible-terrain Specification

## Purpose

Defines how ground made of cells is removed during play, and how solid bodies and liquid respond to the new shape.

## Requirements

### Requirement: Terrain removal takes effect in the same tick
When terrain cells are removed, solid bodies and liquid SHALL interact with the new shape from the end of that tick. Verified by F7.

#### Scenario: Circular removal
- **WHEN** a circle with a radius of 32 cells is removed from a terrain of 1,024 × 512 cells
- **THEN** every cell whose centre lies inside the circle is empty and no other cell has changed
- **AND** a body moving through the removed area meets no obstacle from the next tick

### Requirement: Unsupported bodies fall
A body resting on terrain that is removed SHALL start to fall, even when it was at rest. Verified by F7.

#### Scenario: Ground removed under a resting crate
- **WHEN** the terrain under a crate that has been still for 5 simulated seconds is removed
- **THEN** the crate has moved downwards within 10 ticks

### Requirement: Liquid flows through a breach
Liquid SHALL flow through an opening that is made in the terrain holding it. Verified by F7.

#### Scenario: Dam breach
- **WHEN** an opening 16 cells high is made at the bottom of a pool wall
- **THEN** the first particle leaves the pool through it within 30 ticks
