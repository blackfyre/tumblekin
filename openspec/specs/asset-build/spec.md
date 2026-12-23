# asset-build Specification

## Purpose

Defines how art sources become the files that the game loads, that the result repeats exactly, and which faults stop the build before a broken asset reaches the game.

## Requirements

### Requirement: One local command
One command SHALL build every game-ready file from the sources, and one command SHALL run every check. Neither SHALL use a network, a window or a file outside the repository. On the target machine, each SHALL finish within 10 seconds for the complete library, measured with the tool already compiled.

#### Scenario: Offline build
- **WHEN** the build runs without a network connection
- **THEN** it completes and writes every game-ready file

### Requirement: Repeatable output
The same sources and the same tool version on the same machine SHALL give byte-identical output.

#### Scenario: Two builds
- **WHEN** the library is built twice in separate processes into two empty directories
- **THEN** the two directories contain the same file names and the same bytes

### Requirement: Failed builds leave no partial result
When a source is faulty, the build SHALL stop with a non-zero exit status, report the file and the reason, and leave the previous output unchanged.

#### Scenario: Faulty source
- **WHEN** one source cannot be read during a build and an earlier output exists
- **THEN** the build names the source and the earlier output is unchanged

### Requirement: Atlas pages
The shared assets, each theme and each walker set SHALL each be packed into at most 2 index pages of at most 4,096 × 4,096 pixels, with at least 1 transparent pixel around each frame.

#### Scenario: Too much art
- **WHEN** the frames do not fit in 2 pages
- **THEN** the build fails and states the space required

### Requirement: Palette numbers survive the build
Every packed pixel SHALL keep the palette number of its source pixel. The build SHALL NOT scale, filter, sort or recolour. It SHALL write index images once and one palette of 256 × 1 pixels for each colourway. For each walker set it SHALL write one palette of 12 × 1 pixels for each light, which the reader puts in numbers 1 to 12.

#### Scenario: Round trip
- **WHEN** a frame is read back from its atlas page
- **THEN** every palette number equals the one in the source

#### Scenario: Change of colourway
- **WHEN** only a colour in one colourway changes, and it is not the reference colourway
- **THEN** only that colourway's palette and previews differ in the output

### Requirement: Metadata
The build SHALL write versioned metadata. For each frame it SHALL state the asset, page, rectangle in art pixels and pivot. For each asset it SHALL state its art scale, the ticks per frame, what its frames are, whether it can be placed beside itself, and whether it may be mirrored. It SHALL also state every cycle range and the cycle time of the still frame, and for a theme the cells that each edge strip covers.

#### Scenario: Reader finds a frame
- **WHEN** a reader looks up an asset identifier and a frame number that exist
- **THEN** it obtains the page, rectangle and pivot without reading a source file

#### Scenario: Unknown version
- **WHEN** a reader meets a metadata version that it does not support
- **THEN** it refuses the file with a message that states both versions

### Requirement: Previews
The tool SHALL draw, for each colourway, a sheet of every asset, a palette sheet with the ranges marked, and a crowd of 100 walkers in mixed states at the game's scale, so that the art can be judged without the game. The crowd SHALL be drawn at the still frame and at 3 other cycle times. It SHALL also draw the whole sandbox level and one screen of it with the tool strip, and write one page that shows the cycling. All of these SHALL be drawn from the packed files only.

#### Scenario: Crowd preview
- **WHEN** the preview command runs
- **THEN** it writes 4 crowd images per colourway, each with exactly 100 walkers and every walker state at least once

#### Scenario: Previews need the packed files
- **WHEN** the preview command runs and the packed files do not exist
- **THEN** it fails with a message that names the build command

### Requirement: Previews of walker sets and the catapult
The level, the screen and the crowd SHALL show the walker set that the game uses. For each walker set the tool SHALL also draw every state and a crowd in every theme, and every state on plain ground. For each theme it SHALL draw the catapult at rest, half wound, loaded and released.

#### Scenario: Set that the game does not use
- **WHEN** the preview command runs and a set is marked as not used by the game
- **THEN** that set has its own pictures, and no walker of it is in the level, the screen or the page
