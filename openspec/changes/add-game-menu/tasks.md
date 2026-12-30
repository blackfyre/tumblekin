# Tasks

The boss approved this change on 23 December 2026. Do not start before the game plays sound (tasks 3.1 to 3.6 of `add-sound`). Do not archive this change before `add-sound` is archived. Do not archive it before round 2 of `repaint-quiet-valley` is built either: "Strip at 1920 × 1080" promises one row, and "Slow play stays discreet" a slip above the strip, and the game has neither until then (decision 95 in `docs/game-brief.md`). The new tool strip, which is that round 2 and task 2.4 of `add-skills-and-supply`, comes after section 2. Section 4 starts after sections 1 to 3, with its trial. The building in section 4, from task 4.3 on, starts after the rules of `add-skills-and-supply` are built (decision 117).

## 1. Menu

- [x] 1.1 Check the ADRs through the framework's gateway; verify that this file or `design.md` cites what was found, or says that the gateway was not available. Tried again before section 1 on 23 December 2026: the gateway was not available, so no ADR was checked
- [x] 1.2 Add the pages, their entries and their use by keyboard and mouse, in a module without Bevy; verify with tests for every scenario of "Use by keyboard alone and by mouse alone", "Other keys in the menu", "Readable pages" and "Calm pages"
- [x] 1.3 Connect the menu to the game and to Escape; verify with tests for every scenario of "Menu during a level", "Opening the menu", "Controls page" and "Play stands still under the menu"
- [x] 1.4 Open the menu at the start, and go past it with a level or a replay; verify with tests for every scenario of "Menu at the start" and "Start past the menu", and that the existing tests and examples of `crates/game` pass without a change to how they start
- [x] 1.5 Add the levels page; verify with tests for every scenario of "Levels page". "Another level" is tested with `trial-swim`. "Only the practice level" was tested before there was a trial level
- [x] 1.6 Prove that the menu does not affect the simulation; verify with a test for "Same actions with and without the menu"

## 2. Tool strip

- [x] 2.1 Draw `icon.game-menu` and add it to the contract and `docs/asset-inventory.md`; verify with `build`, `check` and `preview` of the asset tool. Drawn on 23 December 2026, and `strip.rs` uses it
- [ ] 2.2 Add the menu button and take out the two buttons for replays; verify with tests for every scenario of "Controls that the menu takes over". Built. "Strip at 1920 × 1080" waits for the 10 skills and 6 tools of `add-skills-and-supply`

## 3. Settings

- [x] 3.1 Read and write the settings file; verify with tests for every scenario of "Settings are kept", "Unsuitable settings file" and "Saving may fail"
- [x] 3.2 Add the options page with screen, moving colours and colours; verify with tests for every scenario of "Settings on offer", "Reduced motion wins at the start" and "Start options win"
- [x] 3.3 Add sound and both volumes; verify with tests for every scenario of "Volumes" and "Volume and mute"

## 4. Saved games

Saved games are added only if the trial in 4.1 proves that loading is fast and exact (decision 67). From the first beta on they must load in later versions (decision 68). `specs/saved-games/` describes way B of `design.md`. If the trial leads elsewhere, revise it before building. The trial passed, and way B, storing the whole state, is built after the rules of `add-skills-and-supply` (decision 117). Do not start 4.3 before that. If the section waits, move it with its specification to a change of its own, so that the menu and the options can be archived.

- [x] 4.1 Try both ways, outside the shipped game; verify that every cell of "What the trial measures" in `design.md` that says yes has a value in `docs/sandbox-results.md`, and name the row of "How the trial decides" that applies. Measured on 29 December 2026: the first row applies, "Build B at once. A is not built"
- [x] 4.2 (boss) Decide from the trial whether and when saved games are built, knowing that a level goes on differently in a later version; verify that the answer and its date are recorded. Answered on 30 December 2026: "After the rules of the new skills are built, so their saved data is written once" (decision 117 in `docs/game-brief.md`)
- [ ] 4.3 Record the reason for each new dependency or feature in `docs/dependency-inventory.md`; verify that `cargo deny --locked check` and the limits of `simulation-timestep` pass
- [ ] 4.4 Write and read the state and the slot files; verify with tests for every scenario of "Saving", "Loading", "Size and time", "Unsuitable saved games", "Faulty files do no harm" and "Saved games stay local"
- [ ] 4.5 Add the page with its slots and questions; verify with tests for every scenario of "Eight slots" and "Replace and delete", by keyboard alone and by mouse alone
- [ ] 4.6 Have the section reviewed, because it reads files and replaces the running state; verify that no blocking finding is open
- [ ] 4.7 (boss) Confirm or change the draft of what the beta contains, in `docs/game-brief.md`, which decision 70 amends; verify that the answer and its date are recorded in `docs/game-brief.md`
- [ ] 4.8 Before the first beta, prove that saved games last; verify with tests for every scenario of "Saved games last from the first beta" and "State after loading in a later version", and with a sample file kept for each released version from then on

## 5. Completion

- [ ] 5.1 Go through "Effects on other changes" in `design.md`; verify that each open point is in the change that it names, or that the producer has recorded why not
- [ ] 5.2 Describe the menu, the keys, the start options and the place of settings and saved games on the help page and in `README.md`; verify that both name the same keys. Done except for saved games, which are not built
- [ ] 5.3 Draw each page at 1280 × 400, 1920 × 1080 and 3440 × 1440, in both colourways and in grey; verify that a person who did not build it finds nothing cut, covered or unreadable. The example `menu_pictures` of `crates/game` draws them. The look by another person is open
- [x] 5.4 Run the checks in `AGENTS.md`; verify that all pass
- [ ] 5.5 (boss) Use the menu, with saved games if they are built, once with the mouse alone and once with the keyboard alone, set both volumes by ear, restart, and judge start, wording and steps of volume; verify that the answer and its date are recorded

## 6. The game shows its state

Approved by the boss on 24 December 2026 (decision 78). Sections 4 and 5 do not have to wait for it, but 5.1 to 5.5 also cover it when the change is completed.

- [x] 6.1 Check what Bevy can do before the first picture, and what is left when no window opens, on Linux and as far as possible on Windows; verify that `design.md` states the time from the start of the program to the first picture, what is seen meanwhile, and how it was measured. Stop and ask when the window cannot open before the files are read
- [x] 6.2 Open the window first and add the loading page; verify with tests for every scenario of "Window before loading", "Loading page" and "Leaving while the game loads"
- [x] 6.3 Measure how long each level takes to start, and add the page for slow ones; verify with tests for every scenario of "Loading later on", and that `docs/sandbox-results.md` has the times
- [x] 6.4 Add the problem page; verify with tests for every scenario of "Problem page", "Use of the problem page", "Pages without the packed files" and "Theme art", and by starting a copy of the release package with one file removed
- [x] 6.5 Count dropped time and show "Running slow", with its line on the controls page; verify with tests for every scenario of "Slow play is shown" and "Slow play stays discreet"
- [x] 6.6 Correct what `README.md` says about starting the game and about missing files; verify that it matches the pages
- [ ] 6.7 (boss) See the loading page, the problem page and "Running slow", each brought about on purpose, and judge wording and discretion; verify that the answer and its date are recorded
