# Spec Delta

## Purpose

Defines how music and effects are written down, turned into files that the game can play, and checked.

## ADDED Requirements

### Requirement: Notes are the source
Every sound SHALL come from a text file in the repository that states its instruments and notes. The build SHALL make the sound with the project's own synthesiser and SHALL NOT use recordings, instrument samples or a network. The same sources and the same tool version on the same machine SHALL give byte-identical files.

#### Scenario: Two builds
- **WHEN** the library is built twice in separate processes into two empty directories
- **THEN** both contain the same sound files with the same bytes

#### Scenario: Faulty note
- **WHEN** a source names an instrument that it does not define
- **THEN** the build fails, names the file and the instrument, and leaves the previous output unchanged

### Requirement: Original sound
Every sound SHALL be original. Its record SHALL state the author, the licence, and that no melody was taken from another work.

#### Scenario: Missing record
- **WHEN** a sound has no author or no licence in its record
- **THEN** the check fails and names the sound

### Requirement: Form of the files
Sound files SHALL be uncompressed, with 16 bits and 48,000 samples per second, music in stereo and effects in mono. A piece of music SHALL last 60 to 90 s and an effect at most 1.5 s. All sound files together SHALL take at most 20 MB.

#### Scenario: Effect too long
- **WHEN** an effect lasts 1.6 s
- **THEN** the check fails and states its length and the limit

### Requirement: Clean sound
No sample SHALL reach the largest or smallest value that the format can hold. No sound SHALL be silent throughout. An effect SHALL begin and end with a sample of at most 1% of full scale. Where music repeats, the step from the last sample to the first SHALL NOT be larger than the largest step between two neighbouring samples elsewhere in the piece.

#### Scenario: Too loud
- **WHEN** the notes of a source add up to more than the format can hold
- **THEN** the check fails and states the sound and the time of the first such sample

#### Scenario: Notes that ring at the end
- **WHEN** a note of the music still sounds at the end of the piece
- **THEN** the rest of it is heard at the beginning of the repeat
