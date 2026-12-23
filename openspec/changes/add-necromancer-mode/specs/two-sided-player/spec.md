# Spec Delta

## Purpose

Defines the second mode of the practice level, in which the player has a light and a dark side, and what the dark side costs.

## ADDED Requirements

### Requirement: A second mode
The practice level SHALL be offered in two modes: the first as `add-sandbox-level` and `add-skills-and-supply` define it, and a second one in which the player has two sides. The first mode SHALL NOT change. The second mode SHALL NOT be offered in trial levels. A replay SHALL store its mode.

#### Scenario: Change of mode
- **WHEN** the player starts the practice level in the other mode
- **THEN** the level starts from its beginning in that mode, on the light side, with an empty meter

#### Scenario: First mode unchanged
- **WHEN** the same actions, with all ten skills and Clear all, are given in the first mode before and after this change is built
- **THEN** no remains, meter, side or raised walker appears, and the state hashes are equal at every tick

#### Scenario: Trial level
- **WHEN** the player uses the control for the other mode in a trial level
- **THEN** the level goes on, and the game says that only the practice level has this mode

#### Scenario: Start options that do not fit
- **WHEN** the game is started with the option for the second mode and with the name of a trial level
- **THEN** it exits with a message that says why, and shows no level

#### Scenario: Replay of the second mode
- **WHEN** a replay of the second mode is opened while the first mode is running
- **THEN** it plays in the second mode, with equal state hashes at every tick

### Requirement: Two sides
On the light side the player SHALL have Dig, Bridge, Block, Swim, Soft landing, Tunnel, Climb, Jump, Gather and Push. On the dark side the player SHALL have raise, burst and wall. The tools of the level and Clear all SHALL work on both sides. The player SHALL be able to change sides, at most once in 30 ticks, unless the meter holds them. A change SHALL NOT affect what a walker does or has learnt.

#### Scenario: Change of side
- **WHEN** one walker digs, one gathers and one swims, and the player changes from the light to the dark side
- **THEN** the ten light skills are replaced by the three dark ones, and all three walkers go on

#### Scenario: Skill of the other side
- **WHEN** a skill of the side that is not active is given, or used to end a block, a gathering or a wall
- **THEN** nothing changes and the game shows that it was refused

#### Scenario: Tools on the dark side
- **WHEN** the player spawns a walker, places a crate, pours, removes ground, fires and uses Clear all twice on the dark side
- **THEN** each is accepted as on the light side

### Requirement: Dark skills have no number
Dark skills SHALL be limited only by the remains and raised walkers in the level and by the meter. Their buttons SHALL NOT show a number.

#### Scenario: Many uses
- **WHEN** the player uses dark skills 40 times, each time on something that can accept them
- **THEN** none is refused, and no button of the dark side shows a number

### Requirement: The meter
Raise SHALL add 20, burst 25 and wall 15 to a meter from 0 to 100, also while the player is held. The added amount SHALL arrive at 10 per second. On the light side, while nothing is arriving, the meter SHALL fall by 1 per second. On the dark side it SHALL NOT fall unless the player is held. A refused skill SHALL add nothing. Chance SHALL NOT play a part.

#### Scenario: Slow arrival
- **WHEN** the player bursts remains with an empty meter
- **THEN** the meter shows 25 as coming at once, and has reached 25 after 150 ticks

#### Scenario: Recovery
- **WHEN** the meter stands at 25 and the player stays on the light side for 25 seconds without a dark skill
- **THEN** the meter is empty

#### Scenario: Staying on the dark side
- **WHEN** the meter stands at 25 and the player stays on the dark side for 25 seconds without a dark skill
- **THEN** the meter still stands at 25

### Requirement: Held on the dark side
When the meter reaches 100, the player SHALL be on the dark side and SHALL NOT be able to leave it. While the player is held, the meter SHALL fall by 2.5 per second, and what is coming SHALL go on arriving as far as the meter has room for it. None of it SHALL be dropped. The hold SHALL end when the meter stands at 50 and nothing is coming.

#### Scenario: Nothing more is used
- **WHEN** the meter reaches 100 with nothing still coming, and the player uses no dark skill
- **THEN** the player is held for 1,200 ticks, the meter then stands at 50, and the player can leave

#### Scenario: One more
- **WHEN** the player bursts remains once during such a hold
- **THEN** the player is held for 1,800 ticks

#### Scenario: Turned against their will
- **WHEN** 90 has arrived, 20 more is coming, and the player goes back to the light side
- **THEN** the player is turned to the dark side in the tick in which the meter reaches 100, and is held for 1,440 ticks

#### Scenario: Trying to leave
- **WHEN** the player tries to change sides while held
- **THEN** nothing changes, and the game shows for how many more seconds they are held

### Requirement: Seen before it is used
While a dark skill is selected and points at something that would accept it, the meter SHALL show what the skill would add, and SHALL say when that would fill the meter. For burst, the game SHALL also show the ground that would be removed and mark every living walker that stands on it. This SHALL NOT change the simulation.

#### Scenario: Living walkers on the ground
- **WHEN** burst points at remains, and 3 living walkers stand on the ground that it would remove and 2 stand outside it
- **THEN** exactly the 3 are marked, also in a greyscale picture

#### Scenario: The one that fills the meter
- **WHEN** the meter stands at 80 with nothing coming, and raise points at remains
- **THEN** the game says before the click that this fills the meter

### Requirement: The side is visible
The active side SHALL be shown by the colours of the level, by the pictures of the skills and by a word. The meter SHALL show what has arrived, what is coming and whether the player is held. None of this SHALL depend on colour alone.

#### Scenario: In grey
- **WHEN** a screenshot of each side, with a half-full meter and an amount still coming, is turned to grey
- **THEN** the side, the amount that has arrived and the amount that is coming can be told apart

#### Scenario: Fast changes
- **WHEN** the player presses the control for changing sides 10 times in one second
- **THEN** the colours change at most twice in that second

### Requirement: Words of the mode
In its texts the game SHALL call the light side "Lamp", the dark side "Moon", the meter "Owed", remains "Key", a raised walker "Echo", raise "Wake", burst "Crumble" and wall "Stay". No text SHALL use the word "necromancer" or say that the player is the toymaker.

#### Scenario: Texts of the second mode
- **WHEN** all texts that the game can show in the second mode are listed
- **THEN** each of the eight things has its word, and none is called by its working name, "necromancer" or the toymaker

### Requirement: The strip in the second mode
In the second mode the tool strip SHALL also hold a button for changing sides and the meter, and SHALL have at most two rows in a picture 960 art pixels wide or wider. The dark skills SHALL take the first three places of the skills. No tool SHALL change its place when the side changes.

#### Scenario: Both sides at 1920 × 1080
- **WHEN** the strip is laid out for 1920 × 1080 on the light side and on the dark side
- **THEN** it has two rows on both, nothing overlaps or is cut off, and every tool has the same place on both

#### Scenario: First mode
- **WHEN** the strip is laid out for 3440 × 1440 in the first mode
- **THEN** it has one row, without a button for the side and without a meter
