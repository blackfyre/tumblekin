# Tasks

The boss approved this change on 22 December 2026. Do not start before `add-sandbox-level` is complete.

## 1. Content in the asset library

- [ ] 1.1 Read a card from a dressing file and the story's order from `assets/story/story.toml`, and check lengths, characters, needed props and the order; verify with one passing and one failing sample for each scenario of the first four `story-content` requirements, except playing in another theme
- [ ] 1.2 Read, check and pack story pictures, each with its own palette; verify with one passing and one failing sample for size, reserved numbers, record and flashes, and with two builds of equal bytes
- [ ] 1.3 Draw previews of cards and story pictures from the packed files; verify that a card with 24 and 120 characters is shown in full, and that `build` and `check` each take at most 10 seconds with one picture of full size
- [ ] 1.4 Describe cards, the order and story pictures in `assets/README.md`; verify that every documented command runs

## 2. Cards and pictures in the game

- [ ] 2.1 Add a test story of two tiny levels that is never offered to players; verify that the shipped story's order does not list them
- [ ] 2.2 Show the card before a story level and the name and text while paused; verify with tests for every scenario of the first four `story-presentation` requirements, and with a screenshot of a paused level that has a refusal in the strip
- [ ] 2.3 Show a sequence of pictures with its controls, by keyboard and by pointer; verify with tests for every scenario of "Picture controls" and "Pictures fill the screen without distortion", and by timing each picture on the boss's machine
- [ ] 2.4 Choose when to show the opening and the ending and which pictures belong to it; verify with tests for every scenario of "Opening pictures", "Ending pictures", "Everyone home", "The ending is true for the player" and "See the pictures again"
- [ ] 2.5 Keep what was seen in a local file; verify with tests for every scenario of "Memory of what was seen", also with a file of 5 KiB and one of an unknown version
- [ ] 2.6 Add the start option and describe it in `README.md`; verify with tests for both scenarios of "Show one part directly"
- [ ] 2.7 Prove that the simulation is not affected and that reduced motion holds; verify with equal state hashes over 3,600 ticks with and without a card, a playback without a card, and tests for the reduced motion scenario and for a level shown in a theme without a card

## 3. Art

- [ ] 3.1 Draw the three shared icons for going on, leaving and showing pictures, and add them to `docs/asset-inventory.md`; verify that `check` passes. The icon for going on is mirrored for going back
- [ ] 3.2 Draw opening picture 1 and show it to the boss; verify that the answer and its date are recorded in `docs/game-brief.md`
- [ ] 3.3 Draw opening pictures 2 and 3 and ending pictures 1 and 4; verify that `check` passes and that each record states its originality review and that it contains no words
- [ ] 3.4 Draw ending picture 2, and ending picture 3 with the waiting Shiba lying down, chin on paws; verify that `check` passes and that the preview shows this Shiba beside the last frame of `walker.impact`
- [ ] 3.5 Draw variant 2b from picture 2, with a full row and the empty mug hooks; verify that `check` passes and that the row has no gap
- [ ] 3.6 Draw variant 3b from picture 3, with the toymaker lifting a mug from the stump; verify that `check` passes and that no Shiba waits or is wound in it

## 4. Completion

- [ ] 4.1 Run the four commands under "Checks" in `AGENTS.md` in both workspaces, then `build`, `check` and `preview`; verify that all pass
- [ ] 4.2 (boss) Look at the opening, both forms of the ending and three cards with the start option; verify that the answer, its date and anything to redraw are recorded in `docs/game-brief.md`

## Workflow follow-up

- The change that adds story levels puts the names and texts of `docs/story/lantern-falls.md` into the dressing files, supplies the results that the ending reads, and gives each level a stored solution that rescues every walker.
