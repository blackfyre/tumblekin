# Spec Delta

## MODIFIED Requirements

### Requirement: Skill assignment
The player SHALL assign the selected skill to a single walker by clicking on it. Swim, Soft landing and Climb are learnt: every active walker that does not have them yet SHALL accept them in any state, SHALL go on with what it is doing, and SHALL keep them until it leaves the level. Every other skill SHALL be accepted only by a walker on the ground and SHALL replace the one that it is doing. An assignment that is not possible SHALL change nothing and SHALL be shown as refused.

#### Scenario: Valid assignment
- **WHEN** the player selects a skill and clicks on a walker that is on the ground
- **THEN** that walker, and no other, starts the skill on the next tick

#### Scenario: Overlapping walkers
- **WHEN** several walkers are under the pointer
- **THEN** the walker that will receive the skill is highlighted before the click

#### Scenario: Refused assignment
- **WHEN** the player gives Dig, Bridge, Block, Tunnel, Jump, Gather or Push to a walker that is falling, jumping, climbing, thrown, floating or getting up
- **THEN** the walker does not change and the game shows that the assignment was refused

#### Scenario: Learnt in any state
- **WHEN** a walker that digs, one that is thrown and one that floats are each given Swim
- **THEN** all three can swim from the next tick, and the first goes on digging

#### Scenario: Learnt twice
- **WHEN** a walker that can swim is given Swim
- **THEN** nothing changes and the game shows that the assignment was refused

#### Scenario: Several learnt skills
- **WHEN** a walker is given Swim, Soft landing and Climb, and then digs
- **THEN** it has all three before, during and after digging

## ADDED Requirements

### Requirement: Swim
A floating walker that can swim SHALL move in the direction it faces at 15 cells per second in calm liquid, and SHALL NOT tire. Where ground or a crate at rest is at most 4 cells above the surface and has room for it, the walker SHALL climb out at 15 cells per second and walk on in the same direction. It SHALL turn round only when something solid is directly ahead, it gets less than 1 cell further in 30 ticks and it cannot climb out. Swim SHALL NOT change the rule for a head under liquid.

#### Scenario: Across a pool
- **WHEN** a walker that can swim walks into a calm pool 120 cells wide and 30 deep, whose banks are 2 cells above the surface
- **THEN** it is walking on the far bank within 15 simulated seconds, in the same direction

#### Scenario: Highest bank
- **WHEN** the banks are 4 cells above the surface, and in another run 6 cells
- **THEN** the walker climbs out in the first run, and turns round at each bank without leaving the pool in the second

#### Scenario: Long swim
- **WHEN** a walker that can swim floats for 1,800 ticks with its head above the liquid
- **THEN** it is still active

#### Scenario: Strong current
- **WHEN** liquid flows against a swimming walker at 40 cells per second
- **THEN** the walker moves with the liquid

#### Scenario: Held up by a current
- **WHEN** liquid flows against a swimming walker at 15 cells per second for 120 ticks, so that it gets less than 1 cell further in 30 ticks, and nothing solid is directly ahead
- **THEN** it does not turn round

#### Scenario: Held under
- **WHEN** a walker that can swim has its head under liquid for 300 consecutive ticks
- **THEN** it is counted as lost

#### Scenario: Thrown into the pool
- **WHEN** the catapult throws a walker that can swim into the pool
- **THEN** it swims in the direction it faces

### Requirement: Soft landing
When a walker that has Soft landing moves down through air at more than 80 cells per second, it SHALL open its aid. While it is open, the speed downwards SHALL fall by 10 cells per second in each tick until it is 60, a sideways speed above 30 SHALL fall by 2 cells per second in each tick until it is 30, and the body SHALL turn upright. The aid SHALL NOT hold up a load. The rule for deadly impacts SHALL NOT change.

#### Scenario: Any height
- **WHEN** a walker with Soft landing walks off a ledge 180 cells above rock, and in another run 400 cells above it
- **THEN** it lands at 65 cells per second or less and survives in both runs

#### Scenario: Low drop
- **WHEN** a walker with Soft landing falls 15 cells
- **THEN** its aid does not open

