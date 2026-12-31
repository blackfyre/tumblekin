# Design

## Context

Read on 27 December 2026: `crates/sim/src/catapult.rs`, `walker.rs`, `simulation.rs`, `sandbox.rs`, `replay.rs`, `crates/game/src/painter.rs`, `assets/contract.toml`, the specifications, and the open changes. A trial ran in a copy outside the project. Its code is evidence and is not moved into the game: the shipping code is written again.

Today a motor turns a level arm of 72 cells to 49 degrees and holds it there for a second. The arm is a real body, so it carries, throws and can be blocked. That principle stays.

## Goals / Non-Goals

**Goals:** a throw that looks like a snap against a crossbar; a landing area that the player can learn; a full bucket without skill; no Shiba that the bucket keeps for good.

**Non-Goals:** aim or strength, a simulated rope, a frame that collides, new sounds.

## Decisions

### The machine

All lengths in cells. "Along the arm" is measured from the hinge.

| Part | Today | New |
|---|---|---|
| Hinge in the practice level | column 530, height 210 | column 518, height 210, 6 above its ground |
| Arm | 72 long, 4 thick | 60 long, 4 thick, level at rest |
| Bucket, along the arm | 72 to 32 | 60 to 36 |
| Lips | 3 high, both | outer 8, inner 3, both 2 thick |
| Stop | 49 degrees (0.85 rad) | 66 degrees (1.15 rad) |
| Crossbar | none | touches the arm at most 18 along it |

- The frame, wheels, rope bundle, crossbar and winch are pictures. No body touches them, as today. The stop is the limit of the joint.
- The arm's end stays at column 458, level with the bank, so walkers still walk in on the level. That moves the hinge by 12.
- The lips count for bodies only. Walkers on their feet pass them, as today.

### The motion

| Phase | Time | Rule |
|---|---|---|
| Swing | about 30 ticks, 0.5 s | The motor starts at 55% of 2.8 radians per second and gains most at the beginning, as twisted ropes do. The speed depends only on the angle |
| Bounce | 26 ticks | 0.12 rad back within 8 ticks and at the crossbar again after 16. Then a third of that within 10 |
| Held | until 60 ticks after Fire | At the crossbar |
| Winding down | about 2.3 s | 0.5 radians per second, as today |
| Winding up | 60 ticks | At rest. The tension rises from 0 to 1, as today |

It is ready again about 198 ticks after Fire, against 179 today.

- **Why a motor and not a spring:** with a real spring or a weight, the load changes the distance. The motor is strong enough that the load hardly matters.
- **The bounce is a fixed curve** counted from the hit. The count belongs to the state, so it enters the state hash, and a saved game has to keep it.
- **Not a faster snap:** the speed of the arm's end sets the distance. At 2.9 radians per second 1.6% of the Shibas were lost, at 2.8 0.2%, at 2.7 none of 1,280. If the build at 2.8 misses its limit for losses, 2.7 is the first answer. The boss saw 2.8.

### Staying in the bucket

**It starts** when a walker stands on the floor of the bucket, more than 4 cells from its outer end. From then on it turns round 4 cells before the outer end and 3 before the inner end, as at a wall. It also starts while the arm lies level and is still being wound.

**It ends** in the same tick when one of these happens:

| What | Then |
|---|---|
| The catapult fires | Every walker on the arm is thrown, facing the way of the throw |
| The player opens the bucket | It walks out on the outer side: see "Opening the bucket" |
| The player can no longer fire in this level, because the level does not offer Fire or its number is used up | It walks out on either side, as today |
| Water 8 deep, a crate or another body moves it, or it stands on a crate in the bucket | It floats, falls or walks out by the usual rules |
| Clear all, or the level starts again | It is gone |

**Why the bucket keeps nobody for good:** the catapult always becomes ready again, which is a requirement already, so while Fire is offered the player can always end it, with a shot or by opening the bucket. Water that a step of a bridge shuts in below the arm used to stop it just above level for good. Now, in that one case, the water passes through the arm until the next shot. Until the arm only lies level would be too short: the water lifts the ready arm again, the arm then carries nobody, and walkers go past the bank below it and drown. Fire ends it, so every throw meets the water as before. It is part of the state hash, and starting the level again ends it. When Fire is not offered, the bucket keeps nobody. Without Fire's number there is no limit today, so the second row needs a test only once `add-skills-and-supply` has built the supply.

What the player does meanwhile:

