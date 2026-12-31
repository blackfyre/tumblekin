# Proposal

## Why

The boss wanted a simpler catapult than the lantern tower, without the stone face (decisions 84 and 88 in `docs/game-brief.md`). On 27 December 2026 the boss saw a sketch of a plain low catapult and an animation of its throw, and answered "Yes to all" to three questions: the motion of the new throw, Shibas that stay in the basket once they are in, and the quiet valley as the direction for the pictures, with some warmth back at dusk. This change plans the first two. It does not plan the scenery.

**Status:** approved by the boss on 27 December 2026, with the four recommendations below (decision 93 in `docs/game-brief.md`). The rules are built, with plain shapes, on the branch `rebuild-catapult`. They stay off `main` until the final pictures are in. The boss accepted those on 31 December 2026 (decision 150), and the change is on `main` since that day. On 29 December 2026 the boss accepted look A for the pictures and the rule for crates: "Yes to all four". On 30 December 2026 the boss played it, kept the throw and the staying, and asked for a way out without a shot (decisions 122 to 125). On the same day the boss played that too, accepted it, and asked that Fire closes an open basket and shoots (decisions 136 to 138). The boss also finds that calling the Shibas back makes the level too easy (decision 139). It stays free for now, and is judged again in the first real levels (decision 140).

| Part | State |
|---|---|
| The low catapult on wheels without a stone face, its motion, and Shibas that stay in the basket | Agreed by the boss from a sketch and an animation. Decision 98 opened the look again |
| Look A, the pull-along toy with two large red disc wheels | Accepted by the boss on 29 December 2026. This settles what decision 98 left open |
| How long a crate may keep Shibas down | Accepted by the boss on 29 December 2026: see "The bucket keeps nobody for good" below |
| When staying starts and ends, the direction in which Shibas are thrown, every other number, the look of its states | Approved as part of this change (decision 93). The boss kept the throw and the staying after playing (decisions 122 and 123) |
| A click on the basket folds its side down and all walk out, and another click closes it | The boss's words (decision 125) |
| Which side folds, and what a click means with a tool chosen | Accepted by the boss after playing (decisions 136 and 138) |
| Fire on an open basket closes it and shoots | The boss's words (decision 137) |
| How exactly it closes and shoots, and the hint about the click | Accepted by the boss after playing, on 31 December 2026 (decision 149). See "Opening the bucket" in `design.md` |

The boss says "basket". The specifications already call the same part the **bucket**, so this change does too.

**Depends on** no other change for its rules. Its final pictures follow the plan of the new look, `repaint-quiet-valley`, which the boss approved on 29 December 2026 (decision 107). They need its palette, which is taken in since 30 December 2026. The boss accepted the rules on 31 December 2026 (decision 149).

**Archive order:** any. It replaces no requirement that an open change also replaces.

## What Changes

- **The machine.** A low timber frame on wheels, seen from the side with two large red discs, a twisted rope bundle, one arm with a bucket at its end, a padded crossbar and a winch. The lantern tower, its counterweight and its stone face go.
- **The throw.** The arm lies level, snaps up in about half a second, hits the crossbar at 66 degrees, bounces back a little, and is wound down again. Shibas fly in a lower arc and land closer together. In the trial 8 of 10 landed within 35 cells, against 109 cells today.
- **Shibas stay in the bucket.** Once in, they walk to and fro there until the catapult throws them. They are thrown facing forwards.
- **The player can open the bucket.** A click on it folds its outer side down, the one where Shibas come in, and all walk out there. Another click closes it. Fire closes it too, and shoots at once. It needs no new key and no button.
- **The bucket keeps nobody for good.** It keeps Shibas only while it is closed and the player can still fire. Deep water, a crate, or clearing the level also frees them. When one crate lands in the bucket, everyone is up within 10 seconds in at least 99% of drops, with rare cases of about 20 seconds. Crates elsewhere are another matter. There some Shibas may stay trapped in narrow pits or under several crates: below one crate in a pit less than 20 cells wide, and with two or three crates also in wider ones, in 4 and 5 of 960 drops each. Digging away the ground below them usually frees them, but not always: it freed everybody in all 20 digs of one series, and in another one Shiba was still down after 150 seconds in 4 of 20. Removing the crates always did in that second series, but the player has no tool for that.
- **Shut-in water no longer stops the catapult.** A step of a bridge below the arm can shut in water there, and the arm then never came to rest. In this rare case the water passes through the arm until the next shot. Everywhere else it acts on the arm as before. The boss has not judged this yet.
- **Winding can be seen without colour:** four lamps that light one after another, and a latch that drops when the catapult is ready.
- **BREAKING:** the old recorded solution of the practice level rescues nobody. The new one, of 29 December 2026, rescues all 20. Replays from older versions do not play, as after every new version.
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

- `launch-mechanics`: new distances, the stop and the bounce, staying in the bucket and its end, opening the bucket, getting up after a crate, and the direction of thrown walkers.
- `sandbox-level`: how many walkers a shot brings over the pool.
- `level-view`: the state of the catapult can be seen without colour and without a counterweight, how the player opens the bucket, and a hint about it.
- `asset-presentation`: the parts and poses of the new machine, also with an open bucket.
- `lantern-falls-props`: a place for the ribbon, because the pole above the roof goes.

## Impact

- `crates/sim`: the catapult, the walking rule at the bucket, the state hash, the new action, the word for it in recordings, the practice level, the reference scene, tests, and `sandbox.replay`.
- `assets/collision/catapult-arm.toml`, the seven `catapult` assets in `assets/contract.toml`, their pictures and records, the two proof scenes and the previews.
- `crates/game`: the order in which the parts are drawn, the click and Enter on the bucket, messages, the hint and the help page. The two values that the art follows keep their names.
- `docs/tools.md`, `docs/sandbox-results.md`, `docs/asset-inventory.md`, `docs/assets.md`, `docs/screenshots/`, `assets/README.md` and `docs/story/lantern-falls.md`.
- No new dependency. The replay format stays version 1 and gets one more word, `bucket`, as it got `swim` before. A replay belongs to one build anyway.

## Decisions for the boss

The boss approved all four recommendations on 27 December 2026 (decision 93).

1. **May the bucket collect everyone who walks onto it?** Then a crowd gets past the catapult only below the arm, over a bridge, or by a shot. Recommended: yes. It follows from "stay in the basket", and Block still holds Shibas back.
2. **A way to let Shibas out without firing?** Recommended: not now. Judge it when playing. A control would need a button and a key. **Replaced on 30 December 2026** by decisions 124 and 125: a click on the bucket opens it, without a button or a key of its own.
3. **When is it built?** Recommended: its rules before the supply of `add-skills-and-supply`, because Gather and the number of shots depend on them, and its final pictures after the colours of the quiet valley are settled. Since then the colours were settled (decision 99) and the look too, and the plan of the new look is approved (decision 107). The new look is on `main` since 30 December 2026. The boss accepted the rules on 31 December 2026 (decision 149), so the pictures follow. Until they are accepted it stays off `main`.
4. **The teal ribbon on the catapult.** The pole that carried it goes. Recommended: tie it to the rear strut of the frame. No level uses it yet.
