# Spec Delta

## Purpose

Defines when the game shows level names, short texts and story pictures, how the player controls them, and why they never delay, hide or change play.

## ADDED Requirements

### Requirement: Card before a story level
When the player opens a story level, the game SHALL show its card while the simulation stays at tick 0. The card SHALL stay until the player closes it, without a time limit. A level without a card SHALL start at once.

#### Scenario: Player waits
- **WHEN** a card has been shown for 10 minutes without input
- **THEN** the card is still shown and the simulation is at tick 0

#### Scenario: Sandbox
- **WHEN** the player opens the sandbox level
- **THEN** no card is shown and the level starts

### Requirement: Closing a card does nothing else
Enter, Space, Escape or a click outside the card's own controls SHALL close the card. That input SHALL NOT also act on the level or on a control.

#### Scenario: Click over a walker's place
- **WHEN** a skill is selected and the player closes the card with a click at a place where a walker will appear
- **THEN** the card closes and no action is recorded

### Requirement: A card appears once for each opening of a level
Resetting a level SHALL NOT show its card again. Opening the level again SHALL.

#### Scenario: Reset
- **WHEN** the player resets a story level
- **THEN** the level starts at tick 0 without a card

### Requirement: Name and text while paused
While a story level is paused, the game SHALL show its name and text at the top of the view. They SHALL NOT cover the tool strip, the counts or a message, and SHALL NOT take a click. They SHALL disappear when the player resumes or advances by one tick, until the next pause.

#### Scenario: Click through the text
- **WHEN** the game is paused and the player clicks on a walker that lies under the text
- **THEN** the walker receives the skill as if the text were not there

#### Scenario: Single step
- **WHEN** the player advances by one tick while paused
- **THEN** the name and text are no longer shown and the game remains paused

### Requirement: Opening pictures
The game SHALL show the three opening pictures in order before the card of the first story level, the first time that the player opens that level. It SHALL NOT show them before the sandbox. After the player has finished or skipped them, they SHALL NOT appear by themselves again, also after a restart of the game.

#### Scenario: First time
- **WHEN** the player opens the first story level and has never seen the opening
- **THEN** the three pictures are shown, then the card

#### Scenario: Skipped earlier
- **WHEN** the player skipped the opening, closed the game, starts it again and opens the first story level
- **THEN** the card is shown without the pictures

### Requirement: Ending pictures
The game SHALL show the ending when the player completes the last story level and has completed every other one, but only if the story's order states that the story is complete.

#### Scenario: Story not complete
- **WHEN** the player completes the last level of Lantern Falls while the story is marked as not complete
- **THEN** no ending picture is shown

#### Scenario: A level left out
- **WHEN** the player completes the last story level and has not completed an earlier one
- **THEN** no ending picture is shown

### Requirement: Everyone home
A story level counts as "everyone home" when one completed attempt rescued every walker that the level supplies. The best completed attempt SHALL count, so a later one SHALL NOT lower it. Attempts that were abandoned or reset, the sandbox and the playback of replays SHALL NOT count. The player lost nobody only when this holds for every story level.

#### Scenario: Better on a second attempt
- **WHEN** the player loses 3 walkers in a level and later completes it with every walker rescued
- **THEN** the level counts as everyone home

#### Scenario: Walker left behind
- **WHEN** a level is completed with no walker lost and one walker still blocking
- **THEN** the level does not count as everyone home

### Requirement: The ending is true for the player
A player for whom at least one story level does not count as everyone home SHALL see ending pictures 1, 2, 3 and 4. A player who lost nobody SHALL see 1, 2b, 3b and 4. The choice SHALL be made each time the ending is shown.

#### Scenario: Lost nobody
- **WHEN** the ending is shown and every story level counts as everyone home
- **THEN** pictures 1, 2b, 3b and 4 are shown in this order

#### Scenario: Lost one
- **WHEN** the ending is shown and one walker was not rescued in the best attempt of one level
- **THEN** pictures 1, 2, 3 and 4 are shown in this order

### Requirement: Picture controls
Enter, Space, the right arrow or a click SHALL show the next picture, the left arrow the previous one, and Escape SHALL leave the sequence. A picture SHALL NOT change by itself. Each command SHALL also have a control for the pointer, shown as a symbol without words, with at least 3:1 contrast against what lies behind it. One press SHALL have one effect, even when the key is held.

#### Scenario: Held key
- **WHEN** the player holds Enter for 2 seconds on the first picture
- **THEN** the second picture is shown and the third is not

#### Scenario: Back on the first picture
- **WHEN** the player presses the left arrow on the first picture
- **THEN** the first picture stays

#### Scenario: Only a keyboard
- **WHEN** the player uses only the keyboard
- **THEN** they can go on, go back and leave the sequence

### Requirement: See the pictures again
The card of the first story level SHALL offer the opening. The card of the last story level SHALL offer the ending once the player has seen it. Both SHALL work with the key P and with a control for the pointer, and SHALL return to the same card.

#### Scenario: Opening again
- **WHEN** the player chooses the opening on the first level's card and leaves it with Escape
- **THEN** the same card is shown and the simulation is at tick 0

#### Scenario: Ending not seen yet
- **WHEN** the player opens the last story level for the first time
- **THEN** its card does not offer the ending

### Requirement: Pictures fill the screen without distortion
A picture SHALL be enlarged by the largest whole number that fits the window, without smoothing, and centred on one plain colour. When the window is smaller than the picture, it SHALL be shown at its own size, centred and cut at the edges. On the target machine it SHALL appear within 0.5 seconds of the player's input.

#### Scenario: Target display
- **WHEN** a picture is shown at 3440 × 1440
- **THEN** every art pixel covers 2 × 2 screen pixels and no margin is visible

### Requirement: Story display does not affect the simulation
Cards and pictures SHALL NOT be read by the simulation, recorded in a replay or shown during playback. A run without a window SHALL need neither.

#### Scenario: With and without a card
- **WHEN** the same inputs run in a level with a card and in the same level without one
- **THEN** the state hashes are equal at every tick

#### Scenario: Playback
- **WHEN** a replay of a story level is played back
- **THEN** no card and no picture is shown

### Requirement: Reduced motion
Pictures and cards SHALL change at once, without a fade, a pan or a zoom. When the system asks for reduced motion or cycling is off, each picture SHALL hold its still frame, which SHALL show everything that the picture tells.

#### Scenario: Reduced motion
- **WHEN** the opening is shown on a system that asks for reduced motion
- **THEN** no pixel of a picture changes until the player goes on

### Requirement: Memory of what was seen
The game SHALL keep whether the opening and the ending were seen in one local file of at most 4 KiB, written so that a failure leaves the earlier file whole. If the file is missing, damaged, too large or from an unknown version, the game SHALL treat both as not seen and keep running. If it cannot be written, the game SHALL report this and keep running.

#### Scenario: Damaged file
- **WHEN** the file contains random bytes and the player opens the first story level
- **THEN** the opening is shown and the game does not stop

#### Scenario: No room on the disk
- **WHEN** the file cannot be written after the opening
- **THEN** the game shows a message, starts the level and leaves the earlier file unchanged

### Requirement: Show one part directly
A start option SHALL show the opening, either form of the ending, or one level's card, without playing and without changing what the game remembers.

#### Scenario: Judge the ending
- **WHEN** the game is started with the option for the ending of a player who lost nobody
- **THEN** pictures 1, 2b, 3b and 4 are shown and the file of what was seen does not change

#### Scenario: Unknown level
- **WHEN** the option names a level without a card
- **THEN** the game exits with a message that lists the levels that have one
