# Spec Delta

## MODIFIED Requirements

### Requirement: Catapult shows its state
The game SHALL give the art two values from 0 to 1 that the simulation owns: the catapult's tension and the share of its full angle by which the arm is raised. The player SHALL be able to tell from the picture, also without colour, whether the catapult is at rest, being wound, loaded or released, and whether it is ready to fire.

#### Scenario: Fire
- **WHEN** a fully wound catapult is fired
- **THEN** the arm rises with the simulated angle and bounces off the crossbar, the tension falls to 0, and the lamps, latch and winch show it

#### Scenario: Ready in grey
- **WHEN** the catapult is shown in greyscale, half wound and in another picture ready to fire
- **THEN** the player can tell which one is ready