#### Scenario: Too late
- **WHEN** a walker that falls at 240 cells per second gets Soft landing 5 cells above the ground
- **THEN** it dies

#### Scenario: Help in a fall
- **WHEN** a walker that falls at 240 cells per second gets Soft landing 60 cells above the ground
- **THEN** it survives

#### Scenario: Upright below the aid
- **WHEN** a walker with Soft landing that lies on its side in the air opens its aid 200 cells above the ground
- **THEN** its body is upright before it lands

#### Scenario: Shot over level ground
- **WHEN** a catapult throws walkers with Soft landing from its bucket over flat ground
- **THEN** each first touches the ground 160 to 230 cells from the hinge, and survives

#### Scenario: Shot onto low ground
- **WHEN** the same walkers land on ground 100 cells below the catapult's ground
- **THEN** all survive

#### Scenario: Against a wall
- **WHEN** a thrown walker with Soft landing hits an upright wall at 215 cells per second towards the wall
- **THEN** it dies

#### Scenario: Under a heavy crate
- **WHEN** a walker with Soft landing falls 130 cells onto rock, and a heavy crate falls onto it from 80 cells above
- **THEN** the crate presses it down, and it dies by the impact

### Requirement: When the aid closes
The aid of Soft landing SHALL close when ground, a crate or the catapult carries the walker from below, or when the walker lies still, moves upwards or floats. Something that the walker touches with its side SHALL NOT close it. A crate that itself falls at more than 80 cells per second SHALL NOT count as carrying the walker.

#### Scenario: Along a wall
- **WHEN** a thrown walker with Soft landing hits an upright wall at 150 cells per second, high above the ground
- **THEN** its aid stays open while it sinks along the wall, and it survives

#### Scenario: Thrown while it sinks
- **WHEN** the catapult throws a walker upwards whose aid is open
- **THEN** its aid closes, does not brake the way up, and opens again on the way down

#### Scenario: On a crate that falls
- **WHEN** a walker with Soft landing lies on a crate whose ground is removed 380 cells above rock
- **THEN** its aid opens during the fall, and it survives

#### Scenario: Into water
- **WHEN** a walker with Soft landing that cannot swim sinks into a deep pool
- **THEN** its aid closes, and it floats and tires like any other

### Requirement: Tunnel
A tunnelling walker SHALL walk up to the removable ground ahead of it and remove it in a level passage 12 cells high, 1 cell further in every 4 ticks, at the height at which it began. It SHALL walk on when there is no more removable ground within 8 cells ahead, and SHALL turn round at ground that cannot be removed, a crate or a blocking walker. The skill SHALL be refused when no removable ground that is too high to climb lies within 30 cells ahead.

#### Scenario: Through a wall
- **WHEN** a walker tunnels through a wall of earth 40 cells thick, and 9 others follow
- **THEN** all 10 walk out on the far side in the same direction

#### Scenario: Rock inside
- **WHEN** the passage meets rock, also when the rock fills only 1 of the lower 10 cells
- **THEN** no rock is removed and the walker turns round and walks

#### Scenario: Nothing to remove
- **WHEN** a walker on open ground, before a wall of rock or in the bucket of the catapult is given Tunnel
- **THEN** nothing changes and the game shows that the assignment was refused

#### Scenario: Floor ends
- **WHEN** the floor of the passage is removed below the walker
- **THEN** it falls and is a normal walker again

#### Scenario: Into a pool
- **WHEN** the passage breaks through the side of a pool below its surface
- **THEN** liquid leaves the pool through it, and where it is 8 cells deep it carries the walker and ends the skill

#### Scenario: Crate above
- **WHEN** the passage removes the ground that carries a crate
- **THEN** the crate falls

### Requirement: Where a passage goes
A passage SHALL lie at the height of the ground directly before the ground that it removes. Only ground that stops a walker SHALL be removed: too high to climb, or without room above a step. Rock or a crate in the lower 10 cells of the passage SHALL stop it, except a rock step that can be climbed below the top of the passage. What stops the walker first SHALL decide whether the skill is refused. A walker on its way to the ground SHALL count as tunnelling, and SHALL NOT be rescued.

