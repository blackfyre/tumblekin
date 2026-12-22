# Spec Delta

## Purpose

Defines how art sources become the files that the game loads, that the result repeats exactly, and which faults stop the build before a broken asset reaches the game.

## ADDED Requirements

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
Sprites, icons and cursors SHALL be packed into pages of at most 4,096 × 4,096 pixels, with at least 2 empty or repeated-edge pixels around each frame. Each density SHALL use at most 2 pages per colourway.

#### Scenario: Neighbouring frames
- **WHEN** a frame is drawn at 0.7 times its stored size with smooth filtering
- **THEN** no pixel of another frame is visible at its border

#### Scenario: Too much art
- **WHEN** the frames do not fit in 2 pages
- **THEN** the build fails and states the density and the space required

### Requirement: Same layout for every colourway
For one density, every colourway SHALL place every frame at the same position, so that one metadata file serves all colourways.

#### Scenario: Change of colourway
- **WHEN** the game replaces the pages of one colourway with those of another
- **THEN** every frame position in the metadata stays valid

### Requirement: Metadata
The build SHALL write one versioned metadata file per density. For each frame it SHALL state the asset, page, rectangle in pixels, size in cells and pivot in cells. For each asset it SHALL state the ticks per frame, whether it repeats, and whether it may be mirrored.

#### Scenario: Reader finds a frame
- **WHEN** a reader looks up an asset identifier and a frame number that exist
- **THEN** it obtains the page, rectangle, size and pivot without reading a source file

#### Scenario: Unknown version
- **WHEN** a reader meets a metadata version that it does not support
- **THEN** it refuses the file with a message that states both versions

### Requirement: Previews
The tool SHALL draw, for each colourway, a sheet of every asset and a crowd of 100 walkers in mixed states at 2.8 pixels per cell, so that the art can be judged without the game.

#### Scenario: Crowd preview
- **WHEN** the preview command runs
- **THEN** it writes one crowd image per colourway with exactly 100 walkers and every walker state at least once
