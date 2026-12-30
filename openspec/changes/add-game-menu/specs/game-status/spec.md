# Spec Delta

## Purpose

Defines how the game shows its own state when it is not simply playing: while it loads, when it cannot start, and when it runs slower than it should.

## ADDED Requirements

### Requirement: Window before loading
At start the game SHALL read its start options and settings, and then open its window. It SHALL NOT read a packed file, build a level or wait for an answer of the desktop before that. From the first picture on, every picture SHALL show the loading page, the problem page, the menu or a level.

#### Scenario: Slow disk
- **WHEN** reading the packed files is held up for 5 seconds
- **THEN** the window is open and shows the loading page during these 5 seconds

#### Scenario: Slow desktop
- **WHEN** the question about reduced motion gets no answer
- **THEN** the window opens without waiting for it, and the menu still appears

### Requirement: Loading page
The loading page SHALL name in words what is being loaded, and SHALL count the full seconds since loading began. The count SHALL go on while a single file takes long. Nothing else on the page SHALL change by itself, so it is the same with reduced motion. The page SHALL disappear as soon as loading ends, and SHALL NOT be held longer.

#### Scenario: Count goes on
- **WHEN** reading one sound file is held up for 5 seconds
- **THEN** the page shows "Loading the sound" and at least 4 different numbers of seconds in that time

#### Scenario: Reduced motion
- **WHEN** the system asks for reduced motion and loading takes 5 seconds
- **THEN** the page still counts, and only its text changes, at most once per second and once more for each new step

### Requirement: Leaving while the game loads
While the loading page is shown, Ctrl+Q, a click on "Quit (Ctrl+Q)" and closing the window SHALL end the game. Other input SHALL do nothing, and SHALL NOT act in the menu or the level that follows.

#### Scenario: Impatient player
- **WHEN** the player presses Enter 5 times while the game loads at the start
- **THEN** the menu appears with Play chosen, and no level has been started

#### Scenario: Quit
- **WHEN** loading is held up and the player clicks "Quit (Ctrl+Q)"
- **THEN** the game ends

### Requirement: Loading later on
When the player starts a level or opens a replay, the level or the loading page SHALL be shown at most 0.5 seconds later. No tick SHALL be simulated while the page is shown. The time spent loading SHALL NOT be made up in ticks.

#### Scenario: Slow level
- **WHEN** building a level is held up for 3 seconds
- **THEN** the loading page is shown at most 0.5 seconds after the choice, counts, and is followed by the level at tick 0

#### Scenario: Fast level
- **WHEN** a level is ready 0.1 seconds after the choice
- **THEN** no loading page is shown

### Requirement: Problem page
When a packed file of art or sound is missing, damaged or of an unsupported version, the game SHALL show a page in its window and no menu or level. The page SHALL say in plain words that the game cannot start, and what to do next. Below that, set apart as a detail, it SHALL name the file by its path inside the game's folder, and the reason. It SHALL NOT show a build command. The terminal SHALL get the detail and the build command.

#### Scenario: No packed files
- **WHEN** the game starts and the folder with the packed files does not exist
- **THEN** the window shows the problem page, with what to do next

#### Scenario: Damaged sound
- **WHEN** a packed sound file is shorter than its header states
- **THEN** the problem page names that file and the reason, and no path outside the game's folder

### Requirement: Use of the problem page
The problem page SHALL have one entry, Quit, already chosen. Enter, Escape, Ctrl+Q, a click on it and closing the window SHALL end the game, with an exit code that states a failure. The page SHALL stay until then.

#### Scenario: Keyboard alone or mouse alone
- **WHEN** the problem page is shown and the player presses Enter, or in another run clicks Quit
- **THEN** the game ends in both runs, with an exit code other than 0

### Requirement: Pages without the packed files
The loading page and the problem page SHALL need no packed file. Both SHALL be complete at 1280 × 400, 1920 × 1080 and 3440 × 1440, with text at a contrast of at least 4.5:1, a visible pointer, and no meaning in colour alone. They SHALL appear and disappear in a single step.

#### Scenario: Three sizes
- **WHEN** each page is drawn at the three sizes, without any packed file, and turned to grey
- **THEN** all its text and its entry are complete and can be read

### Requirement: Slow play is shown
The game SHALL compare the ticks that it simulated in each second of running play with 60. When there were fewer than 54 in 2 such seconds in a row, the game SHALL show the words "Running slow". They SHALL go when there were at least 57 in 3 such seconds in a row, or when a level starts. A single picture that lasts longer than 1 second SHALL count as 1 second. Time in a pause, in the menu, in the help and while loading SHALL NOT count.

#### Scenario: Too slow
- **WHEN** every picture takes 100 ms for 3 seconds of play
- **THEN** "Running slow" is shown

#### Scenario: Full speed at a low picture rate
- **WHEN** every picture takes 38 ms for 10 seconds of play
- **THEN** "Running slow" is not shown

#### Scenario: One hitch
- **WHEN** one picture takes 5 seconds and all others take 17 ms
- **THEN** "Running slow" is not shown

#### Scenario: At the limit
- **WHEN** seconds with 53 and with 58 ticks take turns for 20 seconds
- **THEN** the words do not appear

### Requirement: Slow play stays discreet
"Running slow" SHALL stand on a slip of its own at the right end of the line directly above the strip, where messages stand at the left. It SHALL NOT cover or move a count, a message or a control, and SHALL NOT blink, move or make a sound. It SHALL be readable without colour. The controls page SHALL explain it. It SHALL NOT enter the state hash or a recording.

#### Scenario: Beside a long message
- **WHEN** the words are shown together with the longest message at 1280 × 400 and at 1920 × 1080
- **THEN** both are complete and no control has moved

#### Scenario: Same result
- **WHEN** the same actions run at the same ticks, once at full speed and once so slowly that the words appear
- **THEN** the state hashes are equal at every tick and the recordings are byte-identical
