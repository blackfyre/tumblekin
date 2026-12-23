# Spec Delta

## MODIFIED Requirements

### Requirement: The catapult always winds itself again
After every shot the arm SHALL come back to rest, and the catapult SHALL become ready. When the returning arm comes down by less than 0.01 radians in 60 ticks, a crate below it that it touches SHALL break: the crate leaves the level, and the game shows its pieces and a message. When liquid carries the arm, the winch SHALL pull harder. Walkers SHALL NOT hold the arm, and it SHALL NOT kill them or shut them in. Walkers that float round it SHALL tire as anywhere else.

#### Scenario: Crate that falls below the arm
- **WHEN** a crate is placed above the resting arm, and the catapult fires before it lands
- **THEN** the catapult becomes ready again within 600 ticks, and the crate is whole or has broken

#### Scenario: Water below the arm
- **WHEN** poured liquid collects round the arm and the catapult fires twice
- **THEN** it becomes ready again after each shot

#### Scenario: Walkers afloat round the arm
- **WHEN** water fills the ground round the catapult, a crowd floats in it, and the catapult fires 8 times
- **THEN** it becomes ready again within 1,500 ticks after each shot, and no walker is lost for another reason than tiring
