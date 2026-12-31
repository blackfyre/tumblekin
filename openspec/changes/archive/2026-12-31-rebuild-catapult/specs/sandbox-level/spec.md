# Spec Delta

## ADDED Requirements

### Requirement: A shot over the pool
In the sandbox level, walkers that walked into the bucket and are thrown without any other help SHALL come down behind the pool. Of 10, at least 98% SHALL stand behind it 210 ticks after the shot, and at most 1% SHALL be lost, over 64 shots at different moments.

#### Scenario: Ten that walked in
- **WHEN** 64 shots of 10 walkers that walked into the bucket are fired, each at another moment
- **THEN** at least 628 of the 640 are behind the pool after 210 ticks, and at most 6 are lost

#### Scenario: Full level
- **WHEN** 100 walkers have walked into the bucket and the catapult fires, in 64 runs
- **THEN** at least 95% are behind the pool after 210 ticks, and at most 1% are lost
