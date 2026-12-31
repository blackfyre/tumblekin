# Spec Delta

## MODIFIED Requirements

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

### Requirement: Catapult poses
The catapult SHALL show at rest, winding, loaded and released as poses that can be told apart without colour cycling and without passengers, except that loaded differs from fully wound only by its passengers. Its lamps SHALL show the tension in four steps, and a latch SHALL be closed only when it is fully wound. In every colourway a lit lamp SHALL have at least 3:1 contrast in relative luminance against an unlit one.

#### Scenario: Four poses
- **WHEN** the catapult preview is drawn
- **THEN** it shows the arm level with the gear at rest, the gear half wound, the gear fully wound with walkers in the bucket, and the arm raised with the gear at rest

#### Scenario: Wound without colour
- **WHEN** a lit lamp reaches 2:1 against an unlit one in one colourway, or the latch has the same shape in the last two frames
- **THEN** the check fails and names the colourway or the frames
