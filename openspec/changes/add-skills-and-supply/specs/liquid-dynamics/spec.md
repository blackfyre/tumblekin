# Spec Delta

## MODIFIED Requirements

### Requirement: Bodies act on liquid
Solid bodies SHALL displace liquid, except a swimmer as "Swimmers and liquid" says. Verified by F5.

#### Scenario: Floating body raises the level
- **WHEN** the 40 × 40 cell crate with half the liquid's density floats at rest in the pool 200 cells wide
- **THEN** the average liquid level is 3 to 5 cells higher than before the crate was added

## ADDED Requirements

### Requirement: Swimmers and liquid
A walker that swims SHALL NOT displace or push liquid, and liquid SHALL NOT push it through buoyancy or flow. The rules of "Swim" in `walker-skills` move it instead, also in a current. This SHALL begin when its speed against the liquid is below 60 cells per second, and SHALL last until it has left the liquid. Before that, and in all other states, it is an ordinary solid body. The boss accepted this exception on 23 December 2026.

#### Scenario: Swimmers do not raise the level
- **WHEN** 10 walkers that can swim have been swimming for 10 simulated seconds in the closed pool 200 cells wide, which held 5,000 particles at rest before
- **THEN** the average liquid level over the next 5 simulated seconds is less than 1 cell away from the level in the same seconds of a run without walkers

#### Scenario: Swimmer that plunges in
- **WHEN** a walker that can swim falls into the same calm pool at 180 cells per second
- **THEN** it pushes particles aside while its speed against the liquid is at least 60 cells per second, so that their positions differ from those in the same ticks of a run without walkers