| Action | Result |
|---|---|
| Remove or Dig below the catapult | The hinge is fixed in the level, so the machine stays where it is, as today, and those aboard stay |
| Remove the bank | Nobody else gets in on the level. Those aboard stay and can be thrown |
| Pour | Below 8 cells they stay. From 8 cells the water carries them off |
| Dig or Bridge given to one aboard | No ground is there to dig or build on. It walks on in the bucket |
| Block given to one aboard | It stands still and turns the others. Whoever is in stays in, and nobody comes past it |
| A crate dropped on them | They are bodies. Below a crate that rests on them they crawl out before they get up, because a walker on its feet holds nothing up. They stay again if they stand on the floor of the bucket. A tilted crate can knock down those who are up, so in 7 of 4,752 drops it took longer than 10 seconds, at most 16.0. In a later check by QA it was 3 of 950 drops, and the longest took 20.6 seconds. The boss accepted this on 29 December 2026: with one crate in the bucket everyone is up within 10 seconds in at least 99% of drops, with rare cases of about 20 seconds. Elsewhere some may stay trapped in narrow pits or under several crates. Removing the crate frees them, and digging usually does. The player has no tool that removes a crate. Measured in pits: one crate only below 20 cells of width, two or three also in wider pits, with somebody still down after 180 seconds in 4 and 5 of 960 drops each. See "Pits" in `docs/sandbox-results.md` |

No walker gets a new state. Position, phase and supply decide, so a walker cannot keep a wrong mark.

**Facing forwards is needed.** The first trial of the rule let them pace and changed nothing else. Half of them were then thrown facing backwards and walked back into the pool: after 7 seconds only 247 of 320 stood behind it. Some also stood on the outer edge at the moment of the shot and were left behind. With the distance of 4 cells and the turn forwards it was 637 of 640.

**Alternative:** they stand still in rows. That is calmer to look at but needs a picture for all four walker sets. Judge it after playing.

### Opening the bucket

The boss, 30 December 2026: "Click the basket: its side folds down and all walk out; click again to close it" (decision 125). The boss played it on the same day and accepted which side folds and what a click means (decisions 136 and 138). Fire on an open bucket: "No, Fire should close the basket and shoot" (decision 137). The rest below is the smallest rule that does this. The boss played it and said on 31 December 2026 that the rules are finished (decision 149).

| Question | Rule | Why |
|---|---|---|
| Which side folds | The outer one, where walkers come in. The inner side still turns them, so all leave the way they came | It lies level with the bank. On the inner side they would walk on past the catapult, in the practice level into the pool |
| Who walks up while it is open | Walks in, turns at the inner side and walks out again | Nothing new is needed for it. A closed door would need a rule of its own |
| What a click means | With no skill or tool chosen, a click on the bucket opens or closes it, also with a walker under the pointer. With one chosen, the click does what that skill or tool does and never opens the bucket | So a skill can be given to a walker in the bucket, and a click for something else cannot open it. A click in the level without a tool did nothing before |
| By keyboard | The same with the aim (W, A, S, D) and Enter. A walker chosen with Tab counts as a choice, so Enter does not open the bucket then | No new key |
| Fire while it is open | The side closes and the arm throws in the same tick, with one command. Fire is available exactly when it would be with a closed bucket: refused while the arm is away or being wound, and the bucket then stays open | The boss's words. Closing takes no time in the simulation, so nothing has to wait |
| Who is thrown then | Everyone whose middle is past the middle of the side, as from a closed bucket. Whoever is further out has left: it stays on its feet and goes on with what it does. While the arm is away, nobody at the edge steps into its place, also when something on the bank turns them round | On the outermost cell the side stands in the walker. Thrown from there, it would be knocked over and fly nowhere |
| Something in the way of the side at that moment | The arm throws all the same. The closing side pushes a crate as usual, while the arm rises | No shot can wait for good, because none waits. In a trial with crates at 23 places nobody was lost and the arm always reached the crossbar, as after closing 60 ticks earlier |
| A click on the bucket right after Fire | Refused, because the arm is away. It starts nothing | The usual rule |
| Opening while the arm is away | Refused until the arm lies level again | The bucket is in the air |
| Opening while it is being wound | Allowed. Winding goes on | The arm lies level, and walkers come in already |
| A blocking walker | Goes on blocking and holds those behind it back. The player releases it as anywhere else | The usual rule |
| Crates | One that leaned on the side can fall out. One that lies where the side was does not stop it from closing: the side pushes it away, also when it had come to rest | The player has no tool that removes a crate, so a refusal could end every further shot |
| Water | Below 8 cells they walk out through it, from 8 it carries them, as with a closed bucket | The usual rule |
| Start again | The bucket is closed | A level starts with a wound, closed catapult |
| Place of the side | Nothing is built or placed there, also while it is open | It has to be free for closing |

