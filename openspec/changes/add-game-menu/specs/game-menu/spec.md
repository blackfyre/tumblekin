# Spec Delta

## Purpose

Defines the menu of the game: when it appears, what it offers, how it is used with each device, and why it never affects play.

## ADDED Requirements

### Requirement: Menu at the start
Without a start option that names a level, a mode or a replay, the game SHALL open the practice level at tick 0 with the menu over it. The menu SHALL show the title "Tumblekin: Back by Morning" and these entries: Play, Levels, Options, Controls, Play the newest replay, Quit. Once `saved-games` is built, Saved games SHALL stand after Levels, here and in the menu during a level. Play SHALL be chosen. No tick SHALL be simulated before the player starts a level or a replay or loads a saved game.

#### Scenario: First start
- **WHEN** the game starts without options and without a settings file, and the player waits 60 seconds
- **THEN** the menu is shown with Play chosen, and the simulation is at tick 0

#### Scenario: Play
- **WHEN** the player presses Enter
- **THEN** the menu closes and the practice level runs from tick 0

#### Scenario: Escape at the start
- **WHEN** the player presses Escape on the first page before a level has been started
- **THEN** the menu stays

### Requirement: Start past the menu
A start option that names a level, a mode or a replay SHALL open it without the menu. `--level sandbox` SHALL name the practice level. Options that only change a setting SHALL NOT skip the menu. When a replay named at the start cannot be opened, the game SHALL show the menu with the reason.

#### Scenario: Level named
- **WHEN** the game is started with `--level sandbox`
- **THEN** the practice level runs, and no menu is shown

#### Scenario: Setting only
- **WHEN** the game is started with `--window`
- **THEN** the menu is shown in a window

#### Scenario: Damaged replay
- **WHEN** the game is started with a damaged replay
- **THEN** the menu is shown, and it states why the replay was refused

### Requirement: Menu during a level
During a level the menu SHALL show the name of the level and these entries: Back to the level, Start again, Levels, Options, Controls, Save a replay, Play the newest replay, Quit. Start again and both entries for replays SHALL do the same as their keys. After Start again, and when a replay opens, the menu SHALL close. The result of saving, and every refusal, SHALL be shown on the page.

#### Scenario: Save fails
- **WHEN** the player chooses Save a replay and the file cannot be written
- **THEN** the page shows the reason and the menu stays open

#### Scenario: No replay
- **WHEN** the player chooses Play the newest replay and there is none
- **THEN** the page says so and the menu stays open

### Requirement: Opening the menu
Escape SHALL do the first of these that applies: go back one page of the menu, close the help, stop a replay, put away the tool or the chosen walker, open the menu. The tool strip SHALL have a button that opens the menu at any time. The menu SHALL open at most once in 0.4 seconds of real time.

#### Scenario: Tool in hand
- **WHEN** a tool is selected and the player presses Escape twice, 0.5 seconds apart
- **THEN** the first press puts the tool away and the second opens the menu

#### Scenario: During a replay
- **WHEN** a replay plays and the player clicks the menu button
- **THEN** the menu opens, and the replay goes on from the same tick when it closes

#### Scenario: Fast presses
- **WHEN** Escape is pressed 20 times in one second
- **THEN** the menu opens at most 3 times in that second

### Requirement: Levels page
The page SHALL list every level that the build offers to players: the practice level first, then each trial level by the name of its skill. It SHALL mark the open one in words. It SHALL NOT show locks, scores or progress. Choosing an entry SHALL close the menu and start that level at tick 0.

#### Scenario: Another level
- **WHEN** the player chooses a trial level during the practice level
- **THEN** the trial level runs from tick 0, and Start again starts the trial level again

#### Scenario: Only the practice level
- **WHEN** the build has no trial level
- **THEN** the page lists the practice level and nothing else

### Requirement: Controls page
Controls SHALL open the help page. Closing a help page that was opened from the menu SHALL lead back to the menu.

#### Scenario: Back from the help
- **WHEN** the player opens Controls from the menu and presses Escape
- **THEN** the menu is shown with Controls chosen, and no tick has been simulated

