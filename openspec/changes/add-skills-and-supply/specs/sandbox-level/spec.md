# Spec Delta

## MODIFIED Requirements

### Requirement: Sandbox contents
The sandbox level SHALL contain a hatch, an exit, removable ground, ground that cannot be removed, a pool, a catapult and crates. It SHALL NOT end by itself.

#### Scenario: All walkers gone
- **WHEN** every walker has been rescued or lost
- **THEN** the level keeps running and the player can spawn more

#### Scenario: A normal shot
- **WHEN** walkers in the bucket of the catapult are thrown without any other help
- **THEN** most of them land behind the pool, none dies of an impact, and only those that fall into the pool are lost, by tiring

#### Scenario: Swimmers in the full pool
- **WHEN** the pool is filled until its surface is at most 4 cells below a bank, and 10 walkers that can swim float in it
- **THEN** at least 9 of them leave the pool within 30 simulated seconds

#### Scenario: Drop from the ledge
- **WHEN** a walker from the hatch walks off the ledge
- **THEN** it dies, unless it has Soft landing, lands on two heavy crates stacked where it comes down, or falls through a hole dug in the ledge onto the higher ground below

#### Scenario: Deadly drop
- **WHEN** a walker without a learnt skill walks into the gap before the exit
- **THEN** it dies, and walkers that a bridge leads over the gap reach the exit

#### Scenario: Bridge over the gap
- **WHEN** a walker starts a bridge 785, 795 or 804 cells from the left edge of the level, and another follows it
- **THEN** both reach the exit

### Requirement: Sandbox tools
The player SHALL be able to assign every skill, spawn walkers, place crates, pour liquid, remove ground, fire the catapult and clear all walkers at any time, without a limit on uses except the population limits. While Clear all runs, a spawn is refused.

#### Scenario: Use while paused
- **WHEN** the player uses a tool while the game is paused
- **THEN** its effect is applied on the next tick that is simulated

#### Scenario: No supply
- **WHEN** the player assigns the same skill 100 times in the practice level, each time to a walker that can accept it
- **THEN** none is refused, and no button shows a number
