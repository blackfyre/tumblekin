# lantern-falls-props Specification

## Purpose

Defines how the four story props of Lantern Falls look and where they may stand, so that they tell the player who passed by and are never mistaken for an obstacle, a tool or a danger.

## Requirements

### Requirement: Props stay in the background
The mug, the cottage with the shadow, both ribbons and the work bag SHALL be scenery of Lantern Falls and SHALL be drawn behind walkers. Each SHALL be recognisable without movement and without colour cycling. None of them SHALL be placed in the sandbox level.

#### Scenario: Walker in front
- **WHEN** a walker stands at the same place as the mug or the work bag
- **THEN** the whole walker is visible

#### Scenario: Reduced motion
- **WHEN** the props are shown with cycling turned off
- **THEN** the steam, the shadow, the ribbons and the bag can still be recognised

### Requirement: Steaming mug
The mug SHALL be 4 to 6 cells wide and high, in a dull colour that is neither gold nor the teal of the collars. It SHALL NOT move or shine. Its stump SHALL be at most 4 cells high and overlapped by grass. The steam SHALL be two or three broad curls that reach 14 to 18 cells above the ground. It SHALL NOT contain separate dots, which mean drowning.

#### Scenario: Behind a crowd
- **WHEN** walkers of 10 cells high stand in front of the mug
- **THEN** the steam still shows above them

#### Scenario: Not a sign of drowning
- **WHEN** the steam is compared with the bubbles of `walker.drown`
- **THEN** no part of the steam is a dot that stands apart from its curl

### Requirement: Shadow in the round window
The toymaker's head and shoulders SHALL stand in the round window in the cottage's roof, at least 8 cells high, with no window bar across the figure. Both cottages SHALL have the same round window, 15 cells wide inside its frame. The coat, the bag, the spectacles on the forehead and the mug SHALL each be at least 2 art pixels thick. The window SHALL NOT use an entry that cycles. The rest of the picture SHALL equal `scenery.cottage`.

#### Scenario: Recognised at real size
- **WHEN** the boss looks at the cottage at real size
- **THEN** the boss can name the coat, the bag, the spectacles and the mug, or the prop is not accepted

#### Scenario: Cottage repainted
- **WHEN** a pixel outside the round window differs between the two cottages
- **THEN** the check fails and names both assets

### Requirement: Dim window without the toymaker
In `scenery.cottage` the glass of the round window SHALL be dim, with one small light inside. In each colourway its mean relative luminance SHALL be at most half that of the light in `portal.exit`. The window SHALL NOT use an entry that cycles.

#### Scenario: Not taken for the exit
- **WHEN** the cottage without the toymaker and the exit are seen side by side at real size
- **THEN** the window is clearly darker than the exit and keeps still, and the cottage still looks like a lit home

#### Scenario: Window that cycles
- **WHEN** the round window of `scenery.cottage` uses an entry that lies in a range
- **THEN** the check fails and names the asset

### Requirement: Teal ribbon
A ribbon SHALL be a bow 3 to 5 cells wide and 2 to 4 cells high, in a static teal of the theme that is not a palette number of the walkers. On a lantern post its lowest pixel SHALL be at least 14 cells above the ground, and the rest of the picture SHALL equal `scenery.lantern-post`.

#### Scenario: Another walker set
- **WHEN** the game uses a walker set with collars of another colour
- **THEN** the ribbons stay teal

#### Scenario: Ribbon that cycles
- **WHEN** a ribbon uses an entry that lies in a range
- **THEN** the check fails and names the asset and the range

#### Scenario: Post repainted
- **WHEN** a pixel outside the bow differs between the two posts
- **THEN** the check fails and names both assets

### Requirement: Ribbons do not mean usable
On a catapult a ribbon SHALL be placed only on the rear strut of the frame, never on a part that shows the catapult's state. At least three lantern posts with a ribbon SHALL appear before, or in the same level as, the first catapult with one.

#### Scenario: First ribbon on a catapult
- **WHEN** the levels up to and including the first one with a ribbon on a catapult are examined in story order
- **THEN** they contain at least three lantern posts with a ribbon

#### Scenario: Catapult fires
- **WHEN** a catapult with a ribbon is wound and fired
- **THEN** the ribbon does not cover its lamps, winding gear, arm or bucket in any pose

### Requirement: Work bag
The work bag SHALL be at most 7 cells wide and 5 cells high, slumped and dull. The spanner and the oil can MAY stay inside with only their ends showing. It SHALL NOT contain gold, a sparkle or a shape like a spade. Its nearest edge SHALL be at least 20 cells from the hatch, the exit and every catapult.

#### Scenario: Not a tool to pick up
- **WHEN** the bag is shown beside the symbols of the three skills
- **THEN** the game designer confirms that it does not resemble any of them

#### Scenario: Too close to the exit
- **WHEN** a level places the bag 19 cells from the exit
- **THEN** the placement is not accepted

### Requirement: Boat on the bank
In the sandbox level and in every story level of Lantern Falls, `scenery.boat` SHALL have no ribbon and SHALL lie on the bank, with its nearest edge at least 12 cells from the water. `scenery.jetty` SHALL stand on solid ground with every post. Both hold for the liquid at the start of the level.

#### Scenario: Boat too close
- **WHEN** the sandbox or a story level places the boat 11 cells from the water
- **THEN** the placement is not accepted

#### Scenario: Ribbon on the boat
- **WHEN** the sandbox or a story level places a ribbon on or beside the boat, so that it seems to belong to it
- **THEN** the placement is not accepted
