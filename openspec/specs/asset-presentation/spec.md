# asset-presentation Specification

## Purpose

Defines the scale, pivots, readability and colour cycling of the art, and what the game needs to draw terrain and liquid at run time, so that the picture always matches the simulation.

## Requirements

### Requirement: Scale
Each theme SHALL use one art scale of 1 or 2 art pixels per terrain cell for its scene. Shared art, walkers and the tool strip SHALL use 2 in every theme. When a theme's scale is 1, its art pixels SHALL be doubled when it is drawn with walkers. Sizes in the contract and in level data SHALL be in cells. The picture SHALL be enlarged for the screen only by a whole number from 1 to 6, without smoothing.

#### Scenario: Walker at each art scale
- **WHEN** a walker of 6 × 10 cells is drawn
- **THEN** its collision outline covers 12 × 20 art pixels of the walker, in a theme of either scale

#### Scenario: Even pixels
- **WHEN** the picture is enlarged by 3
- **THEN** every art pixel covers exactly 3 × 3 screen pixels of one colour

### Requirement: Pivots
Every sprite SHALL state its pivot in art pixels. The pivot SHALL be the bottom centre for things that stand on ground, the centre of the outline for walkers that are physics bodies and for crates, and the hinge for the catapult's arm.

#### Scenario: Standing walker
- **WHEN** any frame of a walker state that stands on ground is drawn
- **THEN** its lowest visible pixel is in the row directly above the pivot's height

#### Scenario: Change of walker state
- **WHEN** a walker changes to a physics body or back
- **THEN** the drawn outline moves by no more than the change in the simulation's position plus 1 art pixel

### Requirement: Art agrees with collision
For crates and the catapult's arm, the visible shape SHALL stay within 1 art pixel of the collision outline, inside and outside. For a walker that stands or walks, the highest pixel SHALL be within 1 cell of the outline's top, and at least 75% of the outline SHALL be covered. Tools and limbs MAY extend further. The catapult's arm SHALL agree in every frame, with the outline turned to that frame's angle.

#### Scenario: Oversized crate
- **WHEN** a crate is drawn 2 art pixels wider than its outline on one side
- **THEN** the check fails and states the asset and the distance

### Requirement: Catapult parts that do not collide
The catapult's bucket, rope, folded side, wheels, frame, crossbar and winding gear SHALL be separate from the arm, in assets without a collision outline. They MAY extend past the arm. The bucket and the rope SHALL NOT cover any pixel of the arm. In every asset that follows a value, neighbouring frames SHALL differ. No part SHALL show a face or a head.

#### Scenario: Bucket over the arm
- **WHEN** the arm at rest is drawn with the bucket over it
- **THEN** the row of pixels that walkers stand on is still the arm's own

#### Scenario: Arm at the crossbar
- **WHEN** the arm is drawn fully raised
- **THEN** it touches the crossbar, at most 18 cells from the hinge along the arm

#### Scenario: Open bucket
- **WHEN** the catapult is drawn with an open bucket
- **THEN** the arm has no outer lip and agrees with its own outline, and the folded side lies before its outer end

### Requirement: Frames that follow a value
An asset MAY have frames that follow a named value of the simulation from 0 to 1. The game SHALL show the frame at `round(value × (frames − 1))`. The catapult's arm and what turns with it SHALL follow `catapult-angle`, where 0 is level and 1 is fully raised, and SHALL be drawn in advance for each angle, not turned at run time. Its winding gear SHALL follow `catapult-tension`.

#### Scenario: Unknown value
- **WHEN** an asset follows a value that the contract does not list
- **THEN** the check fails and names the asset and the value

#### Scenario: Paused while it rises
- **WHEN** the simulation is paused with the arm half raised
- **THEN** the arm, its bucket and its rope keep the same frame, and the drawn arm lies within 0.03 radians of the simulated one

### Requirement: Catapult poses
The catapult SHALL show at rest, winding, loaded and released as poses that can be told apart without colour cycling and without passengers, except that loaded differs from fully wound only by its passengers. Its lamps SHALL show the tension in four steps, and a latch SHALL be closed only when it is fully wound. In every colourway a lit lamp SHALL have at least 3:1 contrast in relative luminance against an unlit one.

#### Scenario: Four poses
- **WHEN** the catapult preview is drawn
- **THEN** it shows the arm level with the gear at rest, the gear half wound, the gear fully wound with walkers in the bucket, and the arm raised with the gear at rest

