# Spec Delta

## Purpose

Defines which settings the player has, their defaults, when they take effect, and how they are kept between sessions.

## ADDED Requirements

### Requirement: Settings on offer
The options page SHALL offer exactly these settings: sound (on or off, default on), music volume and effects volume (0 to 10, default 10), screen (full screen or window, default full screen), moving colours (on or off, default on) and colours (the colourways of the theme, default the first one). Each SHALL show its value in words or digits, and its key where it has one. A change SHALL take effect from the next frame, without a restart. A change by key SHALL be the same as one on the page.

#### Scenario: Defaults
- **WHEN** the game starts without a settings file on a system that does not ask for reduced motion
- **THEN** the page shows sound on, music 10, effects 10, full screen, moving colours on, and dusk

#### Scenario: Changed by key
- **WHEN** the player presses the key for moving colours during play and then opens the options
- **THEN** the page shows the new value

### Requirement: Volumes
A volume of n SHALL multiply the samples of its sounds by (n ÷ 10)². Music volume SHALL apply to music only and effects volume to effects only. When the effects volume changes on the page, the effect for a skill SHALL be heard once at the new volume.

#### Scenario: Half
- **WHEN** the music volume is 5 and the effects volume is 10
- **THEN** music is played with a factor of 0.25 and effects with a factor of 1

#### Scenario: Sound is off
- **WHEN** the sound is off and the player changes the effects volume
- **THEN** the page shows the new value and nothing is heard

### Requirement: Reduced motion wins at the start
When the system asks for reduced motion, the game SHALL start with moving colours off, whatever is saved. The options page SHALL then say that the system asked for it. The player SHALL be able to switch them on for the session. What the system asked for SHALL NOT be saved as the player's choice.

#### Scenario: Saved as on
- **WHEN** "on" is saved and the game starts on a system that asks for reduced motion
- **THEN** ranges that time moves stand still

#### Scenario: Request withdrawn
- **WHEN** the game ran once with such a request, the player changed nothing, and the system no longer asks
- **THEN** the next start has moving colours on

### Requirement: Settings are kept
A setting that the player changes SHALL be saved within 1 second, in one local file with a version number. The file SHALL be `tumblekin/settings.json` in the folder that `XDG_CONFIG_HOME` names, or in `~/.config`, and on Windows in the folder that `LOCALAPPDATA` names. It SHALL hold only settings that the player has changed, and no name, path, time or other data about the player. Nothing SHALL be sent over a network.

#### Scenario: Next start
- **WHEN** the player sets music to 3 and moonlight, quits and starts again
- **THEN** music is 3, the colours are moonlight, and all other settings have their defaults

#### Scenario: Nothing changed
- **WHEN** the player starts the game, plays and quits without changing a setting
- **THEN** no settings file has been written

### Requirement: Start options win
`--window`, `--still` and `--mute` SHALL win over saved settings for that session and SHALL NOT be saved. When the player changes the same setting during the session, the new value SHALL apply and be saved.

#### Scenario: Muted once
- **WHEN** sound is saved as on, the game is started with `--mute`, and the player changes only the music volume and quits
- **THEN** the session had no sound, and the next start without the option has sound

### Requirement: Unsuitable settings file
A missing file SHALL give the defaults without a message. A file that is damaged, larger than 4 KiB or from a newer version SHALL give the defaults with a message. The game SHALL NOT read more than 4 KiB and 1 byte of it. Before the game writes a new file in its place, it SHALL rename the old one to `settings-old.json`. When a single value is outside its limits, only that setting SHALL get its default.

#### Scenario: Damaged file
- **WHEN** the file holds random bytes
- **THEN** the game starts with the defaults, says that the settings could not be read, and leaves the file unchanged

#### Scenario: Newer file
- **WHEN** the file has a newer version and the player changes a setting
- **THEN** the newer file is kept as `settings-old.json`, byte for byte, and the change is saved

#### Scenario: One bad value
- **WHEN** the file is valid but states a music volume of 11 and moonlight
- **THEN** the music volume is 10 and the colours are moonlight

### Requirement: Saving may fail
When settings cannot be saved, or no folder for them is known, the game SHALL say so, apply the change for the session, keep running and leave any existing file unchanged.

#### Scenario: Folder is read-only
- **WHEN** the file cannot be written and the player selects a window
- **THEN** the game changes to a window and states that the setting was not saved
