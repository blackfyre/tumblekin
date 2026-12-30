# Spec Delta

## MODIFIED Requirements

### Requirement: Controls stay in view
The tool strip, the counts and messages SHALL keep their place on the screen while the camera moves. Every control, count and message SHALL be shown completely at every window size of at least 1,280 × 400 screen pixels. Skills SHALL stand first, then the tools of the level, then the controls for time and the menu. Where one row is too narrow, "Rows of the tool strip" SHALL decide what stands in which row.

#### Scenario: Scroll across the level
- **WHEN** the camera moves from one corner of the level to the opposite corner
- **THEN** no part of the tool strip moves

#### Scenario: Smaller screen
- **WHEN** a tool is refused at 3440 × 1440, 1920 × 1080, or in a window of 1720 × 1440 or 1280 × 400
- **THEN** the whole reason, all three counts and all controls can be read in the picture

#### Scenario: Room for new tools
- **WHEN** the strip is laid out for 1920 × 1080 with 21 controls: 16 skills and tools, and 5 for time and the menu
- **THEN** it has one row, and nothing overlaps or is cut off

## ADDED Requirements

### Requirement: Rows of the tool strip
Messages SHALL stand on a line above these rows. Where one row is too narrow, the counts and the controls for time and the menu SHALL share the first row, and skills and tools SHALL take as many more as they need. Where that first row is too narrow as well, the controls for time and the menu SHALL follow the tools. With up to 16 skills and tools and 5 other controls, the strip SHALL need one row in a picture at least 960 art pixels wide, and at most two in a narrower one.

#### Scenario: All tools of the practice level
- **WHEN** the strip is laid out for 1920 × 1080 with 10 skills, 6 tools, and 5 controls for time and the menu
- **THEN** it has one row, and nothing overlaps or is cut off

#### Scenario: Level that offers less
- **WHEN** a level offers four skills and one tool
- **THEN** only these and Clear all stand between the counts and the other controls, without empty places

### Requirement: Learnt skills can be seen
While a learnt skill is selected, every walker in view that has it SHALL carry a sign for it. The highlighted walker SHALL show the signs of all skills that it has learnt. A walker that has accepted Tunnel or Jump and still walks up to its place SHALL show that it did. Signs SHALL differ in shape and SHALL NOT depend on colour alone.

#### Scenario: Who can swim
- **WHEN** 5 of 30 walkers can swim and the player selects Swim
- **THEN** exactly these 5 carry the sign for Swim

#### Scenario: Highlighted walker
- **WHEN** a walker that can swim and climb is highlighted
- **THEN** both signs are shown at it and can be told apart in a greyscale picture

### Requirement: Tiring can be seen
During the last 180 ticks before a walker is lost by tiring, it SHALL be shown with a picture that differs from other floating walkers in shape. A walker that swims SHALL have a third one. A walker lost by tiring SHALL be shown with the picture of a loss in liquid.

#### Scenario: Last three seconds
- **WHEN** a walker has floated for 420 ticks and cannot swim
- **THEN** its picture changes, and changes to that of a swimmer when it is given Swim