#### Scenario: Wound without colour
- **WHEN** a lit lamp reaches 2:1 against an unlit one in one colourway, or the latch has the same shape in the last two frames
- **THEN** the check fails and names the colourway or the frames

### Requirement: Mirroring
Walkers SHALL be drawn facing right and mirrored for the other direction. In every set they SHALL be lit from above only: highlights on top, shadow below, and no side of the body lighter because of a light source. They SHALL NOT contain letters or digits.

#### Scenario: Two directions side by side
- **WHEN** a walker and its mirror image are shown together
- **THEN** neither shows a light direction that contradicts the other

### Requirement: Animation follows the simulation
The frame of an animated walker SHALL depend only on its state, the tick at which the state began and the current tick. It SHALL NOT depend on the cycle clock.

#### Scenario: Pause
- **WHEN** the simulation is paused for 10 seconds
- **THEN** every walker keeps the same frame

### Requirement: Cycling moves colours, not pixels
Colour cycling SHALL change only the palette. At cycle time `t`, each entry of a range SHALL show the original colour that lies `floor(t / step)` places before it, or after it for a reverse range, counted round the range. The result SHALL be calculated from the original palette and `t` alone. Smooth ranges blend towards the next colour.

#### Scenario: One full turn
- **WHEN** a range of 8 entries with a step of 250 ms has run for 2,000 ms
- **THEN** every entry shows its original colour, and no pixel has changed its palette number

#### Scenario: Long session
- **WHEN** the cycle time is 30 days
- **THEN** the palette equals the one at the same time reduced by whole turns

### Requirement: Cycle clock is separate
Cycling SHALL use a clock that is not simulation time and that the simulation never reads. A range that a simulation value moves SHALL only read that value. Replays and state hashes SHALL NOT contain the cycle clock.

#### Scenario: Different cycle speeds
- **WHEN** the same inputs run for 3,600 ticks with cycling off, at normal speed and at the fastest speed that the game offers
- **THEN** the state hashes are equal at every tick

#### Scenario: Catapult tension
- **WHEN** the simulation is paused with the catapult half wound
- **THEN** the tension range keeps its position while ranges that time moves continue

### Requirement: Flash limit
No palette entry SHALL flash more than three times in any second, in any colourway and at any cycling speed that the game offers. A flash is a pair of opposing changes in relative luminance of at least 0.1 where the darker value is below 0.8.

#### Scenario: Range too fast
- **WHEN** a range with one bright entry among four has a step of 50 ms at the fastest cycling
- **THEN** the check fails and states the range and its 5 flashes a second

### Requirement: Reduced motion
When the system asks for reduced motion, or the player turns cycling off, the palette SHALL hold the still frame that the palette file names. Every requirement for contrast and readability SHALL also hold for that frame. Meaning SHALL NOT depend on cycling alone.

#### Scenario: Reduced motion at start
- **WHEN** the game starts on a system that asks for reduced motion
- **THEN** ranges that time moves show the still frame and do not move, and the exit, liquid and catapult tension can still be recognised

### Requirement: Contrast
In every colourway and at every position of every range, at least one of a walker's outline, main and light roles SHALL have a contrast ratio of at least 3:1 against each background, terrain and liquid entry. Walker roles SHALL lie outside every range. Icons SHALL have at least 3:1 against their slot, and HUD text at least 4.5:1 against its panel.

#### Scenario: Weak colourway
- **WHEN** no walker role reaches 3:1 against one entry of a liquid range
- **THEN** the check fails and names the colourway, the entries and the ratio

#### Scenario: Walker colour in a range
- **WHEN** a walker source uses an entry that lies in a range
- **THEN** the check fails and names the source and the range

### Requirement: Gentle loss of a walker

In every walker set, a lost walker SHALL be drawn as falling asleep. It SHALL NOT be drawn flattened, broken or in parts. The landing SHALL start upright and end lying with closed eyes, over at least 60 ticks. Loss in liquid SHALL have its own state, which differs from the state of a walker that can still be saved. The symbol of the lost count SHALL NOT be a cross.

#### Scenario: Walker under liquid

- **WHEN** a walker's head is under liquid and it can still be saved
- **THEN** it paddles upwards, and it curls up only when it is lost

#### Scenario: Hard landing and getting up

