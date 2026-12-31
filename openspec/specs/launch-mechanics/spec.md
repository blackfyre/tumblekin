# launch-mechanics Specification

## Purpose

Defines how a catapult throws walkers, and how a walker changes from a grid-guided agent to a physics body and back.

## Requirements

### Requirement: Catapult throws what stands on it
A catapult SHALL throw every walker on its arm through physical contact with the moving arm. Verified by F8.

#### Scenario: Group throw
- **WHEN** a catapult fires with 10 walkers on its arm, over flat ground
- **THEN** all 10 walkers leave the arm
- **AND** each first touches the ground at least 100 cells from the catapult's pivot

### Requirement: Thrown walkers are physics bodies
A walker SHALL behave as a physics body from the tick in which it is thrown, and SHALL collide with terrain, crates and liquid while it is one. Verified by F8.

#### Scenario: No passage through ground
- **WHEN** a thrown walker hits terrain 4 cells thick at up to 960 cells per second
- **THEN** it does not appear on the other side

#### Scenario: Handover keeps position
- **WHEN** a walker changes to a physics body or back
- **THEN** the position of its feet changes by at most 1 cell because of the handover

### Requirement: Landed walkers recover
A thrown walker SHALL return to being a grid-guided agent after it has stayed below 8 cells per second on supporting ground for 30 consecutive ticks, when the liquid there is less than 6 cells deep. Verified by F8 on flat ground.

#### Scenario: Recovery on flat ground
- **WHEN** 10 walkers have been thrown onto flat ground
- **THEN** all 10 are grid-guided agents, upright and outside solid terrain, within 10 simulated seconds of the throw

#### Scenario: Recovery in a crater
- **WHEN** 10 walkers have been thrown into a crater of 32 cells radius cut by terrain removal
- **THEN** all 10 are grid-guided agents within 10 simulated seconds of the throw

#### Scenario: Lying in shallow water
- **WHEN** a walker lies still on the ground in liquid 4 cells deep
- **THEN** it gets up

### Requirement: Every load flies alike
The arm SHALL turn at the same speed whatever it carries, so that the player can learn how far a shot goes. Walkers in the bucket, the part of the arm between its lips, SHALL first touch flat ground 120 to 215 cells from the hinge, wherever they stand in it. Of 10 walkers that walked into the bucket, 80% SHALL first touch flat ground within 45 cells of each other, measured over 64 shots. They SHALL survive a landing on ground at the height of the catapult's ground.

#### Scenario: Alone and in a group
- **WHEN** a catapult throws one walker, and in other runs groups of 5, 10 and 20, from several places in its bucket over flat ground
- **THEN** each first touches the ground 120 to 215 cells from the hinge, and all survive

#### Scenario: Narrow landing
- **WHEN** 64 shots of 10 walkers that walked into the bucket are fired over flat ground, each at another moment
- **THEN** the distances of the 10th and the 90th percentile differ by at most 45 cells

#### Scenario: Landing far below
- **WHEN** the same walkers land on ground 100 cells below the catapult's ground
- **THEN** all die

### Requirement: The arm is no obstacle from below
The resting arm SHALL carry walkers that come onto it. No part of the arm SHALL stop or push a walker whose middle is below it, on the ground or as a physics body, while the arm rests, is raised or returns: the walker passes before the catapult. While the arm throws, it catches every walker that it meets.

#### Scenario: Below the arm
- **WHEN** a walker lands below the raised or returning arm
- **THEN** it gets up and walks out, and the catapult becomes ready again

#### Scenario: Afloat below the resting arm
- **WHEN** liquid lifts walkers that are below the resting arm
- **THEN** they rise past the arm to the surface, and none has its head under liquid for 100 ticks

### Requirement: The catapult always winds itself again
After every shot the arm SHALL come back to rest, and the catapult SHALL become ready. When the returning arm comes down by less than 0.01 radians in 60 ticks, a crate below it that it touches SHALL break: the crate leaves the level, and the game shows its pieces and a message. When liquid carries the arm, the winch SHALL pull harder. Walkers SHALL NOT hold the arm, and it SHALL NOT kill them or shut them in.

#### Scenario: Crate that falls below the arm
- **WHEN** a crate is placed above the resting arm, and the catapult fires before it lands
- **THEN** the catapult becomes ready again within 600 ticks, and the crate is whole or has broken

#### Scenario: Water below the arm
- **WHEN** poured liquid collects round the arm and the catapult fires twice
- **THEN** it becomes ready again after each shot

#### Scenario: Walkers afloat round the arm
- **WHEN** water fills the ground round the catapult, a crowd floats in it, and the catapult fires 8 times
- **THEN** it becomes ready again within 1,500 ticks after each shot, and no walker is lost at the arm

