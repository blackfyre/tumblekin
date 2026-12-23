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
An air cell of the start SHALL show the dark wall of dug ground when its row has ground on both sides at the start, no further apart than a distance that the theme states. A hollow of fewer than 8 rows SHALL show no wall. Other air of the start SHALL show the background, except for the far rim and the mist. Where the wall stands SHALL depend only on the ground at the start, and the rule SHALL NOT affect the simulation.

#### Scenario: Hollow below the ledge
- **WHEN** the sandbox level starts
- **THEN** no pixel of the background shows inside the hollow below its lower rim, and the sky is unchanged above the grass of the far rim

#### Scenario: Dip in the surface
- **WHEN** a hollow has 7 rows of cells
- **THEN** it shows no wall, and one of 8 rows does

#### Scenario: Digging beside a hollow
- **WHEN** a walker digs from the side into a hollow
- **THEN** the wall behind the tunnel and the wall of the hollow join without a visible border

#### Scenario: Open air
- **WHEN** a valley is wider than the distance that the theme states
- **THEN** the background shows in it

#### Scenario: Same simulation
- **WHEN** the same inputs run with two different distances
- **THEN** the state hashes are equal at every tick

### Requirement: Far rim
The wall of a hole with a harmless drop SHALL end upwards in an uneven rim, at most 2 cells above its highest row. The rim SHALL show the grass of the near side at least 3 steps darker and without flowers, so that it reads as the far side. The same rim SHALL show where digging opens the surface.

#### Scenario: Far rim
- **WHEN** a hollow with a harmless drop is shown
- **THEN** its wall ends in an uneven edge, and no grass on that edge is as light as the grass on the near side

### Requirement: Deadly hole
A hole SHALL have no grass on its far edge and faint mist on its lowest floor when a walker that steps off its lower rim falls further than it survives, or falls out of the level. The simulation SHALL supply the longest fall that a walker survives. The look SHALL follow the ground as it is now, so digging can bring it, and a bridge across the whole hole takes it away. Where liquid covers the floor, there SHALL be no mist. The rule SHALL NOT affect the simulation.

#### Scenario: Deadly gap
- **WHEN** the practice level starts
- **THEN** the gap before the exit has mist on its floor and no grass on its far edge, and no other hole of the level does

#### Scenario: Hollow with a harmless drop
- **WHEN** a hole is exactly as deep as a walker survives, and another is one cell deeper
- **THEN** only the deeper one has the look, and only there a walker that steps off is lost

#### Scenario: A shaft becomes deadly
- **WHEN** digging makes a shaft deeper than a walker survives
- **THEN** the grass on its far edge is gone and the mist appears, and not before

#### Scenario: A hole loses its floor
- **WHEN** digging removes the lowest row of ground below a hole
- **THEN** the hole has the look, and its mist lies at the bottom of the level

#### Scenario: Bridge across the hole
- **WHEN** a bridge covers every column of a deadly hole
- **THEN** the hole loses the look, and it has the look again when a part of the bridge is removed

#### Scenario: Liquid on the floor
- **WHEN** liquid covers the floor of a deadly hole
- **THEN** the hole shows no mist

### Requirement: Still mist
The mist in a deadly hole SHALL be still and SHALL use a ramp of the theme's palette that does not cycle. It SHALL thin out upwards without a line, so that it looks neither like water nor like ground, and SHALL lie behind walkers, bodies and liquid.

#### Scenario: Falling walker
- **WHEN** a walker falls through the mist
- **THEN** no pixel of the walker is hidden

#### Scenario: Mist that would move
- **WHEN** a theme names a role for the mist that cycles
- **THEN** the check fails and names the theme and the role

### Requirement: Outline of wooden crates
The border of a wooden crate SHALL have at least 2:1 contrast against the darkest step of the earth in each colourway. It SHALL be the same on all four sides, because crates turn. The shape SHALL still fill the collision outline.

#### Scenario: Crate in a hollow by moonlight
- **WHEN** a wooden crate stands before the dark wall by moonlight
- **THEN** its whole outline can be followed

### Requirement: Background stays behind
In greyscale, in each colourway, rock, forest and buildings of `background.distant` SHALL have a smaller spread of brightness than the ground, scenery and devices in front of them. Falls, lit windows and the sun or moon are excepted. No part of the background SHALL look like ground on which a walker can stand.

#### Scenario: Cottage before the forest
- **WHEN** the cottage and the great tree are shown in greyscale at real size
- **THEN** the outline of both can be followed without a gap against the forest

### Requirement: Optional near layer
A theme MAY supply one more background layer, `background.near`, between `background.distant` and the level. A theme that supplies it SHALL place it, and a theme that places it SHALL supply it. A theme without it SHALL be complete. No layer SHALL move slower than the layer behind it or faster than the level. The layer SHALL NOT affect the simulation.

#### Scenario: Theme without the layer
- **WHEN** a theme neither supplies nor places `background.near`
- **THEN** the check passes, and the game shows the other layers

#### Scenario: Picture that nobody placed
- **WHEN** a theme supplies the picture of `background.near` and does not place it, or places it without a picture
- **THEN** the check fails and names the theme and the layer

#### Scenario: Wrong order
- **WHEN** a layer moves slower than the one behind it, or faster than the level
- **THEN** the check fails and names the theme and the layer

### Requirement: Near layer stays quiet
The near layer SHALL move only when the view moves, and none of its pixels SHALL cycle. It SHALL leave openings through which the layers behind it can be seen. It SHALL be calmer in greyscale than the ground and the walkers in front of it, and nothing in it SHALL look like something to stand on.

#### Scenario: View stands still
- **WHEN** the camera does not move
- **THEN** no pixel of the near layer changes

#### Scenario: Scroll sideways
- **WHEN** the camera moves 100 art pixels sideways in Lantern Falls
- **THEN** the near layer moves 70 art pixels, the layer behind it 45 and the level 100

#### Scenario: Colour that would move
- **WHEN** the near layer has a pixel with an entry that cycles
- **THEN** the check fails and names the file and the entry

### Requirement: Tool icons
Every icon of a control SHALL be recognisable at real size without its label and without colour. The silhouettes of any two icons SHALL differ in at least 30% of their combined area. An idle, focused, selected and unavailable control SHALL differ in shape or brightness, not only in hue. The lower right corner of a control, 14 × 12 art pixels, SHALL stay free of its icon, so that a number or a sign fits there.

#### Scenario: Boss names the icons
- **WHEN** the boss sees the strip in greyscale at real size without labels
- **THEN** the boss can name what each control does, or its icon is redrawn

#### Scenario: Two similar icons
- **WHEN** two icons differ in 20% of their combined area
- **THEN** the check fails and names both
