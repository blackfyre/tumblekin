# Spec Delta

## Purpose

Defines what a lost walker leaves behind in the second mode, and what the dark skills make of it.

## ADDED Requirements

### Requirement: Remains
In the second mode a living walker that is lost to a deadly impact, by drowning or by tiring SHALL leave remains. One that leaves the level or is ended by Clear all SHALL leave none. Remains SHALL sink through air and liquid until ground, a crate or the resting catapult carries them, and SHALL stay until they are used, leave the level, or are the oldest when there would be more than 30. Walkers SHALL pass them, and neither liquid nor Push SHALL move them.

#### Scenario: Lost in the pool
- **WHEN** a walker drowns in the pool, and in another run one is lost there by tiring
- **THEN** its remains lie on the floor of the pool within 10 simulated seconds in both runs

#### Scenario: Ground dug away
- **WHEN** the ground below remains is removed by Dig, Tunnel or the tool for removing ground
- **THEN** they sink to the next ground below

#### Scenario: Pushed
- **WHEN** a walker pushes towards remains 10 cells ahead on level ground
- **THEN** the remains stay where they are

#### Scenario: Too many
- **WHEN** 30 remains lie in the level and another walker is lost to a deadly impact
- **THEN** there are still 30, and the oldest is gone

#### Scenario: Out of the level
- **WHEN** a walker is lost because it left the level
- **THEN** it leaves no remains

### Requirement: Raise
Raise SHALL turn remains into one raised walker at the same place. It SHALL be refused where a walker has no room to stand, when 100 walkers are active, and from the start of the countdown of Clear all until it is called off or no walker is active.

#### Scenario: Raised from the floor of the pool
- **WHEN** the player raises remains on the floor of the pool
- **THEN** the remains are gone and a raised walker walks along the floor

#### Scenario: No room
- **WHEN** a crate lies on the remains, so that a walker would not fit
- **THEN** nothing changes and the game shows that it was refused

### Requirement: Raised walkers
A raised walker SHALL walk, turn, climb steps, fall, be held by Gather and be pushed by the rules for living walkers. It SHALL NOT drown or tire, and liquid SHALL NOT lift it off the ground. It SHALL accept burst and wall, and no light skill, and SHALL have none that the lost walker had learnt.

#### Scenario: Below the water
- **WHEN** a raised walker spends 900 ticks with its head under liquid
- **THEN** it is still walking

#### Scenario: Light skill
- **WHEN** the player gives a raised walker each of the ten light skills
- **THEN** nothing changes and the game shows each time that it was refused

#### Scenario: Learnt before
- **WHEN** a walker that could climb is lost and raised, and then reaches a wall of ground 20 cells high
- **THEN** it turns round

#### Scenario: Held with the others
- **WHEN** 5 living and 5 raised walkers reach a gathering walker, and the player ends the gathering after 300 ticks
- **THEN** none has passed before that, and all 10 walk on in the direction they had

#### Scenario: Thrown into the pool
- **WHEN** the catapult throws a raised walker into the pool
- **THEN** it reaches the floor and walks on

### Requirement: Only the living count
A raised walker SHALL NOT be counted as rescued, and the exit SHALL NOT take it. Raising SHALL NOT lower the count of lost walkers. When a raised walker is lost or used up, it SHALL leave no remains and SHALL NOT be counted as lost again. Living and raised walkers together SHALL be at most 100.

#### Scenario: At the exit
- **WHEN** a raised walker reaches the exit
- **THEN** it walks past, and the count of rescued walkers does not change

#### Scenario: Lost again
- **WHEN** a raised walker is destroyed by a deadly impact
- **THEN** the count of lost walkers does not change and no remains are left

#### Scenario: Nobody is counted twice
- **WHEN** walkers are spawned, lost, raised, rescued and ended by Clear all in any order
- **THEN** at every tick the number spawned equals the living, the rescued and the lost together

### Requirement: Burst
Burst SHALL use up remains or a raised walker, and SHALL remove all ground except rock within 16 cells of it. It SHALL NOT move or harm a walker directly. It SHALL be refused when there is no removable ground within 16 cells.

#### Scenario: A hole in the floor
- **WHEN** the player bursts remains on ground that is 10 cells thick
- **THEN** there is a hole through the ground, and walkers that stood on it fall

#### Scenario: From inside a pool
- **WHEN** a raised walker on the floor of a pool is burst, and that floor is removable ground 10 cells thick above a cavity
- **THEN** liquid leaves the pool through the hole

#### Scenario: On rock
- **WHEN** the player bursts remains that lie on rock with no other ground within 16 cells
- **THEN** nothing changes and the game shows that it was refused

### Requirement: Wall
Wall SHALL make a raised walker on the ground stand still and turn round every walker that reaches it on the ground or swimming, living or raised. Dig, Bridge, Tunnel, Climb and Jump SHALL treat it as a blocking walker. Neither liquid nor a push SHALL move it.

#### Scenario: Turns the crowd
- **WHEN** a living and a raised walker reach a wall
- **THEN** both turn round

#### Scenario: In deep water
- **WHEN** a raised walker becomes a wall in calm liquid 10 cells deep, and a swimming walker reaches it
- **THEN** the wall stays in its place for 600 ticks, and the swimming walker turns round

#### Scenario: Pushed
- **WHEN** a walker pushes 10 cells before a wall with nothing between them
- **THEN** the wall stays, and walkers still turn round at it

#### Scenario: Jumped over
- **WHEN** a living walker jumps towards a wall 20 cells ahead on level ground
- **THEN** it lands behind the wall, which still stands

### Requirement: End of a wall
A wall SHALL end when the player uses wall on it again, which SHALL add nothing to the meter. It SHALL also end when its ground is removed or the catapult throws it. In these cases it SHALL be a raised walker again. When a crate or a thrown walker hits it at 60 cells per second or faster, it SHALL be gone and leave nothing.

#### Scenario: Ended by the player
- **WHEN** the player uses wall on a wall
- **THEN** it walks on in the direction it had, and nothing is added to the meter

#### Scenario: Ground removed
- **WHEN** the ground below a wall is removed
- **THEN** it falls and is a raised walker again

#### Scenario: Hit by the catapult
- **WHEN** a walker that the catapult has thrown hits the wall at 100 cells per second
- **THEN** the wall is gone, and other walkers can pass

#### Scenario: Hit by a pushed crate
- **WHEN** a crate that Push has moved hits the wall at 80 cells per second
- **THEN** the wall is gone

#### Scenario: Soft hit
- **WHEN** a crate hits the wall at 40 cells per second
- **THEN** the wall still stands

### Requirement: Clear all in the second mode
Clear all SHALL end raised walkers and walls together with the living, by the same rule for touching something. Only the living SHALL be counted as lost, and nobody that it ends SHALL leave remains. Remains that lie in the level SHALL stay. Clear all SHALL be accepted when only raised walkers are active.

#### Scenario: Mixed crowd
- **WHEN** 5 living walkers, 2 raised ones and 1 wall stand on the ground, 2 remains lie in the level, and the countdown ends
- **THEN** no walker is active in that tick, the lost count rises by 5, and there are still 2 remains

#### Scenario: Raise during the countdown
- **WHEN** the player uses raise during the countdown, calls the countdown off and uses raise again
- **THEN** the first is refused and the second is accepted

#### Scenario: Only raised walkers
- **WHEN** only 3 raised walkers are active and the player uses Clear all twice within 3 seconds
- **THEN** the countdown starts, and when it ends no walker is active and the lost count has not changed