### Requirement: Walkers get up wherever there is a way
Any contact with ground or a crate SHALL count as support for a landed walker. When there is no ground below its middle, the walker SHALL slip into the gap with its feet first. When there is no room to stand up, it SHALL push itself along until there is room, and turn round when something stops it, however low or high that is. In a tunnel that is closed at both ends, also by a low step, it stays down until the player removes ground.

#### Scenario: Lying across a gap
- **WHEN** a walker comes to rest across a shaft 4 to 8 cells wide
- **THEN** it is a grid-guided agent within 4 simulated seconds

#### Scenario: No room to get up
- **WHEN** a walker comes to rest in a tunnel 8 cells high that is open at one end
- **THEN** it comes out of the tunnel and gets up within 30 simulated seconds

#### Scenario: Low step before the way out
- **WHEN** walkers slide below the low end of a bridge at 80 to 212 cells per second
- **THEN** all are grid-guided agents within 30 simulated seconds

### Requirement: The arm stops at a crossbar
A shot SHALL raise the arm from level to 1.15 radians within 25 to 35 ticks, and the arm SHALL stop there at once. It SHALL then bounce back by 0.08 to 0.14 radians, and SHALL be within 0.01 radians of the crossbar again 28 ticks after the hit. When nothing is in its way, the catapult SHALL be ready again at most 210 ticks after the shot. The crossbar and the frame SHALL NOT touch any walker or crate.

#### Scenario: Swing and bounce
- **WHEN** a catapult with 10 walkers in its bucket fires
- **THEN** the arm reaches 1.13 radians within 25 to 35 ticks and never passes 1.16
- **AND** it comes back by 0.08 to 0.14 radians within 14 ticks, and is within 0.01 radians of 1.15 at 28 ticks after the hit

#### Scenario: Paused in the bounce
- **WHEN** the same inputs run with 1 and with 4 threads, and one run is paused in the bounce
- **THEN** the state hashes are equal at every tick

### Requirement: Walkers stay in the bucket
While the bucket is closed, the arm lies level and the player can fire the catapult in this level, now or after it has been wound, a walker on the floor of the bucket and more than 4 cells from its outer end SHALL NOT walk out of it on either side. It SHALL turn round there as at an obstacle. Walkers outside SHALL be able to walk in.

#### Scenario: Whole crowd aboard
- **WHEN** 10 walkers walk towards the bucket, 6 cells apart and in another run 15 cells apart, and nobody fires
- **THEN** all 10 are in the bucket after 30 simulated seconds

#### Scenario: Ground removed
- **WHEN** the player removes the bank and the ground below the catapult while 10 walkers are in the bucket
- **THEN** all 10 stay in it, and the next shot throws them

#### Scenario: Blocker in the bucket
- **WHEN** a walker in the bucket blocks, and the player releases it after 600 ticks
- **THEN** no walker has left the bucket, and all are thrown by the next shot

### Requirement: Nobody stays for good
Staying SHALL end in the tick in which the catapult fires, in which a body or liquid moves the walker, in which the player opens the bucket, or in which the player can no longer fire in this level because the level does not offer it or its number is used up. Then the walker SHALL follow the usual rules. The catapult SHALL throw everyone on the floor of the bucket.

#### Scenario: Shot after a long wait
- **WHEN** 10 walkers have been in the bucket for 3,600 ticks and the player fires
- **THEN** all 10 are thrown

#### Scenario: Flooded
- **WHEN** liquid 8 cells deep reaches the walkers in the bucket
- **THEN** the liquid carries them and they can leave the bucket

#### Scenario: No shot left
- **WHEN** a level offers one shot, it has been fired, and 5 more walkers walk onto the arm
- **THEN** they walk off it again and none stays

### Requirement: The player can open the bucket
One action SHALL open the bucket when it is closed, and close it when it is open. It SHALL be refused while the arm is away. While the bucket is open, its outer side SHALL stop neither walkers nor crates, and walkers SHALL still turn at its inner side. A level SHALL start with a closed bucket. Opening and closing SHALL NOT change how a closed bucket throws.

#### Scenario: All walk out
- **WHEN** 10 walkers are in the bucket and the player opens it
- **THEN** all 10 are on the bank before its outer end within 2 simulated seconds, on their feet, and none has passed its inner side

#### Scenario: Walking up to an open bucket
- **WHEN** 10 walkers walk to an open bucket
- **THEN** each walks out again on the outer side, and none stays

#### Scenario: Closed again
- **WHEN** the player closes the bucket while some walkers are in it, and fires when it is ready
- **THEN** those in the bucket stay in it until the shot, which throws all of them behind the hinge

#### Scenario: Arm away or being wound
- **WHEN** the player opens the bucket in the swing, on the way back, and while the arm lies level and is being wound
- **THEN** the first two are refused, the third opens it, and the catapult is wound at the same tick as without it