- **Only the outer lip changes.** While the bucket is open it touches nothing. The arm's mass stays, so a closed bucket throws as before. The folded side on the bank is a picture.
- **State:** one more value, in the state hash only while the bucket is open. So every state with a closed bucket keeps its hash.
- **Recording:** one action, `bucket`, which opens or closes. Two clicks before the same tick open and close it. Fire on an open bucket is recorded as `fire` alone, and closes it again in the replay.
- **Hint:** no button shows this, so the game says it in three places. The first time that a walker stays in the bucket, a message says it once in a session. While the player points at the bucket without a tool, the strip says what a click does. The help page has a line. When a skill is chosen and no walker is under the pointer, the refusal names the way: Esc, then a click.
- **Player's word:** the game says "basket", as the boss does.
- **Sound:** that of a skill. New sounds are out of scope.

### How it shows that it is wound

The tension stays a value from 0 to 1. Four lamps on the frame light one after another, as squares that are clearly lighter than unlit ones in grey. When the tension is 1, a latch drops over the arm's end of the winch, so that the outline differs as well. Fire that comes too early is refused with a message, as today.

### Pictures

**Look A, with the red wheels.** The boss accepted it on 29 December 2026: "Yes to all four". It replaces sketch D-c (decision 89 in `docs/game-brief.md`), and settles what decision 98 left open. The motion does not change.

The boss approved the plan of the new look, `repaint-quiet-valley`, on the same day (decision 107). It names what the final pictures show. Its picture of the throw is a guide only: every picture is drawn again for the game (decision 108).

- **Wheels:** four red discs with pale petals and a brass hub, the far pair behind the near one.
- **Frame:** light, of thin poles, with a round rope bundle at the hinge.
- **Bucket:** a shallow carved wooden bowl at the end of a thin arm, with a rope from it to the front wheel.
- **Crossbar:** one only, wrapped in pale rope. See below for its place.
- **Rear strut:** it slopes and carries four lanterns, which are the lamps, and the teal ribbon below them.
- **Latch:** a brass lever.
- **Winding key:** at the back, of brass. It turns while the catapult winds.
- No face and no head.

**Where the game differs from the picture of the throw:**

| In the picture | In the game | Why |
|---|---|---|
| A second crossbar at the top of the arm | It does not exist | "Arm at the crossbar" in `asset-presentation` has one |
| The crossbar about 23 cells from the hinge, measured by hand, and the arm does not touch it | Lower and nearer to the hinge: the raised arm touches it at most 18 cells along the arm. By calculation that is at most about 16 cells above the hinge | The same scenario |
| A bowl shallower than the outline | The outer lip is 8 cells high, as in the outline | Art has to agree with the outline within 1 art pixel |
| Three states of the gear | Nine steps, one for each frame of `catapult.winding` | "In every asset that follows a value, neighbouring frames SHALL differ" |

**Red.** The palette of Lantern Falls has no red. `repaint-quiet-valley` keeps its last three free entries for the wheels, and their shadow uses `timber`. They need a role of their own and a colour in both colourways. They come after the paper entries 210 to 212. The palette of that change is taken in since 30 December 2026. After that the palette is full.

**The winding key** is a picture, and nothing collides with it. It must not look like the key that a stopped Shiba leaves in `add-necromancer-mode`. That one is made of light and stands in the ground. This one is brass, does not glow and sits on the frame.

The final pictures belong to section 4 of `tasks.md`. The new look is taken in since 30 December 2026. The boss accepted the rules on 31 December 2026 (decision 149).

| Asset | Frames | Change |
|---|---:|---|
| `catapult.arm` | 24 | 0.05 rad apart up to 1.15. Was 18 |
| `catapult.sling` | 24 | Bucket and rope |
| `catapult.base` | 1 | Frame, wheels, the one crossbar, ribbon. Much lower than the tower |
| `catapult.winding` | 9 | Winding key, gear, lamps and latch, in nine steps |
| `catapult.hinge` | 1 | The end of the rope bundle |
| `catapult.arm-open` | 3 | The arm without its outer lip, in place of the first three frames of `catapult.arm` while the bucket is open. It opens only while the arm is level, but water that flows in can lift it by up to 1.6 frames |
| `catapult.side` | 1 | The folded side, 8 cells long, on the bank before the arm. It does not collide |

**How they were painted** (31 December 2026). The boss accepted them on the same day (decision 150).

