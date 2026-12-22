# Spec Delta

## Purpose

Defines how simulated time advances, that identical input always gives an identical result, and how much time a simulation tick may take on the target machine.

## ADDED Requirements

### Requirement: Fixed timestep
The simulation SHALL advance in ticks of exactly 1/60 of a simulated second, with the same number of internal substeps in every tick. When the machine cannot keep up, the simulation SHALL run slower than real time and SHALL NOT change the tick length or skip ticks. Verified by F1.

#### Scenario: Slow frame
- **WHEN** one displayed frame takes 200 ms
- **THEN** every tick simulated afterwards still represents 1/60 of a second
- **AND** the state after tick N equals the state after tick N of a run without the slow frame

### Requirement: Repeatable results
For the same build on the same machine, the same starting scene, seed and tick-numbered inputs SHALL produce a bit-identical simulation state after every tick. Verified by F1.

#### Scenario: Separate processes
- **WHEN** the reference scene runs for 3,600 ticks in 10 separate processes with the same inputs
- **THEN** the state hashes of all 10 runs are equal at every tick

#### Scenario: Different thread counts
- **WHEN** the reference scene runs with 1, 4 and 16 worker threads
- **THEN** the state hashes are equal at every tick

#### Scenario: With and without a window
- **WHEN** the same inputs run once without a window and once in the displayed application
- **THEN** the state hashes are equal at every tick

#### Scenario: The check detects a difference
- **WHEN** one input is moved by one tick
- **THEN** the comparison reports the first tick at which the hashes differ

### Requirement: Tick cost
On the target machine, a release build running the reference scene without a window for 3,600 ticks SHALL complete 99% of ticks within 8.0 ms each and every tick within 16.0 ms, including terrain changes and liquid. Verified by F2.

#### Scenario: Reference load
- **WHEN** the reference scene runs with 5,000 liquid particles, 100 walkers, 30 crates, repeated throws and repeated terrain removal
- **THEN** the 99th percentile tick time is at most 8.0 ms and the maximum is at most 16.0 ms

### Requirement: Smooth presentation
On the target machine, the displayed reference scene SHALL run as a native Wayland client at 3440 × 1440 on the 60 Hz mode, and at most 18 of 3,600 consecutive frame intervals SHALL exceed 25 ms. Verified by F3.

#### Scenario: One minute on the target display
- **WHEN** the displayed reference scene runs in fullscreen for 3,600 frames after a 5-second warm-up
- **THEN** at most 18 frame intervals exceed 25 ms
- **AND** the record shows that the window used Wayland and the Intel Arc Pro B50
