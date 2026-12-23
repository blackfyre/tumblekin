# input-replay Specification

## Purpose

Defines how a play session is recorded and played back exactly, so that faults can be reproduced and levels can be tested automatically.

## Requirements

### Requirement: Recording
The game SHALL record every player action that affects the simulation with its tick number, together with the level, seed and build identity, and SHALL let the player save the recording to a local file.

#### Scenario: Save a session
- **WHEN** the player saves a replay
- **THEN** a local file is written and nothing is sent over a network

#### Scenario: Save fails
- **WHEN** the file cannot be written
- **THEN** the game reports the reason, keeps running and leaves any existing file unchanged

### Requirement: Exact playback
Playing a recording with the same build on the same machine SHALL reproduce the original simulation state at every tick.

#### Scenario: Compare with the original
- **WHEN** a session of 3,600 ticks is recorded and played back in a new process
- **THEN** the state hashes are equal at every tick

### Requirement: Opening a replay keeps the session
Before a replay replaces a session with actions of the player that are in no file yet, the game SHALL save that session as a new file and say so. When this fails, the replay SHALL NOT open, and the session SHALL go on.

#### Scenario: Session with new actions
- **WHEN** the player acts and then opens the newest replay
- **THEN** the session is saved under a new name, the message names the file, and the replay that was the newest before plays

#### Scenario: Session cannot be saved
- **WHEN** the file cannot be written
- **THEN** the game states the reason, and the session goes on unchanged

### Requirement: Playback of unsuitable files
The game SHALL refuse a damaged replay or one from a different build with a clear message, and SHALL NOT crash or use unbounded memory.

#### Scenario: Different build
- **WHEN** the player opens a replay from another build
- **THEN** the game states that the replay belongs to another build and does not play it

#### Scenario: Damaged file
- **WHEN** the player opens a shortened, altered or oversized file
- **THEN** the game refuses it with a message and keeps running

### Requirement: Automated level check
The project SHALL include an automated test that plays recorded inputs without a window and proves that walkers can reach the sandbox's exit.

#### Scenario: Known solution
- **WHEN** the test plays the stored solution for the sandbox level
- **THEN** at least 10 walkers are rescued

#### Scenario: Level made unsolvable
- **WHEN** the exit is enclosed by ground that cannot be removed
- **THEN** the same test fails