### Requirement: Play stands still under the menu
While the menu is open, no tick SHALL be simulated, the view SHALL NOT scroll, and no input SHALL become an action. Missed ticks SHALL NOT be made up. A pause of the player's own SHALL stay after the menu closes. The input that closes the menu SHALL NOT act in the level, also while it is still held.

#### Scenario: Long stay
- **WHEN** the menu is open for 60 seconds and then closes
- **THEN** the simulation goes on from the same tick, with no more ticks in the next second than usual

#### Scenario: Enter still held
- **WHEN** the tool for water is selected, the player closes the menu with Enter and holds the key for 2 seconds
- **THEN** no water is poured

#### Scenario: Paused before
- **WHEN** the player pauses, opens the menu and closes it
- **THEN** the game is still paused

### Requirement: Menu does not affect the simulation
The state hash and recordings SHALL NOT contain the menu, its pages or a setting.

#### Scenario: Same actions with and without the menu
- **WHEN** the same actions are given at the same ticks, once without the menu and once with the menu opened 5 times and every setting changed
- **THEN** the state hashes are equal at every tick and the recordings are byte-identical

### Requirement: Use by keyboard alone and by mouse alone
Up and Down SHALL choose an entry and go round at both ends. Enter SHALL use it. Left and Right SHALL change a value, and Enter SHALL also change a value that has only two. One press SHALL have one effect, also when the key is held. The pointer SHALL choose an entry when it moves onto it, and a click SHALL use it. A volume SHALL have a target for less and one for more. Each page but the first SHALL have an entry that leads back. A click beside the entries SHALL do nothing.

#### Scenario: Keyboard only
- **WHEN** the player uses only the keyboard, from the start of the game
- **THEN** they can start each level, change each setting in both directions, open the controls, save and open a replay, and quit

#### Scenario: Mouse only
- **WHEN** the player uses only the mouse, from the start of the game
- **THEN** they can do the same, and can open the menu during a level

#### Scenario: Pointer at rest
- **WHEN** the pointer rests on one entry and the player presses Down
- **THEN** the next entry is chosen and stays chosen until the pointer moves

### Requirement: Other keys in the menu
The keys that change a setting, the key for the help and Ctrl+Q SHALL work while a page of the menu is open. Every other key SHALL do nothing.

#### Scenario: Key of a tool
- **WHEN** the player presses 4 and Space on a page of the menu and then closes it
- **THEN** no walker has entered and the game is not paused

### Requirement: Readable pages
An entry SHALL be at least 24 art pixels high. Text SHALL have a contrast of at least 4.5:1 against the page in each colourway. The chosen entry, an unavailable entry and every value SHALL be recognisable without colour. An unavailable entry SHALL say why. In a picture at least 320 art pixels high, each page with up to 10 entries SHALL be shown completely. In a lower picture the list SHALL move so that the chosen entry is complete, and a row at each cut end SHALL lead further with a click.

#### Scenario: Three sizes
- **WHEN** each page is shown at 1280 × 400, 1920 × 1080 and 3440 × 1440
- **THEN** every entry, value and message is complete and nothing overlaps

#### Scenario: In grey
- **WHEN** the options page is turned to grey
- **THEN** the chosen entry and each value can be told

#### Scenario: Very low window
- **WHEN** a page with 10 entries is shown at 3440 × 400
- **THEN** every entry can be reached and used, by keyboard alone and by mouse alone

### Requirement: Calm pages
Pages SHALL appear and disappear in a single step, without movement, fading or blinking. They SHALL use only palette entries that do not cycle.

#### Scenario: Page at rest
- **WHEN** a page is open for 10 seconds without input, with moving colours on
- **THEN** no pixel of the page changes

### Requirement: Controls that the menu takes over
The tool strip SHALL have buttons for pausing, going on, one tick, starting again and the menu. It SHALL NOT have buttons for replays or sound. Their keys SHALL keep working during play.

#### Scenario: Strip at 1920 × 1080
- **WHEN** the strip is laid out for 1920 × 1080 with 10 skills, 6 tools and these 5 controls
- **THEN** it has two rows, and nothing overlaps or is cut off

#### Scenario: Replay by key
- **WHEN** the player presses F5 during play
- **THEN** the replay is saved and the strip's message names the file