#### Scenario: Close behind
- **WHEN** a follower reaches the end of the passage while the walker ahead still removes ground
- **THEN** it turns round as at any obstacle, and walks through when something else has turned it back

#### Scenario: Rock above
- **WHEN** rock fills only the 2 upper cells of the passage
- **THEN** the rock stays, and the walker removes the ground below it and goes through

#### Scenario: Something in between
- **WHEN** a crate, a blocking walker, rock or an edge would stop the walker before it reaches the ground
- **THEN** the assignment is refused, although the ground is within 30 cells

#### Scenario: Slope before the wall
- **WHEN** the ground rises or falls in steps of 3 cells between the walker and the wall
- **THEN** the passage lies at the height of the ground directly before the wall, and no step before the wall loses ground

#### Scenario: Old hole
- **WHEN** the passage meets a hole with a floor, 3 cells long
- **THEN** the walker crosses it and goes on removing ground, but behind a hole 8 cells long it turns round as at any wall

#### Scenario: Low step behind the wall
- **WHEN** a bridge that leads up begins behind the wall
- **THEN** no part of it is removed, and the walker walks up on it

#### Scenario: Low step below a low roof
- **WHEN** a bridge behind the wall leads up below a roof that is 13 cells above the floor, so that no walker has room on it
- **THEN** the passage goes on at its height and removes the bridge there

#### Scenario: Low rock step
- **WHEN** a hole in the wall has a rock step on its floor
- **THEN** the walker climbs a step of up to 2 cells and goes on removing ground, and turns round at a step of 3 cells

#### Scenario: Past the exit
- **WHEN** a walker tunnels through the area of the exit
- **THEN** it is not rescued there, and only a walker that walks again is

### Requirement: Climb
A walking walker that can climb SHALL climb ground of either kind that is too high for a step, at 15 cells per second, and walk on in the same direction at the top. It SHALL pass unevenness of up to 2 cells. At a larger overhang it SHALL let go, turn round and fall. It SHALL turn round at a crate, at a blocking walker, and at ground in the outermost 8 cells of the level. A swimming walker that can climb SHALL climb out of the liquid at ground of any height.

#### Scenario: High wall
- **WHEN** a walker that can climb reaches an upright rock wall 60 cells high
- **THEN** it walks on at the top within 6 simulated seconds

#### Scenario: Overhang
- **WHEN** ground reaches out 6 cells over a climbing walker
- **THEN** the walker falls, faces the other way, and the rule for deadly impacts applies

#### Scenario: Crate
- **WHEN** a walker that can climb reaches a crate
- **THEN** it turns round

#### Scenario: Edge of the level
- **WHEN** a walker that can climb reaches a kerb in the outermost 8 cells of the level
- **THEN** it turns round and does not leave the level

#### Scenario: Wall is removed
- **WHEN** the ground beside a climbing walker is removed
- **THEN** it falls

#### Scenario: Water reaches a climber
- **WHEN** liquid 8 cells deep reaches a climbing walker
- **THEN** it floats

#### Scenario: Out of a deep pool
- **WHEN** a walker that can swim and climb floats in a pool whose rock walls are upright and 24 cells above the surface
- **THEN** it leaves the pool

### Requirement: Jump
A jumping walker SHALL walk on until an edge that it cannot step down, or until it is 13 cells before a blocking walker or an obstacle too high for a step, but for at most 30 cells. Then it SHALL leave the ground at 56 cells per second upwards and 52 forwards. When neither lies within 30 cells, it SHALL jump at once.

#### Scenario: Gap
- **WHEN** a walker jumps at a gap 32 cells wide with level sides
- **THEN** it lands on the far side and walks on

#### Scenario: Gap too wide
- **WHEN** the gap is 42 cells wide
- **THEN** the walker falls into it

#### Scenario: Low ceiling
- **WHEN** the ceiling is 22 cells above the ground at a gap 32 cells wide
- **THEN** the walker lands on the far side

#### Scenario: Open ground
- **WHEN** a walker on level ground without an edge or an obstacle within 30 cells is given Jump
- **THEN** it leaves the ground on the next tick, rises 9 to 11 cells and lands 35 to 39 cells further

