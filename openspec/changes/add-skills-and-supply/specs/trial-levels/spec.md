# Spec Delta

## Purpose

Defines small levels that show one new skill each, so that the boss can judge it and a test can prove it before main levels exist.

## ADDED Requirements

### Requirement: Trial levels
There SHALL be one trial level for each of Swim, Soft landing, Tunnel, Climb, Jump, Gather and Push. Each SHALL have an exit, a supply, and a goal of at least 8 rescued out of 10 walkers, which enter through a hatch or stand in the level from the start. Each SHALL need the skill that it shows. It SHALL name only materials and positions, so that it can be played in every theme and with every walker set.

#### Scenario: Intended solution
- **WHEN** a test plays the recorded solution of a trial level
- **THEN** at least as many walkers are rescued as the goal states, and the supply is enough

#### Scenario: Without the skill
- **WHEN** 10 walkers enter and no skill is given
- **THEN** no walker is rescued

#### Scenario: Likely wrong attempt
- **WHEN** a test plays the recorded wrong attempt of a trial level, which does not use the skill that it shows
- **THEN** fewer walkers are rescued than the goal states

### Requirement: Open a trial level
The game SHALL start in a trial level when the start option `--level` names it. `sandbox` SHALL name the practice level. Without the option the game SHALL open the practice level under the menu of `add-game-menu`. An unknown name SHALL end the start with a message that lists the known names. Reset SHALL start the same level again.

#### Scenario: Known name
- **WHEN** the game is started with `--level trial-swim` and the player resets the level
- **THEN** `trial-swim` is shown both times

#### Scenario: Unknown name
- **WHEN** the game is started with a name that does not exist
- **THEN** it exits with a message that lists the names, and shows no level

#### Scenario: Replay of a trial level
- **WHEN** a replay of a trial level is opened in the practice level
- **THEN** it plays in the trial level
