# sandbox-level Specification

## Purpose

Defines the first playable level: a place to try every skill and physical system freely, without a win or loss.

## Requirements

### Requirement: Sandbox contents
The sandbox level SHALL contain a hatch, an exit, removable ground, ground that cannot be removed, a pool, a catapult and crates. It SHALL NOT end by itself.

#### Scenario: All walkers gone
- **WHEN** every walker has been rescued or lost
- **THEN** the level keeps running and the player can spawn more

#### Scenario: A normal shot
- **WHEN** walkers in the bucket of the catapult are thrown without any other help
- **THEN** most of them land behind the pool, and none dies

#### Scenario: Drop from the ledge
- **WHEN** a walker from the hatch walks off the ledge
- **THEN** it dies, unless it lands on two heavy crates stacked where it comes down, or falls through a hole dug in the ledge onto the higher ground below

#### Scenario: Deadly drop
- **WHEN** a walker walks into the gap before the exit
- **THEN** it dies, and walkers that a bridge leads over the gap reach the exit

#### Scenario: Bridge over the gap
- **WHEN** a walker starts a bridge 785, 795 or 804 cells from the left edge of the level, and another follows it
- **THEN** both reach the exit

### Requirement: Sandbox tools
The player SHALL be able to spawn walkers, place crates, pour liquid, remove ground and fire the catapult at any time, without a limit on uses except the population limits.

#### Scenario: Use while paused
- **WHEN** the player uses a tool while the game is paused
- **THEN** its effect is applied on the next tick that is simulated

### Requirement: Hatch needs room
A spawn SHALL be refused, and SHALL be shown as refused, while ground, a bridge or a crate fills the place where walkers enter. Other walkers SHALL NOT refuse it.

#### Scenario: Hatch is not free
- **WHEN** a crate falls through the hatch's place and the player spawns a walker
- **THEN** no walker is added, the game shows that the spawn was refused, and a spawn works again when the crate has gone

### Requirement: Crates on offer
The crate tool SHALL offer two crates of 12 × 12 cells: a light one with 0.3 times the liquid's density and a heavy one with 3.0 times its density. It SHALL place a crate only where the whole square lies inside the level and is free of ground, liquid, walkers, crates and the catapult. While the catapult's arm is raised or returning, every place above or below the arm's columns SHALL count as not free. Any other placement SHALL change nothing and SHALL be shown as refused.

#### Scenario: Light crate above the water
- **WHEN** the player places a light crate above the surface of the pool
- **THEN** it floats with part of it above the surface

#### Scenario: Heavy crate above the water
- **WHEN** the player places a heavy crate above the surface of the pool
- **THEN** it rests at most 2 cells above the floor within 10 simulated seconds

#### Scenario: Below the surface
- **WHEN** the player places a crate where any part of it would lie in liquid
- **THEN** no crate is added and the game shows that the placement was refused

#### Scenario: Crate below the raised arm
- **WHEN** the player places a crate below the arm while it is raised or returning
- **THEN** no crate is added, the game shows that the placement was refused, and the catapult becomes ready again

### Requirement: Population limits
The level SHALL allow at most 100 active walkers, 30 crates and 5,000 liquid particles, and SHALL show when a tool is refused because a limit is reached.

#### Scenario: Walker limit
- **WHEN** 100 walkers are active and the player spawns another
- **THEN** no walker is added and the game shows that the limit is reached

### Requirement: Time controls
The player SHALL be able to pause, resume, advance by one tick and reset the level to its starting state.

#### Scenario: Single step
- **WHEN** the player advances by one tick while paused
- **THEN** exactly one tick is simulated and the game remains paused

#### Scenario: Reset
- **WHEN** the player resets the level
- **THEN** the simulation state hash equals the hash of a newly started level

### Requirement: Accessible controls
Every command SHALL have a keyboard control. Skill selection, refusals and counts SHALL NOT be shown by colour alone.

#### Scenario: Assign without a mouse
- **WHEN** the player uses only the keyboard
- **THEN** they can choose a walker, assign each skill and use each tool

### Requirement: Help page
The game SHALL have a page that names every key. While it is open, no tick SHALL be simulated. A click on the page SHALL do nothing. A click beside it SHALL close it and do nothing else. A pause of the player's own SHALL stay after the page is closed.

#### Scenario: Help is open
- **WHEN** the player selects the tool that removes ground, opens the help, waits, and clicks on the page and then beside it
- **THEN** the page is closed, and the state hash is the same as before

### Requirement: A press belongs to where it began
A press of the mouse that begins on the tool strip SHALL NOT act in the level, wherever the pointer moves before the button is released.

#### Scenario: Drag from the strip
- **WHEN** the player presses the control that removes ground, keeps the button down and moves into the level
- **THEN** no ground is removed until the button goes down in the level

### Requirement: Original content
All names, art, sound and level layouts in the game SHALL be original work or carry a recorded licence that permits their use.

#### Scenario: Asset record
- **WHEN** an asset file is present in the repository
- **THEN** the asset record states its author or origin and its licence, or that the project's licence decision applies

### Requirement: A shot over the pool
In the sandbox level, walkers that walked into the bucket and are thrown without any other help SHALL come down behind the pool. Of 10, at least 98% SHALL stand behind it 210 ticks after the shot, and at most 1% SHALL be lost, over 64 shots at different moments.

#### Scenario: Ten that walked in
- **WHEN** 64 shots of 10 walkers that walked into the bucket are fired, each at another moment
- **THEN** at least 628 of the 640 are behind the pool after 210 ticks, and at most 6 are lost

#### Scenario: Full level
- **WHEN** 100 walkers have walked into the bucket and the catapult fires, in 64 runs
- **THEN** at least 95% are behind the pool after 210 ticks, and at most 1% are lost
