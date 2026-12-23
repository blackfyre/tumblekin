# Spec Delta

## ADDED Requirements

### Requirement: Quiet ground
Ground that can be removed SHALL show layers and SHALL be calmer than what stands on it. In greyscale, in each colourway, the standard deviation of brightness of the diggable pattern with its detail, over any area of 420 × 140 art pixels without an edge, SHALL be at most 0.075, where 0 is black and 1 is white. The rules for seams and repeats SHALL still hold.

#### Scenario: Loud ground
- **WHEN** an area of the ground has a standard deviation of 0.107
- **THEN** the check fails and names the theme, the colourway and the value

#### Scenario: Crowd in front of a dug wall
- **WHEN** 100 walkers are shown in greyscale at real size, some of them in a dug tunnel
- **THEN** each walker that nobody covers can be told from the ground

### Requirement: Back of a hollow
An air cell that belongs to the level at its start SHALL show the dark wall that dug ground shows, when its row has ground on both sides at the start and those two sides are no further apart than a distance that the theme states. Everywhere else, air that belongs to the level SHALL show the background. The rule SHALL use only the ground at the start, and SHALL NOT affect the simulation.

#### Scenario: Hollow below the ledge
- **WHEN** the sandbox level starts
- **THEN** no pixel of the background shows inside the hollow below its lower rim, and the sky above it is unchanged

#### Scenario: Digging beside a hollow
- **WHEN** a walker digs from the side into a hollow
- **THEN** the wall behind the tunnel and the wall of the hollow join without a visible border

#### Scenario: Open air
- **WHEN** a valley is wider than the distance that the theme states
- **THEN** the background shows in it

#### Scenario: Same simulation
- **WHEN** the same inputs run with two different distances
- **THEN** the state hashes are equal at every tick

### Requirement: Background stays behind
In greyscale, in each colourway, rock, forest and buildings of `background.distant` SHALL have a smaller spread of brightness than the ground, scenery and devices in front of them. Falls, lit windows and the sun or moon are excepted. No part of the background SHALL look like ground on which a walker can stand.

#### Scenario: Cottage before the forest
- **WHEN** the cottage and the great tree are shown in greyscale at real size
- **THEN** the outline of both can be followed without a gap against the forest

### Requirement: Tool icons
Every icon of a control SHALL be recognisable at real size without its label and without colour. The silhouettes of any two icons SHALL differ in at least 30% of their combined area. An idle, focused, selected and unavailable control SHALL differ in shape or brightness, not only in hue. The lower right corner of a control, 14 × 12 art pixels, SHALL stay free of its icon, so that a number or a sign fits there.

#### Scenario: Boss names the icons
- **WHEN** the boss sees the strip in greyscale at real size without labels
- **THEN** the boss can name what each control does, or its icon is redrawn

#### Scenario: Two similar icons
- **WHEN** two icons differ in 20% of their combined area
- **THEN** the check fails and names both