### Requirement: Jumping walker in the air
No blocking or gathering walker SHALL affect a walker in the air. When it hits something sideways, it SHALL fall straight down and turn round. When it hits something above, it SHALL lose its speed upwards. It SHALL walk on after a landing that it survives.

#### Scenario: Over a blocker
- **WHEN** a walker jumps towards a blocking walker 20 cells ahead
- **THEN** it lands behind the blocking walker, which goes on blocking

#### Scenario: Crate on the ground
- **WHEN** a walker jumps towards a crate 12 cells high on level ground
- **THEN** it does not get on top, and walks back

#### Scenario: Landing far below
- **WHEN** a walker jumps off a ledge 140 cells high
- **THEN** it dies, and in another run with Soft landing it survives

#### Scenario: Into water
- **WHEN** a jumping walker comes down in deep liquid
- **THEN** it floats

### Requirement: Gather
A gathering walker SHALL stand still. Every walker that walks within 16 cells of it, with less than 10 cells of difference in height, SHALL stop at a distance of 4, 8, 12 or 16 cells, which its number in the level decides, or where it is if it is nearer already. It SHALL keep its direction. Walkers that do a skill SHALL NOT be stopped.

#### Scenario: Hold and go on
- **WHEN** 20 walkers reach a gathering walker from the left, and the player ends it after 600 ticks
- **THEN** none has passed it before that, and all 20 walk on to the right afterwards

### Requirement: End of a gathering
A gathering SHALL end when the player uses Gather on that walker again, gives it another skill that is done, or fires the catapult below it, and when its ground is removed or a body or liquid moves it. All that it held and that are still on the ground SHALL then walk on in the direction they had.

#### Scenario: Held walker gets a skill
- **WHEN** a held walker is given Jump
- **THEN** it jumps, and the others stay

#### Scenario: Digger passes
- **WHEN** a walker digs within 16 cells of a gathering walker
- **THEN** it goes on digging

#### Scenario: Bridge towards a held walker
- **WHEN** the next step of a bridge would shut in a held walker
- **THEN** no step is laid and the builder turns round

#### Scenario: Flood
- **WHEN** liquid 8 cells deep reaches the gathering walker
- **THEN** it floats, and the walkers that it held and that still stand on ground walk on

### Requirement: Push
A pushing walker SHALL stand still for 60 ticks, then push once, and then walk on. The push SHALL reach every crate, walker and liquid particle whose middle is within 24 cells ahead of its feet, from 2 cells below to 16 above them, unless ground lies between. When the walker leaves the ground during the 60 ticks, nothing SHALL be pushed.

#### Scenario: Behind a wall
- **WHEN** a wall of ground 4 cells thick and 20 high stands between the walker and a crate
- **THEN** the crate does not move

#### Scenario: Interrupted
- **WHEN** the ground below the walker is removed 30 ticks after the assignment
- **THEN** it falls and nothing is pushed

### Requirement: What a push does
Pushed crates and liquid SHALL move at 100 cells per second away from the walker and 40 upwards, whatever they weigh. Pushed walkers SHALL become physics bodies that move at 50 and 30. A push SHALL NOT remove ground, move the catapult's arm or kill by itself.

#### Scenario: Heavy crate
- **WHEN** a walker pushes a heavy crate of 12 × 12 cells that lies on level rock 10 cells ahead
- **THEN** the crate comes to rest at least 40 cells further away

#### Scenario: Light and heavy
- **WHEN** a light and a heavy crate are pushed from the same place in two runs
- **THEN** both leave at the same speed

#### Scenario: Crowd in the way
- **WHEN** 10 walkers on level ground are pushed
- **THEN** all survive, get up and walk on, and none lands more than 30 cells from where it was

#### Scenario: Blocker in the way
- **WHEN** a blocking or a gathering walker is pushed
- **THEN** its skill ends

#### Scenario: Water
- **WHEN** a walker pushes liquid that is 6 cells deep
- **THEN** the liquid ahead moves away, no particle is lost inside a closed level, and none is faster than 500 cells per second
