# Tasks

The boss approved this change on 23 December 2026. Do not start before `add-skills-and-supply` is archived. `add-gamepad-controls`, the feasibility test on the TrimUI Smart Pro and `add-story-presentation` come after it (decision 96).

## 1. Look and words first

- [ ] 1.1 Draw one raised walker walking, the remains, the button for the side and the meter, in both colourways, as "Pictures" in `design.md` says; verify with a picture of 20 raised among 80 living walkers at real size, in colour and in grey, and that the line of a raised walker with its dark edge reaches 3:1 in front of the moon and of its light on the water
- [ ] 1.2 (boss) Judge these pictures and their tone, among them the proposed outline of the echo, the key of light and dusk read as lamplight. The words are approved; verify that the answer and its date are recorded
- [ ] 1.3 Get the messages from the story writer; verify that each fits its place in the strip in the shared typeface

## 2. Simulation

- [ ] 2.1 Add the mode to the level, and remains with their limit; verify with tests for every scenario of "Remains", and that the state hashes of the first mode do not change over 3,600 ticks
- [ ] 2.2 Add raised walkers and the raise skill; verify with tests for every scenario of "Raise", "Raised walkers" and "Only the living count". Add a scenario for a raised walker that stays in the bucket and one for remains on the resting arm: see "On the resting catapult" in `design.md`
- [ ] 2.3 Add burst and wall; verify with tests for every scenario of "Burst", "Wall" and "End of a wall"
- [ ] 2.4 Add the two sides and the meter; verify with tests for every scenario of "Two sides", "Dark skills have no number", "The meter" and "Held on the dark side"
- [ ] 2.5 Connect Clear all; verify with tests for every scenario of "Clear all in the second mode"
- [ ] 2.6 Prove exact playback in this mode; verify with the repeatability test, with 1 and 16 threads, over a session that uses all 13 skills, Clear all and a full meter

## 3. Game

- [ ] 3.1 Start the mode with F2 and `--two-sides`; verify with tests for every scenario of "A second mode"
- [ ] 3.2 Lay out the strip for this mode; verify with tests for every scenario of "The strip in the second mode"
- [ ] 3.3 Show the side, the skills, the meter, the preview and refusals; verify with tests for every scenario of "The side is visible", "Words of the mode" and "Seen before it is used", and with a screenshot of each side at 1920 × 1080 and 3440 × 1440, in colour and in grey
- [ ] 3.4 Describe the mode on the help page, in `README.md` and with sheets in `docs/tools.md`; verify that every key of the mode is named and that each number agrees with its constant
- [ ] 3.5 Hand the sentence on stepping in `design.md` to whoever carries `add-gamepad-controls`; verify that its specification has it, or that the producer has recorded why not

## 4. Art

- [ ] 4.1 Draw the remaining pictures of the raised walker, the three skills and their effects, with paper tags for the skills; verify that a wall looks no longer than the place where it stops walkers, on a bank and on the floor of a pool, and with `build`, `check` and `preview` of the asset tool

## 5. Completion

- [ ] 5.1 Run the checks in `AGENTS.md`, and measure the tick with 100 walkers, 50 of them raised and 20 swimming, 30 remains, 30 crates and 5,000 particles; verify that the limits of `simulation-timestep` hold
- [ ] 5.2 Have the change reviewed, because it changes walker states and the replay; verify that no blocking finding is open
- [ ] 5.3 (boss) Play the mode and judge the meter, the length of the hold and the waiting; verify that the answer and its date are recorded