- **WHEN** `walker.impact` and `walker.recover` are shown side by side
- **THEN** the first ends lying down and the second ends standing

### Requirement: Rim light of walkers
In every walker set and both lights, the light role SHALL have at least 9:1 against the outline role. One of two colours that far apart reaches 3:1 against any third colour, so the set stays readable in a theme that does not exist yet. Every walker frame SHALL have an outline, and a rim of the light role on edges that face up.

#### Scenario: Weak rim
- **WHEN** a walker set's light role reaches 8:1 against its outline
- **THEN** the check fails and names the set, the light and the ratio

#### Scenario: Frame without a rim
- **WHEN** a walker frame has no pixel of the light role
- **THEN** the check fails and names the set, the state and the frame

### Requirement: States differ by shape
In every walker set, the states SHALL be distinguishable without colour. At the library's art scale, the silhouettes of any two states SHALL differ in at least 15% of their combined area in at least one frame.

#### Scenario: Two similar states
- **WHEN** two states differ in less than 15% of their combined area in every pair of frames
- **THEN** the check fails and names both states

#### Scenario: Boss reads the crowd
- **WHEN** the boss looks at the crowd preview at real size
- **THEN** the boss's answer states which walkers, if any, could not be told apart, and the affected states are redrawn

### Requirement: Terrain patterns
A theme SHALL supply one repeating index image for each terrain material and one detail image that lies over the diggable pattern. Each SHALL repeat without a visible seam and be placed by level position, so that removing ground does not move it. The diggable pattern and its detail SHALL repeat at different distances, so that the combined picture does not repeat within a level of 1,024 × 512 cells.

#### Scenario: Seam
- **WHEN** a terrain pattern is placed beside itself in both directions
- **THEN** the mean luminance difference across the joint is no greater than the largest mean difference between neighbouring rows or columns inside the pattern

#### Scenario: Repeat inside a level
- **WHEN** the repeat distances of the diggable pattern and its detail are combined
- **THEN** the combined distance is more than 1,024 cells in width or 512 cells in height

#### Scenario: Ground that cannot be removed
- **WHEN** both ground materials are shown in greyscale
- **THEN** their patterns differ, so the player can tell them apart without colour

### Requirement: Terrain edges
Ground that touches air SHALL show an edge on that side, whatever shape the hole has. A step of 1 cell belongs to the surface above it and needs no side edge. An edge that existed when the level started SHALL use the grown edge, and one that play has made SHALL use the cut edge. Ground that cannot be removed SHALL follow the same rule when digging uncovers it. Edges SHALL be found from the terrain grid when drawing, so a new hole has its edge in the next picture.

#### Scenario: Hole of any shape
- **WHEN** every one of the 16 combinations of air above, below, left and right of a block of 8 × 8 cells is drawn
- **THEN** each side that touches air shows an edge pixel

#### Scenario: Freshly dug hole
- **WHEN** a walker digs a hole into grown ground
- **THEN** the sides and floor of the hole show the cut edge without grass, and the old surface beside it keeps its grass

### Requirement: Liquid inputs
The library SHALL supply a particle disc, a phase pattern, surface settings and palette ranges that turn particle positions, radius and speed into palette numbers. The number of a liquid pixel SHALL depend on depth, level position and speed, and never on a particle's identity. The surface line SHALL use a static entry and SHALL appear only below air. Liquid below ground or below a body SHALL continue the depth of the liquid beside it.

#### Scenario: Particles at rest
- **WHEN** particles of radius 1 cell rest at 2-cell spacing
- **THEN** the disc and threshold give one continuous area without holes

#### Scenario: Overhang inside a pool
- **WHEN** ground or a body lies inside a pool, below its surface
- **THEN** the liquid under it shows no surface line and no shallow colours

#### Scenario: Still pool cycles
- **WHEN** no particle moves for 1 second and cycling is on
- **THEN** no liquid pixel changes its palette number, and the colours of the liquid ranges move

#### Scenario: Greyscale
- **WHEN** a pool is shown in greyscale
- **THEN** its surface line has at least 3:1 contrast against the mean of the `liquid-middle` range

### Requirement: Presentation does not affect the simulation
No art file, palette, colourway, metadata file or run-time input SHALL be read by the simulation. Changing any of them SHALL leave every simulation state hash unchanged.

#### Scenario: Different colourway
- **WHEN** the same inputs run with two different colourways
- **THEN** the state hashes are equal at every tick
