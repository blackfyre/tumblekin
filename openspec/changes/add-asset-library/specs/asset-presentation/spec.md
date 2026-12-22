# Spec Delta

## Purpose

Defines the scale, pivots and readability of the art, and what the game needs to draw terrain and liquid at run time, so that the picture always matches the simulation.

## ADDED Requirements

### Requirement: Scale
Art SHALL be drawn at 16 drawing units per terrain cell and built at 4 and at 8 pixels per cell. Interface icons SHALL be drawn on a square of 24 × 24 units and built at 24, 48 and 96 pixels.

#### Scenario: Walker at both densities
- **WHEN** a walker of 6 × 10 cells is built
- **THEN** its collision outline covers 24 × 40 pixels at the lower density and 48 × 80 pixels at the higher density

### Requirement: Pivots
Every sprite SHALL state its pivot in cells. The pivot SHALL be the bottom centre for things that stand on ground, the centre of the outline for walkers that are physics bodies and for crates, and the hinge for the catapult's arm.

#### Scenario: Standing walker
- **WHEN** any frame of a walker state that stands on ground is drawn
- **THEN** its lowest visible pixel is within 0.25 cells of the pivot's height

#### Scenario: Change of walker state
- **WHEN** a walker changes to a physics body or back
- **THEN** the drawn outline moves by no more than the change in the simulation's position

### Requirement: Art agrees with collision
For crates and the catapult's arm, the visible shape SHALL stay within 0.5 cells of the collision outline, inside and outside. For walkers, the body SHALL be within 1 cell of it. Tools and limbs MAY extend further.

#### Scenario: Oversized crate
- **WHEN** a crate is drawn 1 cell wider than its outline on one side
- **THEN** the check fails and states the asset and the distance

### Requirement: Mirroring
Walkers SHALL be drawn facing right and mirrored for the other direction. Their shading SHALL NOT show light from one side, and they SHALL NOT contain letters or digits.

#### Scenario: Two directions side by side
- **WHEN** a walker and its mirror image are shown together
- **THEN** neither shows a light direction that contradicts the other

### Requirement: Animation follows the simulation
The frame of an animated walker SHALL depend only on its state, the tick at which the state began and the current tick.

#### Scenario: Pause
- **WHEN** the simulation is paused for 10 seconds
- **THEN** every walker keeps the same frame

### Requirement: Contrast
In every colourway, at least one of a walker's outline and body roles SHALL have a contrast ratio of at least 3:1 against each background, terrain and liquid role. Icons SHALL have at least 3:1 against their slot, and HUD text at least 4.5:1 against its panel.

#### Scenario: Weak colourway
- **WHEN** neither walker role reaches 3:1 against one terrain role
- **THEN** the check fails and names the colourway, the roles and the ratio

#### Scenario: Walker under liquid
- **WHEN** a walker and the background are both covered by liquid at the colourway's opacity
- **THEN** at least one walker role still has 3:1 against the covered background

### Requirement: States differ by shape
Walker states SHALL be distinguishable without colour. At 2.8 pixels per cell, the silhouettes of any two states SHALL differ in at least 15% of their combined area in at least one frame.

#### Scenario: Two similar states
- **WHEN** two states differ in less than 15% of their combined area in every pair of frames
- **THEN** the check fails and names both states

#### Scenario: Boss reads the crowd
- **WHEN** the boss looks at the crowd preview at real size
- **THEN** the boss's answer states which walkers, if any, could not be told apart, and the affected states are redrawn

### Requirement: Terrain inputs
The library SHALL supply one greyscale texture per terrain material, each covering 64 × 64 cells and repeating without a visible seam, plus edge settings in cells and colours by role. The texture SHALL be placed by level position, so that removing ground does not move the pattern.

#### Scenario: Seam
- **WHEN** a terrain texture is placed beside itself in both directions
- **THEN** the mean difference across the joint is no greater than the largest mean difference between neighbouring rows or columns inside the texture

#### Scenario: Ground that cannot be removed
- **WHEN** both ground materials are shown in greyscale
- **THEN** their patterns differ, so the player can tell them apart without colour

### Requirement: Liquid inputs
The library SHALL supply a particle disc, surface settings and colours by role that draw liquid from only the particle positions, radius and speed. The liquid SHALL have a visible surface line that does not depend on colour alone.

#### Scenario: Particles at rest
- **WHEN** particles of radius 1 cell rest at 2-cell spacing
- **THEN** the disc and threshold give one continuous area without holes

#### Scenario: Greyscale
- **WHEN** a pool is shown in greyscale
- **THEN** its surface line has at least 3:1 contrast against the background

### Requirement: Presentation does not affect the simulation
No art file, colourway, metadata file or run-time input SHALL be read by the simulation. Changing any of them SHALL leave every simulation state hash unchanged.

#### Scenario: Different colourway
- **WHEN** the same inputs run with two different colourways
- **THEN** the state hashes are equal at every tick
