# Spec Delta

## Purpose

Defines what the world of Copper Coast shows, so that it matches the look that the boss chose and the story, and is never confused with something that affects play.

## ADDED Requirements

### Requirement: Island of Copper Coast
Copper Coast SHALL be a complete theme by the theme contract, with rock as its removable ground and blue blocks as ground that cannot be removed. Walkers SHALL enter by a balloon and leave by a castle gate, both within the drawing areas of the contract. Its two colourways SHALL be a sunset and `neon-night`.

#### Scenario: Level without scenery
- **WHEN** the practice level is shown in Copper Coast without a dressing file
- **THEN** ground, background, balloon, gate, catapult and strip are there, and nothing is cut off

#### Scenario: Digging Shiba
- **WHEN** 20 Shibas stand in a dug tunnel in the rock, in each colourway and in greyscale
- **THEN** the boss can count those that nobody covers

### Requirement: Shadow in the castle tower
The toymaker SHALL be shown only as a shadow, in the window of a castle tower that is scenery. Head and shoulders SHALL be at least 8 cells high. The coat, the bag and the spectacles on the forehead SHALL each be at least 2 art pixels thick. The shadow SHALL show no face, beard or age. The window SHALL NOT cycle, and its mean relative luminance SHALL be at most half that of the light in `portal.exit`.

#### Scenario: Recognised at real size
- **WHEN** the boss looks at the tower at real size
- **THEN** the boss can name the coat, the bag and the spectacles, or the prop is not accepted

#### Scenario: Tower without the toymaker
- **WHEN** a pixel outside the window differs between the tower with and without the shadow
- **THEN** the check fails and names both assets

### Requirement: Deckchair with a mug
The mug SHALL stand on the arm of the deckchair and SHALL be recognisable without movement. Its steam SHALL be two or three curls without separate dots. The chair SHALL be drawn behind walkers.

#### Scenario: Walker in front
- **WHEN** a walker stands at the same place as the deckchair
- **THEN** the whole walker is visible
