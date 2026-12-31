# Tasks

The boss approved this change on 23 December 2026. Do not start before `add-sandbox-level`, `add-skills-and-supply` and `add-necromancer-mode` are complete (decision 96), and before the layout has been compared with the new strip: see "Note: the new strip" in `design.md`.

The points on stepping and Clear all were added on 31 December 2026 by `add-skills-and-supply`. Add the other points under "Note: the menu" and "Note: the skills and the second mode" in `design.md` to the specification first.

## 1. Mapping

- [ ] 1.1 Add the module that turns a plain description of a gamepad into commands and directions, with the layout of the design; verify with a test that every `Command` and every button of the strip can be reached, and with tests for every scenario of "Deliberate commands"
- [ ] 1.2 Give aim and scrolling variable speed; verify with tests for every scenario of "Sticks", and that the tests for keyboard and mouse still pass unchanged

## 2. Game

- [ ] 2.1 Switch on `bevy_gilrs`, fill the description from Bevy and add the row to `docs/dependency-inventory.md`; verify that `cargo deny --locked check` passes and that `cargo tree -p sim` lists no new crate
- [ ] 2.2 Name the controls of the device used last in the help page and in messages; verify with tests for every scenario of "Texts follow the device", and with a screenshot of the help page at 1920 × 1080 and 3440 × 1440
- [ ] 2.3 Pause when the gamepad in use is disconnected; verify with tests for every scenario of "Gamepads come and go"
- [ ] 2.4 Prove that the device does not matter to the simulation; verify with a test for "Same actions from another device"

## 3. Completion

- [ ] 3.1 Describe the layout and `libudev` in `README.md`; verify that the table equals the help page
- [ ] 3.2 Run the checks in `AGENTS.md` and the tick cost of `add-sandbox-level`; verify that all pass
- [ ] 3.3 (boss) Play the practice level with a gamepad only, and judge the layout and the speed of the aim; verify that the answer, its date and the model of the gamepad are recorded
