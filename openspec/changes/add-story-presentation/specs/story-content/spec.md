# Spec Delta

## Purpose

Defines what level names, short texts, the order of the story and story pictures contain, so that they fit the screen, can be translated later and never describe something that is not there.

## ADDED Requirements

### Requirement: Level card
A level's dressing file in a theme MAY hold one card. A card SHALL have a name of 1 to 24 characters and MAY have a text of 1 to 120 characters. A level with a card is a story level. The sandbox level SHALL NOT have a card. Level data and the simulation SHALL NOT contain the name or the text.

#### Scenario: Name too long
- **WHEN** a card's name has 25 characters
- **THEN** the check fails and states the file, the length and the limit

#### Scenario: Name without a text
- **WHEN** a card has a name and no text
- **THEN** the check passes

#### Scenario: Card for the sandbox
- **WHEN** the dressing file of the sandbox level holds a card
- **THEN** the check fails and names the file

### Requirement: Characters can be drawn
Every character of a name or text SHALL exist in the game's lettering.

#### Scenario: Missing character
- **WHEN** a text contains a curly quotation mark that the lettering does not have
- **THEN** the check fails and names the file, the character and its position

### Requirement: A text needs its props
A card SHALL list every piece of scenery that its name or text mentions. The same dressing file SHALL place each of them at least once.

#### Scenario: Mug removed
- **WHEN** a card lists the mug and the dressing file no longer places one
- **THEN** the check fails and names the level and the missing prop

#### Scenario: Another theme
- **WHEN** a level is shown in a theme that has no card for it
- **THEN** the level is playable and shows no name and no text

### Requirement: Order of the story
One file SHALL list the story levels in order and SHALL state whether the story is complete. Each listed level SHALL have a card in the theme that the file names for it, and each card SHALL be listed exactly once.

#### Scenario: Level without a card
- **WHEN** the order lists a level that has no card
- **THEN** the check fails and names the level

#### Scenario: Only the first world exists
- **WHEN** the order lists levels of Lantern Falls only and states that the story is not complete
- **THEN** the check passes

### Requirement: Story pictures
There SHALL be 3 opening pictures, 4 ending pictures and 2 variants, 2b and 3b, of the ending pictures 2 and 3. Each SHALL be one indexed PNG of 1,720 × 720 art pixels with a palette of its own of at most 256 entries. The numbers 0 to 23 SHALL keep their reserved roles, and a picture SHALL NOT use 1 to 12. A picture SHALL contain no letters, digits or words.

#### Scenario: Wrong size
- **WHEN** a picture is 1,720 × 719 pixels
- **THEN** the check fails and states both sizes

#### Scenario: Number of a walker
- **WHEN** a pixel of a picture uses number 5
- **THEN** the check fails and names the picture and the pixel

#### Scenario: Review of words
- **WHEN** a picture is reviewed for originality
- **THEN** its record also states that it contains no letters, digits or words

### Requirement: Ending pictures agree with play
In ending picture 3 the waiting Shiba SHALL lie with its chin on its paws and its eyes closed, as in the last frame of `walker.impact`. Pictures 2b and 3b SHALL show the same places in the same light as 2 and 3. They SHALL NOT show a gap in the row, a waiting Shiba or any other sign that somebody was lost.

#### Scenario: The player recognises the Shiba
- **WHEN** picture 3 is shown beside the last frame of `walker.impact` of the Shibas
- **THEN** both show a Shiba that lies with its chin on its paws

#### Scenario: Nobody is missing
- **WHEN** pictures 2b and 3b are reviewed
- **THEN** the row of Shibas is full in 2b, and the toymaker lifts a mug in 3b and winds nobody

### Requirement: Story pictures follow the library's rules
Story pictures SHALL have an asset record and an inventory entry. Colour cycling in them SHALL obey the library's rules for ranges, flashes and the still frame. The build SHALL keep their palette numbers, SHALL give the same bytes for the same sources, and SHALL stay within the library's time limit of 10 seconds for each command.

#### Scenario: Steam that flashes
- **WHEN** a range in a picture flashes four times in a second at the fastest cycling
- **THEN** the check fails and names the picture and the range

#### Scenario: No record
- **WHEN** a story picture has no asset record
- **THEN** the check fails and names the picture

### Requirement: Previews of cards and pictures
The preview command SHALL draw every story picture at its still frame and every card as the game shows it, from the packed files only.

#### Scenario: Longest text
- **WHEN** a card has a name of 24 characters and a text of 120 characters
- **THEN** its preview shows both in full inside the card