| Point | In the game | Why |
|---|---|---|
| The arm and the front wheel | The arm passes before the wheel, just below its hub. In the guide it passes behind | The arm is what walkers stand on, so nothing may hide it. The wheels are 23 cells high, so that the hub stays free |
| The latch | A brass lever beside the gear. It stands upright, and lies over the gear when the tension is 1. The second lever of the guide, on the rear wheel, is left out | Two levers would leave open which one tells something |
| The ribbon | A piece of scenery of its own, `scenery.ribbon`, and not part of `catapult.base`. In the practice level it is tied round the rear strut of the catapult, clear of the latch in both of its positions. Scenery with `tied` in the dressing is drawn over the devices, and still behind the ground and the walkers | "Ribbons do not mean usable" allows a catapult with a ribbon only after three lantern posts with one. So a level has to be able to leave it out. The practice level is outside the order of the story |
| The space behind the machine | The winding key reaches 51 cells behind the hinge. In the practice level the ground ends at 54 | The reeds there are taken out, because they stood tangled behind the key |
| The areas of two pictures | `catapult.base` is 78 cells wide, was 66. `catapult.winding` is 53 × 34, was 44 × 24 | Large wheels, and the key at the back |

- The bucket has to look open from the bank, although its outer lip stands 8 cells high there.
- **Plain shapes first.** The boss can judge the motion before the art exists: a command draws the assets as flat shapes from the outline and the numbers above. They are marked as placeholders in their records, stay on the work branch and are replaced by painted sources.

## What the trial showed

On the target machine, 27 December 2026, single shots. Distances are from the hinge on flat ground.

| | Today | New |
|---|---|---|
| 8 of 10 land between, load of 10 | 110 to 219 | 151 to 186 |
| Median with 1 / 5 / 10 / 20 | 156 / 151 / 148 / 134 | 164 / 161 / 159 / 158 |
| Highest flight above the ground | 119 to 133 | 66 to 67 |
| Practice level, over the pool, placed evenly | 270 of 320 | 320 of 320 |
| Practice level, lost, placed evenly | 5 of 320 | 0 of 320 |
| Practice level, 10 that walked in and stay | not possible | 637 of 640 over, 2 lost |
| Practice level, 40 / 100 that walked in | not possible | 2,557 of 2,560 / 6,287 of 6,400 over, none lost |
| Ground 100 cells lower | all of 320 lost | all of 320 lost |
| Median tick of the reference scene, three runs | 5.54 to 5.55 ms | 5.46 to 5.49 ms |
| 99th percentile | 7.02 to 7.31 ms | 6.99 to 7.19 ms |
| Longest tick | 8.20 to 12.72 ms | 8.14, 8.42 and **42.68 ms** |

"New" for the flat ground and the walked-in rows is with staying and facing forwards. The other rows are without staying. Each row about the practice level counts who stands behind the pool about 3.5 seconds after the shot.

The state hashes were equal in two processes and with 1 and 4 threads, without staying. The tick of 42.68 ms breaks the limit of 16 ms. It came once in three runs, and its cause was not looked for.

### What the trial did not prove

- **Play by hand.** Nobody had played it when this was written. The boss saw an animation with plain shapes, without staying in the bucket.
- **The TrimUI Smart Pro.** Nothing was measured there.
- **Water and stacks.** Water round the arm, crowds afloat, stacks of crates and shots at 960 cells per second were not tried with this arm. Falling crates were: it became ready again each time.
- **Loads beyond those tested:** more than one shot with 100, mixed loads of crates and walkers, and walkers with skills in the bucket.
- **Staying together with** repeatability and tick cost.
- **Walkers on the arm between the bucket and the hinge.** Today they fly much less far. No valid measurement exists for the new arm.
- **A solution of the practice level.** The old recording rescued 0 (15 before). A simple automatic player rescued 27 to 34 of 60 with the first form of staying, against 6 to 32 before. *Settled on 29 December 2026:* the new recording rescues all 20: see "A new solution" in `docs/sandbox-results.md`.

## What stops working

| What | Why | Answer |
|---|---|---|
| `crates/sim/tests/sandbox.replay` | Shots land elsewhere. The hatch, bridges and timing are the same | A new one is recorded. It rescues 20 of 20 |
| Replays of players | They belong to one build. The game already refuses another build's replay with a message | None. No new message |
| Hashes of the reference scene | Its catapult changes | New baseline in `docs/sandbox-results.md`, with the reason |
| `trial-swim` recordings | It has no catapult | They must still pass unchanged |

