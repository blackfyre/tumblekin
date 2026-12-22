# Spec Delta

## Purpose

Defines what makes a set of art a level theme, so that themes can be swapped without changing the game's code, its rules or any level.

## ADDED Requirements

### Requirement: Theme contract
One contract file SHALL list every core asset with its frame count, timing, drawing area in cells, pivot and collision outline. Every theme SHALL supply every core asset exactly as the contract states, and SHALL NOT override a contract value.

#### Scenario: Missing walker state
- **WHEN** a theme has no source for one walker state
- **THEN** the check fails and names the theme and the state

#### Scenario: Different frame count
- **WHEN** a theme supplies 6 frames for a state for which the contract states 8
- **THEN** the check fails and states both numbers

### Requirement: Levels do not depend on the theme
Level data and game code SHALL name only assets, materials and roles that the contract lists. Changing the theme SHALL change neither the level data nor any simulation state hash.

#### Scenario: Same level in two themes
- **WHEN** the same inputs run in the same level with two different themes
- **THEN** the state hashes are equal at every tick and the level data is byte-identical

### Requirement: Reserved palette numbers
Numbers 0 to 23 SHALL have the same role in every theme: 0 is transparent, 1 to 12 are the walker's parts, 13 to 20 belong to the interface and 21 to 23 to debug art. A theme SHALL choose their colours but SHALL NOT change their roles or put them in a cycle.

#### Scenario: Changed reserved role
- **WHEN** a theme's palette gives number 14 to another role
- **THEN** the check fails and names the number and both roles

### Requirement: Palette budget
A theme SHALL have its own palette of at most 256 entries, including the reserved ones. A theme offered as complete SHALL leave at least 40 entries free for later levels. The check SHALL report the entries used and free.

#### Scenario: Too little left
- **WHEN** a complete theme uses 217 entries
- **THEN** the check fails and states that 39 are free and 40 are required

### Requirement: Common cycle roles
Every theme SHALL define the cycle ranges `liquid-shallow`, `liquid-middle`, `liquid-deep`, `liquid-foam`, `exit`, `lamp` and `tension`, and the static role `liquid-surface`. `tension` SHALL follow the catapult's tension and the others the cycle clock. A theme MAY add ranges of its own.

#### Scenario: Missing range
- **WHEN** a theme has no range named `exit`
- **THEN** the check fails and names the theme and the range

### Requirement: Shared assets
Icons, count symbols, lettering, cursors, markers, the liquid disc and debug art SHALL exist once, use only reserved palette numbers and look the same in shape in every theme. A theme SHALL NOT replace one.

#### Scenario: Theme replaces an icon
- **WHEN** a theme contains a source for `icon.skill-dig`
- **THEN** the check fails and names the theme and the asset

### Requirement: Scenery is optional
A theme MAY list scenery of its own and MAY place it in a level with a dressing file. Scenery SHALL have no collision. A level without a dressing file SHALL still be complete and playable.

#### Scenario: No dressing
- **WHEN** a theme has no dressing file for a level
- **THEN** the level is shown with its terrain, background, entrance, exit and catapult, and without scenery

#### Scenario: Unknown scenery
- **WHEN** a dressing file names an asset that the theme does not list as scenery
- **THEN** the check fails and names the file and the asset
