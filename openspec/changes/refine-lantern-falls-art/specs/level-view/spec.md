# Spec Delta

## MODIFIED Requirements

### Requirement: Controls stay in view
The tool strip, the counts and messages SHALL keep their place on the screen while the camera moves. Every control, count and message SHALL be shown completely at every window size of at least 1,280 × 400 screen pixels. Where one row is too narrow, the counts and the message SHALL share the first row, and the controls SHALL take as many more as they need. With up to 21 controls in four groups, the strip SHALL need at most two rows in a picture that is 960 art pixels wide.

#### Scenario: Scroll across the level
- **WHEN** the camera moves from one corner of the level to the opposite corner
- **THEN** no part of the tool strip moves

#### Scenario: Smaller screen
- **WHEN** a tool is refused at 3440 × 1440, 1920 × 1080, or in a window of 1720 × 1440 or 1280 × 400
- **THEN** the whole reason, all three counts and all controls can be read in the picture

#### Scenario: Room for new tools
- **WHEN** the strip is laid out for 1920 × 1080 with 7 controls more than the 14 of the practice level
- **THEN** it has two rows, and nothing overlaps or is cut off

### Requirement: Word for the lost count
The tool strip SHALL show the word "Stopped" beside the moon, on the plate of the lost count and above its number. It SHALL use the shared typeface at its own size, 10 art pixels for each line, with at least 4.5:1 contrast against the plate. The word SHALL NOT touch the moon, the number or the frame of the plate. The plates and controls SHALL keep their size. The rule for the count does not change.

#### Scenario: Readable at real size
- **WHEN** the strip is shown at 3440 × 1440 in each colourway, with each art pixel as 2 × 2 screen pixels and a count of 100
- **THEN** the word is complete and no pixel of it is covered

#### Scenario: A walker is lost
- **WHEN** a walker is lost
- **THEN** the number under "Stopped" rises by one, and no other word is shown for this count
