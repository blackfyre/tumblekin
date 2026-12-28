# Proposal

## Why

The boss wanted a simpler catapult than the lantern tower, without the stone face (decisions 84 and 88 in `docs/game-brief.md`). On 27 December 2026 the boss saw a sketch of a plain low catapult and an animation of its throw, and answered "Yes to all" to three questions: the motion of the new throw, Shibas that stay in the basket once they are in, and the quiet valley as the direction for the pictures, with some warmth back at dusk. This change plans the first two. It does not plan the scenery.

**Status:** approved by the boss on 27 December 2026 (decision 93 in `docs/game-brief.md`), with these answers to "Decisions for the boss": (1) yes, the bucket may collect everyone who walks onto it; (2) no way out without firing until the boss has played; (3) its rules are built now, before the supply of `add-skills-and-supply`, and its final pictures once the colours of the quiet valley are settled; (4) the teal ribbon goes on the rear strut.

| Part | State |
|---|---|
| The low catapult on wheels without a stone face, its motion, and Shibas that stay in the basket | Agreed by the boss from a sketch and an animation |
| When staying starts and ends, the direction in which Shibas are thrown, every number, the look of its states | **Proposal** |

The boss says "basket". The specifications already call the same part the **bucket**, so this change does too.

**Depends on** no other change for its rules. Its final pictures wait until the colours of the quiet valley are settled.

**Archive order:** any. It replaces no requirement that an open change also replaces.

## What Changes

- **The machine.** A low timber frame on four wheels, a twisted rope bundle, one arm with a bucket at its end, a padded crossbar and a winch. The lantern tower, its counterweight and its stone face go.
- **The throw.** The arm lies level, snaps up in about half a second, hits the crossbar at 66 degrees, bounces back a little, and is wound down again. Shibas fly in a lower arc and land closer together. In the trial 8 of 10 landed within 35 cells, against 109 cells today.
- **Shibas stay in the bucket.** Once in, they walk to and fro there until the catapult throws them. They are thrown facing forwards.
- **Nobody is stuck for good.** The bucket keeps Shibas only while the player can still fire. Deep water, a crate, or clearing the level also frees them.
- **Winding can be seen without colour:** four lamps that light one after another, and a latch that drops when the catapult is ready.
- **BREAKING:** the recorded solution of the practice level rescues nobody and is recorded again. Replays from older versions do not play, as after every new version.
- **BREAKING for the player:** a crowd can no longer walk over the resting arm to the other side. It is collected.

Out of scope:

- aim or strength as a control. The game has only Fire, and it stays so;
- the background, the ground, the tool strip and the colours of the quiet valley, which need a change of their own;
- new sounds, story levels, and speed on the TrimUI Smart Pro;
- changes to `add-skills-and-supply` and other open changes. `design.md` lists the text that they need.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `launch-mechanics`: new distances, the stop and the bounce, staying in the bucket and its end, and the direction of thrown walkers.
- `sandbox-level`: how many walkers a shot brings over the pool.
- `level-view`: the state of the catapult can be seen without colour and without a counterweight.
- `asset-presentation`: the parts and poses of the new machine.
- `lantern-falls-props`: a place for the ribbon, because the pole above the roof goes.

## Impact

- `crates/sim`: the catapult, the walking rule at the bucket, the state hash, the practice level, the reference scene, tests, and `sandbox.replay`.
- `assets/collision/catapult-arm.toml`, the five `catapult` assets in `assets/contract.toml`, their pictures and records, the two proof scenes and the previews.
- `crates/game`: the order in which the parts are drawn. The two values that the art follows keep their names.
- `docs/tools.md`, `docs/sandbox-results.md`, `docs/asset-inventory.md`, `docs/assets.md`, `docs/screenshots/`, `assets/README.md` and `docs/story/lantern-falls.md`.
- No new dependency and no new file format.

## Decisions for the boss

1. **May the bucket collect everyone who walks onto it?** Then a crowd gets past the catapult only below the arm, over a bridge, or by a shot. Recommended: yes. It follows from "stay in the basket", and Block still holds Shibas back.
2. **A way to let Shibas out without firing?** Recommended: not now. Judge it when playing. A control would need a button and a key.
3. **When is it built?** Recommended: its rules before the supply of `add-skills-and-supply`, because Gather and the number of shots depend on them, and its final pictures after the colours of the quiet valley are settled. Until then it has plain shapes and stays off `main`.
4. **The teal ribbon on the catapult.** The pole that carried it goes. Recommended: tie it to the rear strut of the frame. No level uses it yet.
