# Spec Delta

## Purpose

Defines when the game plays music and effects, how the player controls them, and what sound must never affect.

## ADDED Requirements

### Requirement: Music
The game SHALL play the music of the level's theme from the start of the level and SHALL repeat it without a gap. It SHALL go on while the game is paused, while the help is open and when the level is reset.

#### Scenario: Reset
- **WHEN** the player resets the level while music plays
- **THEN** the music goes on from where it is

### Requirement: Effects
The game SHALL have one effect for each of these: a skill is given or ended, something is refused, a walker enters, a crate is placed, water is poured, the player removes ground, a walker starts to float, the catapult fires, its arm breaks a crate, a walker is rescued, and a walker is lost. Each SHALL be handed to the sound output in the same frame in which its result is first shown. An action that is refused SHALL have the effect for refusals only.

#### Scenario: Rescue
- **WHEN** a walker reaches the exit
- **THEN** the effect for a rescue starts with the picture that shows the higher count

#### Scenario: Catapult not ready
- **WHEN** the player fires the catapult before it is wound
- **THEN** the effect for a refusal starts, and the effect for a throw does not

#### Scenario: Replay
- **WHEN** a replay is played
- **THEN** the actions and events in it have the same effects as in play

### Requirement: No flood of effects
The same effect SHALL start at most once in 0.1 s of real time, and at most 8 effects SHALL sound at once. Further ones SHALL be left out, unless "Important effects first" gives them a place, and SHALL NOT be played later. A walker that has started to float SHALL have that effect again only after it has stood on ground.

#### Scenario: Many at once
- **WHEN** 20 walkers are lost in the same tick
- **THEN** the effect for a loss starts once and the count rises by 20

#### Scenario: Bobbing walker
- **WHEN** a walker rises above the surface and sinks back several times without standing on ground
- **THEN** the effect for floating starts once

### Requirement: Important effects first
The effects for a rescue, a loss and a refusal SHALL have a higher rank than all others. When 8 effects sound and one of higher rank is to start, it SHALL replace the oldest one of lower rank. When all 8 are of higher rank, it SHALL be left out. Of the effects that are to start in the same frame, those of higher rank SHALL be taken first. The limit of 0.1 s SHALL hold for them as well.

#### Scenario: Rescue among many
- **WHEN** 8 effects of lower rank sound and a walker is rescued
- **THEN** the effect for a rescue starts in that frame, the oldest of the 8 stops, and 8 effects sound

#### Scenario: Lower rank
- **WHEN** 8 effects sound and a crate is placed
- **THEN** all 8 go on and the effect for a crate is left out

#### Scenario: Two rescues close together
- **WHEN** a second walker is rescued 0.05 s after the first
- **THEN** the effect for a rescue does not start again, and nothing is replaced

### Requirement: Volume and mute
The player SHALL be able to set the sound to full, quiet or off, and to switch the music on or off by itself, each with a key of its own. A change SHALL apply at once, also to what already sounds. The message SHALL name the new setting. The tool strip SHALL NOT have a button for sound or music. The option `--mute` SHALL start the game with the sound off.

#### Scenario: Mute while music plays
- **WHEN** the player sets the sound to off
- **THEN** music and effects are silent from the next frame, and the message says that the sound is off

#### Scenario: Effects without music
- **WHEN** the player switches the music off while the sound is full
- **THEN** the music is silent and effects are still heard

#### Scenario: Start without sound
- **WHEN** the game is started with `--mute`
- **THEN** nothing is heard until the player changes the sound

### Requirement: Nothing is only in the sound
Everything that a sound tells the player SHALL also be shown in the picture at the same time, by a count, a message, a sign or a visible change in the level.

#### Scenario: Play without sound
- **WHEN** each event that has an effect happens while the sound is off
- **THEN** the picture shows it in the same way as with sound

### Requirement: Sound does not affect the simulation
The simulation SHALL NOT depend on sound, read its state or wait for it. Recordings SHALL NOT hold the volume or any sound.

#### Scenario: Same inputs with and without sound
- **WHEN** the same inputs run once with full sound, once with the sound off and once without a sound device
- **THEN** the state hashes are equal at every tick and the recordings are byte-identical

#### Scenario: Crates that the simulation uses
- **WHEN** the dependencies of the simulation are listed
- **THEN** no crate for sound is among them

### Requirement: Sound may be missing
The game SHALL start and run without a working sound device. A packed sound file that is missing, damaged or outside the limits of its form SHALL be refused before it is played, with a message that names the file. The game SHALL then show no level.

#### Scenario: No sound device
- **WHEN** the game starts on a machine without a sound device
- **THEN** the level is shown and can be played

#### Scenario: Damaged file
- **WHEN** a packed sound file is shorter than its header states
- **THEN** the game shows no level, gives a message that names the file, and does not crash

### Requirement: Missing sound is said
When the game finds no working sound device, it SHALL say so in one message, once in each session, when the sound is first on. The message SHALL NOT replace another one that the player has not had time to read. The options page SHALL say it as well for as long as it holds, in words beside the sound setting. The settings for sound SHALL stay usable and SHALL be saved as usual. The message SHALL NOT stop play or ask for an answer.

#### Scenario: Start without a device
- **WHEN** the game starts on a machine without a sound device, with the sound on
- **THEN** the message is shown once, and it does not come again when the player starts another level or resets

#### Scenario: Options
- **WHEN** the player opens the options in that session
- **THEN** the page says that there is no sound device, and every setting can be changed

#### Scenario: Started with the sound off
- **WHEN** the game starts with `--mute` on a machine without a sound device, and the player later switches the sound on
- **THEN** the message is shown then and not before

#### Scenario: Device is there
- **WHEN** the game starts with a working sound device
- **THEN** neither the message nor the words on the options page are shown

### Requirement: Small cost
On the target machine, the thread that plays sound SHALL use at most 1% of one processor core over 60 s with music and 8 effects at once. While the sound is off, no music and no effect SHALL be mixed. The limit for a tick SHALL hold with sound as well.

#### Scenario: One minute at full sound
- **WHEN** the practice level runs for 60 s with music and 8 effects at once
- **THEN** the thread that plays sound has used at most 0.6 s of processor time
