# Spec Delta

## Purpose

Defines how the player keeps a level in play and goes on with it later, and what protects saved games and the running level from faults.

## ADDED Requirements

### Requirement: Eight slots
The page Saved games SHALL show 8 slots. A used slot SHALL show its number, the level, the mode where a level has more than one, the time played in minutes and seconds, the number of rescued walkers, and how long ago it was saved. Time played SHALL be the number of ticks divided by 60 per second. An empty slot SHALL say that it is empty. Until "Saved games last from the first beta" applies, the page SHALL say that saved games may not work in a later version.

#### Scenario: Entry
- **WHEN** the practice level is saved in slot 1 after 45,240 ticks with 14 walkers rescued, and the page is opened 3 days later
- **THEN** slot 1 shows the practice level, 12:34, 14 rescued and 3 days

#### Scenario: Clock set back
- **WHEN** the system's clock is earlier than the time of saving
- **THEN** the slot shows "just now", and the game does not stop

### Requirement: Saving
Choosing an empty slot during a level SHALL save the level in play at its present tick, with every action that waits for the next tick. Saving SHALL NOT advance or change the simulation. It SHALL be refused, with the reason, while no level has been started and while a replay plays. When saving fails, the page SHALL state the reason, every existing file SHALL stay unchanged, and the level SHALL go on.

#### Scenario: Planned while paused
- **WHEN** the player pauses, gives a skill, saves, loads and goes on
- **THEN** the walker starts the skill in the first tick after loading

#### Scenario: No room on the disk
- **WHEN** the file cannot be written
- **THEN** the page states the reason, and all 8 slots are as before

### Requirement: Replace and delete
Choosing a used slot SHALL offer Load, Replace, Delete and Back. Replace and Delete SHALL each ask once more, with "No" chosen. Replace SHALL keep the old file until the new one is complete.

#### Scenario: Pressed too fast
- **WHEN** the player chooses Delete and presses Enter once more
- **THEN** nothing is deleted

#### Scenario: Replace fails
- **WHEN** the player confirms Replace and the file cannot be written
- **THEN** the old saved game can still be loaded

### Requirement: Loading
In the build that made it, a saved game SHALL load to the state at the moment of saving, with an equal state hash, and SHALL go on exactly as the saved session would have. The running level SHALL be replaced only when loading has succeeded. Then the menu SHALL close and the game SHALL be paused.

#### Scenario: Goes on exactly
- **WHEN** a session is saved, loaded in a new process of the same build, and the same 3,600 ticks of actions follow in both
- **THEN** the state hashes are equal at every tick, with 1, 4 and 16 threads

#### Scenario: Picture after loading
- **WHEN** a level is saved after digging has made a lantern post disappear, and is then loaded
- **THEN** the post is not in the picture

#### Scenario: Replay afterwards
- **WHEN** the player loads a saved game in the build that made it, plays on and saves a replay
- **THEN** the replay holds the whole session from tick 0 and plays with equal state hashes

### Requirement: Size and time
On the target machine, a saved game of the reference scene with 100 walkers, 30 crates and 5,000 particles SHALL load within 2 seconds and take at most 8 MB, whatever the time played.

#### Scenario: Long session
- **WHEN** the reference scene is saved after 18,000 ticks and loaded
- **THEN** it is ready within 2 seconds, and its file is at most 8 MB

### Requirement: Saved games last from the first beta
Every file SHALL state the number of its format. Every version from the first beta on SHALL load the saved games of the first beta and of every version between. The first beta SHALL NOT be released before this is proven.

#### Scenario: Older file
- **WHEN** a version loads a stored sample file of each earlier version from the first beta on
- **THEN** each loads, and its counts and positions equal those stated for the sample

### Requirement: State after loading in a later version
The ground, all counts, the supply, and the position and state of every walker, crate and particle SHALL be those of the file. A field that the file does not have SHALL get a stated default. The level SHALL go on from there under the rules of the later version. It need not go on exactly as in the version that saved it.

#### Scenario: Missing field
- **WHEN** a file from before Swim existed is loaded
- **THEN** it loads, and no walker can swim

#### Scenario: Level changed since
- **WHEN** the ground of a level has changed since the file was saved
- **THEN** the level is played with the ground of the file, and Start again starts it in its present form

#### Scenario: Physics library updated
- **WHEN** the file was written with an earlier version of the physics library
- **THEN** it loads, and in the next 60 ticks no walker is lost that stood on ground at rest

#### Scenario: Replay of a session from another version
- **WHEN** the player loads a saved game of an earlier version and saves a replay
- **THEN** the game refuses it and says why

### Requirement: Unsuitable saved games
A slot whose file is damaged, larger than 8 MB or from a newer version SHALL say so and SHALL NOT offer Load. The same SHALL hold for a file of an earlier version that the game cannot read, which only a version before the first beta can have made. The slot SHALL still offer Replace and Delete. The game SHALL NOT change or remove such a file by itself.

#### Scenario: Newer file
- **WHEN** the player opens the page with a version older than the file
- **THEN** the slot says that a newer version made it, and its file is unchanged

#### Scenario: Shortened file
- **WHEN** a file is cut in half
- **THEN** its slot says that it is damaged, and the other slots work

### Requirement: Faulty files do no harm
When the build that made a file reaches another state hash than the stored one, the game SHALL refuse the saved game and keep the running level. No file SHALL make the game crash or use unbounded memory.

#### Scenario: Different result
- **WHEN** the build that made the file loads it and the stored state hash does not equal the one reached
- **THEN** the game says that this saved game cannot be restored, and the running level goes on

### Requirement: Saved games stay local
Saved games SHALL be 8 files in the folder `tumblekin/saves` beside the folder for replays. Playing the newest replay SHALL NOT open one. They SHALL hold no name or path of the player, and nothing SHALL be sent over a network.

#### Scenario: Newest file is a saved game
- **WHEN** the player saves a replay, then a game, and then plays the newest replay
- **THEN** the replay opens