## Conflicts with other changes

The producer accepted a proposal for each row on 31 December 2026, and each is written into its change. The answers differ from the last column in these points: the scenario "In the bucket" is taken out, because staying already does this. The list of saved state also gets whether water passes the arm and the strength of the winch. Whether the hit on the crossbar needs a sound is an open question in `add-sound`.

| Change | Conflict | Proposed answer |
|---|---|---|
| `add-skills-and-supply`, `trial-gather` | Its wrong attempt is firing without Gather. With staying, that throws all 10, so the level no longer needs Gather | A trial level for Gather without a catapult. The game designer decides, and the boss sees it because the change is approved |
| `add-skills-and-supply`, "End of a gathering", scenario "In the bucket" | Gather stops walkers up to 16 cells away. The bucket is 24 long, not about 36, so some would stop on the bank and are not thrown | Take the scenario out, or let Gather stop nobody outside the bucket when it is done inside |
| `add-skills-and-supply`, "Soft landing" | A shot lands 75 to 260 cells from the hinge | Take the new distance and measure it again. The lower arc gives the aid less time |
| `add-skills-and-supply`, supply | `trial-gather` offers one shot. A second group would stay for good without the rule about Fire | Its task 2.1 adds the test for "No shot left" if this change is built first |
| `add-skills-and-supply`, Jump and Push | Both can take a walker out of the bucket | Wanted: they are ways out without a shot |
| `add-necromancer-mode` | Raised walkers and remains on the resting arm. A raised walker walks as a living one does | The same rule keeps both. Its owner confirms this, and gets the new distances for "Thrown into the pool" |
| `add-game-menu` | Saved games list the catapult's phase and angle | Add the count since the hit, and whether the bucket is open |
| `add-sound` | One sound for the throw, none for the hit on the crossbar half a second later | The sound designer listens after the art. A new sound needs an addition there |
| `add-gamepad-controls` | Use has to open the bucket when no skill or tool is chosen | It does so with the same command as Enter. The hint has to name its button |
| `refine-lantern-falls-art` | It leaves the catapult out, and its rounds 1 and 2 would change again with the quiet valley | The final pictures of this change follow the approved plan of the new look |
| `repaint-quiet-valley` | The red wheels need its last three palette entries, and the catapult uses its ramps `timber`, `iron`, `gold`, `stone` and `tension` | Its palette is taken in before the painting. It tells whoever carries this change when one of these ramps changes later |
| `add-story-presentation` | None found. No text there names the machine | |
| `add-copper-coast`, `add-glow-deep`, `add-toymakers-bench` (found on 31 December 2026) | Each counts 59 frames for the catapult and 105 for all core assets. The catapult has 63 frames in 7 assets | Each counts again from `docs/asset-inventory.md` when it starts |

**Texts of the story.** `docs/story/lantern-falls.md` says that the toymaker built the catapult for heavy parcels over the river and that it was always a little too strong. That fits. Only the ribbon "on the pole above the roof" has to change. No story text names a stone face. The "island tower" of the story is another building and stays.

## Risks / Trade-offs

- **The bucket is a trap by design** in the plain sense: a crowd that should walk past is collected. A blocker before it, or a way below the arm, is the answer.
- **An open bucket collects nobody,** so whoever forgets to close it waits in vain. The folded side shows it. Fire then closes the side and shoots, so a shot is never refused for it, but it throws only those who are still inside.
- **Opening makes a trial shot cheaper:** a crowd can be called back. The boss finds that this makes the level too easy (decision 139). It stays free for now, and is judged again in the first real levels, which have a goal and limited skills (decision 140).
- **Block and Gather lose a use.** Holding a crowd in the bucket needs no skill any more, so the catapult gets easier.
- **Landing ground matters more.** The lower arc reaches less far up. A wall higher than about 60 cells stops it.
- **Open: a long wait in open water.** In one random scene of the review, with 5 crates and water poured in while the arm came back, the catapult needed between 1,600 and 1,660 ticks to be ready, about 27 seconds. "Water that is shut in does not hold the arm" did not apply there. The cause was not looked for, and older versions were not tried. See "A catapult that never became ready again: fixed" in `docs/sandbox-results.md`.
- **Losses are close to the limit:** a swing 4% faster multiplies them by about eight.
- **The pictures may be painted twice** if a ramp that they use changes after the painting.

## Architecture guidance

The gateway of the framework could not be reached in this session, so no ADR was checked. The change adds no dependency, format or part. Whoever carries it checks the ADRs before section 1.
