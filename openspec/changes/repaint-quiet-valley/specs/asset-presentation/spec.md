# Spec Delta

## MODIFIED Requirements

### Requirement: Quiet ground
Ground that can be removed SHALL be calmer than what stands on it. In Lantern Falls it SHALL show layers. In greyscale, in each colourway of every theme, the standard deviation of brightness of the diggable pattern with its detail, over any area of 420 × 140 art pixels without an edge, SHALL be at most 0.075, where 0 is black and 1 is white. The rules for seams and repeats SHALL still hold.

#### Scenario: Loud ground
- **WHEN** an area of the ground has a standard deviation of 0.107
- **THEN** the check fails and names the theme, the colourway and the value

#### Scenario: Crowd in front of a dug wall
- **WHEN** 100 walkers are shown in greyscale at real size, some of them in a dug tunnel
- **THEN** each walker that nobody covers can be told from the ground

### Requirement: Gentle loss of a walker

In every walker set, a lost walker SHALL be drawn as falling asleep. It SHALL NOT be drawn flattened, broken or in parts. The landing SHALL start upright and end lying with closed eyes, over at least 60 ticks. Loss in liquid SHALL have its own state, which differs from the state of a walker that can still be saved. The state of a walker in danger SHALL be shown once its head has been under liquid for 40 ticks without a break, and not before. The symbol of the lost count SHALL NOT be a cross.

#### Scenario: Walker under liquid

- **WHEN** a walker's head has been under liquid for 40 ticks without a break and it can still be saved
- **THEN** it paddles upwards, and it stops paddling and closes its eyes only when it is lost

#### Scenario: Short bob

- **WHEN** a walker's head goes under liquid for fewer than 40 ticks
- **THEN** it is shown as floating, swimming or tired, as it would be with its head above the surface, and never as tumbling

#### Scenario: Hard landing and getting up

- **WHEN** `walker.impact` and `walker.recover` are shown side by side
- **THEN** the first ends lying down and the second ends standing

## ADDED Requirements

### Requirement: Order of lightness
In each colourway of every theme and at every position of every range, the walkable edge, the top 2 cells of grown ground, SHALL be at least 15 lighter than the removable ground below it. In Lantern Falls a walker of the front row, in its walking frames and without its outline, SHALL be at least 15 lighter than the walkable edge. Lightness is the mean CIE L* of an area, from 0 to 100.

#### Scenario: Edge like the ground
- **WHEN** the walkable edge is 14 lighter than the ground below it
- **THEN** the check fails and names the theme, the colourway and both values

#### Scenario: Sky brighter than the walkers
- **WHEN** an area of the background has a lightness of 98 and the front row has 69
- **THEN** the check passes, if every requirement for contrast holds

#### Scenario: Crowd in grey
- **WHEN** the boss sees 100 walkers in greyscale at real size, some of them in front of the sun or the moon
- **THEN** the boss can follow the walkers and the edge on which they walk, or the round is not accepted

### Requirement: Back row stands out
In each colourway and at every position of every range, at least one of the roles outline, main, shade and face shade of the walker set in use SHALL have a contrast ratio of at least 3:1 against each background, terrain and liquid entry. The still picture for reduced motion SHALL meet the same limit.

#### Scenario: Colour that hides the back row
- **WHEN** none of the four roles reaches 3:1 against one entry of the sky
- **THEN** the check fails and names the theme, the colourway, the entry and the ratio

### Requirement: Look of the wind-up Shibas
The wind-up Shibas SHALL keep the size, pivot and outline of the contract. A Shiba SHALL stand and walk on two legs, with its key on its back and its collar or scarf in the accent role. It SHALL dig with a spade, and no state SHALL show a pickaxe. Every state SHALL be recognisable at real size.

#### Scenario: Larger Shiba
- **WHEN** a standing or walking Shiba is drawn 25 art pixels high
- **THEN** the check fails, because it is more than 1 cell higher than its outline

#### Scenario: Boss names the states
- **WHEN** the boss sees every state at real size without words
- **THEN** the boss can say what each Shiba is doing, or that state is drawn again

### Requirement: Tool icons
Every icon of a control SHALL be recognisable at real size without its label and without colour. The silhouettes of any two icons SHALL differ in at least 30% of their combined area. An icon SHALL leave the two lower corners of its control free, one for the number that is left and one for the key. The icon for Dig SHALL show the tool with which the walker digs.

#### Scenario: Boss names the icons
- **WHEN** the boss sees the strip in greyscale at real size without labels
- **THEN** the boss can name what each control does, or its icon is redrawn

#### Scenario: Two similar icons
- **WHEN** two icons differ in 20% of their combined area
- **THEN** the check fails and names both
