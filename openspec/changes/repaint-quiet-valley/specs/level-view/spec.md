# Spec Delta

## MODIFIED Requirements

### Requirement: Controls stay in view
The tool strip, the counts and messages SHALL keep their place on the screen while the camera moves. Every control, count and message SHALL be shown completely at every window size of at least 1,280 × 400 screen pixels. After the counts SHALL stand skills, tools, and the controls for time and the menu, without empty places. With up to 21 controls, the strip SHALL need one row in a picture at least 960 art pixels wide, and at most two otherwise.

#### Scenario: Scroll across the level
- **WHEN** the camera moves from one corner of the level to the opposite corner
- **THEN** no part of the tool strip moves

#### Scenario: Smaller screen
- **WHEN** a tool is refused at 3440 × 1440, 1920 × 1080, or in a window of 1720 × 1440 or 1280 × 400
- **THEN** the whole reason, all three counts and all controls can be read in the picture

#### Scenario: Room for new tools
- **WHEN** the strip is laid out for 1920 × 1080 with 21 controls: 16 skills and tools, and 5 for time and the menu
- **THEN** it has one row, and nothing overlaps or is cut off

#### Scenario: Four skills
- **WHEN** the strip is laid out for 1920 × 1080 with four skills and five tools
- **THEN** the first tool stands directly after the fourth skill, and free wood is only at the right end

### Requirement: Word for the lost count
The tool strip SHALL show the word "Stopped" on the card of the counts, above the moon and the number of the lost count. It SHALL use the shared typeface at its own size, 10 art pixels for each line, with at least 4.5:1 contrast against the card. The word SHALL NOT touch the moon, the number or the border of its part of the card. The rule for the count does not change.

#### Scenario: Readable at real size
- **WHEN** the strip is shown at 3440 × 1440 in each colourway, with each art pixel as 2 × 2 screen pixels and a count of 100
- **THEN** the word is complete and no pixel of it is covered

#### Scenario: A walker is lost
- **WHEN** a walker is lost
- **THEN** the number under "Stopped" rises by one, and no other word is shown for this count

## ADDED Requirements

### Requirement: Kinds of controls
Skills, tools, and the controls for time and the menu SHALL differ in the shape of their ground, not only in colour. In Lantern Falls they are paper tags, wooden blocks and brass plates. No part of the strip SHALL cycle or move by itself.

#### Scenario: Kinds in grey
- **WHEN** a skill, a tool and a control for time are shown side by side in greyscale
- **THEN** their grounds have three different shapes

### Requirement: States of controls
A focused control SHALL have a border, a selected one SHALL be raised with a lit lamp on top, and an unavailable one SHALL have a bar across it. These and the idle state SHALL be told apart in greyscale. The icon, the number and the key SHALL stay readable in every state.

#### Scenario: States in grey
- **WHEN** an idle, a focused, a selected and an unavailable control of one kind are shown side by side in greyscale at real size
- **THEN** all four can be told apart

#### Scenario: Pointer on the selected control
- **WHEN** the pointer rests on a control that is selected
- **THEN** the picture shows both states

#### Scenario: None left
- **WHEN** a skill has 0 left
- **THEN** its bar covers neither the 0 nor the key, and its icon keeps 3:1 against its ground

### Requirement: Messages stand on paper
A message SHALL stand on a slip directly above the strip, and the slip SHALL be there only while there is a message. The words for slow play SHALL have a place of their own on the same line, which no message covers. A slip SHALL NOT cover a control or a count. Its text SHALL have at least 4.5:1 contrast against it.

#### Scenario: Longest message
- **WHEN** the longest message and the words for slow play are shown together in a window of 1280 × 400
- **THEN** both can be read completely, and neither covers the other

#### Scenario: No message
- **WHEN** there is no message
- **THEN** the level is visible down to the upper border of the strip

### Requirement: Crowd in two rows
Every second walker, by its number, SHALL belong to the back row until it leaves the level. The back row SHALL be drawn behind the front row and darker, with palette numbers that its walker set already has. Every walker SHALL be drawn at its true position. The rows SHALL NOT affect the simulation or where a click finds a walker.

#### Scenario: Dense crowd
- **WHEN** 100 walkers wait close together and are shown in greyscale at real size
- **THEN** the single heads and faces of the front row can be told apart, and whatever shows of the back row is darker

#### Scenario: Alone on the grass
- **WHEN** a walker of the back row walks or stands with no other walker near
- **THEN** its feet touch the ground like those of the front row, and only its darker coat differs

#### Scenario: Leaves the ground
- **WHEN** a walker of the back row falls or floats
- **THEN** it is drawn at its true position and stays darker

#### Scenario: Same simulation
- **WHEN** the same inputs run with and without the two rows
- **THEN** the state hashes are equal at every tick

### Requirement: Walkers with an order stand in front
A walker that is highlighted, chosen or carrying out a skill SHALL be drawn in full light, at its true position and in front of the crowd, whichever row it belongs to.

#### Scenario: Pointer on the back row
- **WHEN** the pointer rests on a walker of the back row
- **THEN** that walker is drawn in full light and in front, and the others do not change

#### Scenario: Digging walker of the back row
- **WHEN** a walker of the back row starts to dig
- **THEN** it is drawn in full light at its true position until it stops
