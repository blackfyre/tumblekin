# Spec Delta

## MODIFIED Requirements

### Requirement: Volume and mute
The player SHALL be able to switch all sound on or off, and to set the volume of the music and of the effects separately, each by mouse and by keyboard. One key SHALL switch all sound. Another SHALL set the music volume to 0, and back to its last value above 0 in this session, or to 10 if there was none. A change SHALL apply from the next frame, also to what already sounds. The options page SHALL show all three values without depending on colour. When a key changes one during play, the message SHALL name the new value. The option `--mute` SHALL start the game with the sound off.

#### Scenario: Mute while music plays
- **WHEN** the player switches the sound off
- **THEN** music and effects are silent from the next frame, and the message says that the sound is off

#### Scenario: Effects without music
- **WHEN** the player sets the music volume to 0 while the sound is on
- **THEN** the music is silent and effects are still heard

#### Scenario: Music back by key
- **WHEN** the music volume is 4 and the player presses the key for music twice
- **THEN** the music volume is 0 and then 4

#### Scenario: Start without sound
- **WHEN** the game is started with `--mute`
- **THEN** nothing is heard until the player switches the sound on
