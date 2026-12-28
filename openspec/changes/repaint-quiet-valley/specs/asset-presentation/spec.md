# Spec Delta

## ADDED Requirements

### Requirement: Order of lightness
In each colourway and at every position of every range, a walker of the front row, in its walking frames and without its outline, SHALL be at least 15 lighter than the walkable edge. The walkable edge, the top 2 cells of grown ground, SHALL be at least 15 lighter than the removable ground below it. Lightness is the mean CIE L* of an area, from 0 to 100.

#### Scenario: Edge like the ground
- **WHEN** the walkable edge is 14 lighter than the ground below it
- **THEN** the check fails and names the colourway and both values

#### Scenario: Crowd in grey
- **WHEN** the boss sees 100 walkers in greyscale at real size
- **THEN** the boss can follow the walkers and the edge on which they walk, or the round is not accepted

### Requirement: Background darker than play
In each colourway and at every position of every range, every area of 32 × 32 art pixels of every background layer SHALL be at least 4 darker than the walkable edge and at least 5 darker than a walker of the back row. The same SHALL hold for the mean of each of the ranges `liquid-shallow`, `liquid-middle` and `liquid-deep`. An area that is mostly transparent is left out.

#### Scenario: Glow behind the crowd
- **WHEN** a background layer has an area with a lightness of 58, and the walkable edge has 52
- **THEN** the check fails and names the theme, the colourway, the layer, the place and both values

#### Scenario: Small lamp
- **WHEN** one lit window stands in a dark area whose mean stays below the limit
- **THEN** the check passes

#### Scenario: Reduced motion
- **WHEN** cycling is off and the still picture is shown
- **THEN** the same limits hold

### Requirement: Tool icons
Every icon of a control SHALL be recognisable at real size without its label and without colour. The silhouettes of any two icons SHALL differ in at least 30% of their combined area. An icon SHALL leave the two lower corners of its control free, one for the number that is left and one for the key.

#### Scenario: Boss names the icons
- **WHEN** the boss sees the strip in greyscale at real size without labels
- **THEN** the boss can name what each control does, or its icon is redrawn

#### Scenario: Two similar icons
- **WHEN** two icons differ in 20% of their combined area
- **THEN** the check fails and names both