#### Scenario: Blocker in the open bucket
- **WHEN** a walker blocks in the open bucket with others behind it, and is released later
- **THEN** those behind it stay until the release, and then all walk out

#### Scenario: Crate in the way of the side
- **WHEN** a crate lies across the place of the outer side, and the player closes the bucket and fires
- **THEN** both are accepted, no walker is lost by the closing, and the catapult is ready again afterwards
- **AND** the side pushes the crate out of its place, also when the crate had come to rest there

#### Scenario: Water in the open bucket
- **WHEN** liquid less than 8 cells deep stands in the open bucket, and in another run liquid deeper than that
- **THEN** the walkers walk out in the first run, and the liquid carries them in the second

#### Scenario: Recorded
- **WHEN** a session that opens and closes the bucket is recorded and played in other processes with 1, 4 and 16 threads
- **THEN** the state hashes are equal at every tick

### Requirement: Fire closes an open bucket
Fire on an open bucket SHALL close it and throw in the same tick, under the same conditions as with a closed one. It SHALL throw whoever is in the bucket then, and nobody who has left it. Nothing in the way of the side SHALL delay or stop the shot.

#### Scenario: Fire while it is open
- **WHEN** the player fires at any moment while walkers walk out of an open bucket
- **THEN** in the same tick the bucket is closed and the arm throws
- **AND** all who are past the outer side fly behind the hinge as from a closed bucket, and whoever stands at the side or before it stays on its feet on the bank

#### Scenario: Fire while it is open and not ready
- **WHEN** the player fires at an open bucket while the arm is still being wound
- **THEN** the shot is refused as with a closed bucket, and the bucket stays open

#### Scenario: Fire with something in the way of the side
- **WHEN** the player fires at an open bucket while a crate or a lying walker is in the place of its outer side
- **THEN** the arm throws in the same tick and reaches the crossbar, no walker is lost by the closing, and the catapult is ready again afterwards

#### Scenario: Something on the bank
- **WHEN** a blocking walker, a crate or a wall on the bank turns those round who walk out, and the player fires while they stand at the outer side
- **THEN** they stay on the bank, and none steps into the place of the arm while it is away

#### Scenario: Click right after the shot
- **WHEN** the player fires at an open bucket and clicks on it before the next tick or while the arm is away
- **THEN** the click is refused, the bucket stays closed, and the throw is the same as without the click

### Requirement: Walkers get up after a crate
When one crate falls among walkers in the bucket, all of them SHALL be on their feet within 10 simulated seconds in at least 99% of drops, and within about 20 in the others. Elsewhere crates MAY keep walkers down: in a narrow pit, or below several crates. They SHALL get up when the crate is gone.

#### Scenario: Crate in the bucket
- **WHEN** one crate falls among 10 walkers in the bucket, in at least 100 drops at different places, heights and moments
- **THEN** in at least 99% of the drops each walker is in the bucket, on the crate or outside, and on its feet, within 10 simulated seconds
- **AND** in every other drop this is so within about 20 simulated seconds, which the test takes as at most 22

#### Scenario: Crate in a narrow pit
- **WHEN** a crate 12 cells wide holds walkers down in a pit 14 cells wide, and the crate is taken away
- **THEN** all are on their feet within 10 simulated seconds

### Requirement: Thrown walkers face on
A walker that the catapult throws SHALL face in the direction of the throw from that tick, so that it walks on in that direction after it has landed and got up.

#### Scenario: Turned round in the bucket
- **WHEN** 10 walkers walk to and fro in the bucket, half of them facing back, and the catapult throws them over flat ground
- **THEN** all 10 walk on away from the catapult after the landing

### Requirement: Water that is shut in does not hold the arm
When the winch pulls as hard as it can, nothing is left to break and the returning arm still does not move, liquid SHALL NOT act on the arm until the next shot: it passes through the arm, so it neither stops nor lifts it. In every other case it SHALL act on it as before.

#### Scenario: Water shut in below the arm
- **WHEN** a step of a bridge below the arm shuts in the water between itself and the bank, and the catapult fires twice
- **THEN** it becomes ready again within 1,500 ticks after each shot

#### Scenario: Boarding after water was shut in
- **WHEN** the arm is ready again after water was shut in below it, in water less than 8 cells deep on the bank, and 10 walkers come to the bucket
- **THEN** the arm stays level, all 10 come aboard, and none is lost before the next shot

#### Scenario: Pool filled or drained afterwards
- **WHEN** the player then digs away the ground on either side of the step, or pours in too little water to wash walkers over the bucket
- **THEN** the arm stays level, all 10 come aboard, and none is lost before the next shot

#### Scenario: Water that can flow away
- **WHEN** the catapult fires in water round its arm that no step shuts in
- **THEN** the water acts on the arm all the time
