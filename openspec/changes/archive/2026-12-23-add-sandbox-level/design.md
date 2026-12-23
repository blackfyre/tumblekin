# Design

## Context

The boss accepted the physics spike with limits on 23 December 2026 and asked for this level. The spike confirmed the recommended stack. Physical behaviour, its limits and the tick cost are specified in `openspec/specs/`.

The boss confirmed on 22 December 2026 that the first playable is a practice mode with a catapult and without pourable sand. All sizes, speeds and limits in the specs are still proposals.

## Goals / Non-Goals

**Goals:**

- A playable level that the boss can judge for fun.
- A simulation that is fully testable without a window.

**Non-Goals:**

- A general level format or editor. The level is defined in code.
- Making or changing art. The art comes from the asset library in `assets/`.
- Changing the theme or the walkers during play. Only Lantern Falls exists, and the boss chose the wind-up Shibas as the walkers for now. Other walker sets exist in the library and are not loaded.

## Decisions

### Two crates

`crates/sim` holds all rules and state and has no engine dependency. `crates/game` holds the window, drawing, input and file access. A check on `cargo tree` keeps Bevy out of `sim`. More crates are not justified yet.

### One entry point per tick

`sim` receives a list of player actions and advances one tick. The game, replays and tests all use this entry point, so a test exercises the same rules as play. This follows ADR 0031 (Accepted). These tests run in one process without external services, so ADR 0077 (Accepted) leaves them untiered. All of them run on every check, except the long repeatability test: it takes minutes, so it runs on request and before each merge into `main`, with `cargo test --locked --release -p sim -- --ignored`. The default run compares 1 and 16 threads over 1,000 ticks.

### Walkers use the grid

Walking, climbing and the skills read and write terrain cells directly. Walkers become capsule bodies only when thrown, hit hard or lifted by liquid, as the spike proved. Always using bodies was rejected, because steps and turning would depend on contact solving.

### One rule for deadly impacts

Falls and throws use the same impact speed limit. At 16 cells per metre and normal gravity, 207 cells per second is a fall of about 136 cells. A separate fall distance was rejected, because it could not judge a throw.

After the playtest of 23 December 2026 the boss asked for deadly falls, and said: "it's not the fall that kills you, but the impact". The limit was 250 before, and the ledge killed nobody. A normal shot lands at 160 to 205 cells per second on level ground, and the old drop from the ledge at 189. One limit could not tell them apart, so the limit is 207 and a hollow makes the drop from the ledge 218. A second limit for thrown walkers was rejected, because then it would matter how a walker came to move.

### Replay format

A versioned text file with a size limit, checked fully before use. Files may come from other people, so they are treated as untrusted. Saving writes a temporary file and then renames it, which protects an existing replay. The build identity includes the commit, the lockfile hash and the compiler version. Replays are not promised to work across builds.

### Choices made in groups 1 to 3

The specs left these open. Each is a proposal, held in one constant or one function of `crates/sim`.

| Choice | Value | Reason |
|---|---|---|
| Winding | The arm throws, stays up for 1 second in total, returns, and winds itself in 1 second. Firing before that is refused | It needs no further command and no further icon |
| Throw | The arm turns at 2.5 radians per second whatever it carries | With a weaker motor, a lone walker flew three times as far as one of ten and died on flat ground |
| Arm that is stopped | On its way back the arm breaks a crate below it. In liquid the winch pulls up to 32 times as hard. Walkers below the arm pass it, whether they stand, lie or float | A crate that was in the air at the shot, and poured water below the arm, disabled the catapult for good. So did walkers that floated below it, because the winch must not crush them |
| Getting onto the arm | A walker walks onto the resting arm as onto ground, and turns round before it while it is raised. Walkers below the arm pass before it | A level puts ground at the height of the arm beside its end. The spike moved walkers there by script |
| Impact speed | The speed towards the surface that is hit, not the speed along it | With the whole speed, the shot itself killed walkers on flat ground, which `launch-mechanics` forbids |
| Walking | 30 cells per second | Not specified |
| Low edges | A walker steps down up to 4 cells without falling | The same height as it climbs |
| No way out | A walker with an obstacle on both sides stands still | It would turn round in every tick |
| Crates | A walker walks on a crate and turns round before one. A crate that moves into a walker by more than a climbable step makes it a body | Otherwise a walker that lands on a crate stays a body for ever. A crate does not take its walkers along |
| Walkers and walkers | They never collide, also when thrown | As in the spike. So only a crate or liquid moves a blocking walker |
| Getting up | 42 ticks after a landing before it walks | Length of `walker.recover` |
| Dig | One row 8 cells wide in 6 ticks | A walker is 6 cells wide |
| Bridge | Steps of 6 × 2 cells, each 4 further and 2 higher, 48 ticks each | Length of `walker.bridge` |
| Liquid | Carries a walker on the ground from a depth of 8 cells. A body that lies still gets up below 6 | The head, at 10, stays clear. The gap between the two stops a walker from changing back and forth |
| Under water | A walker paddles up at 20 cells per second | The boss confirmed that a Shiba under water can still be saved |
| Bridge and others | The builder waits for a walker that passes below the next step, and turns round at one that stays. While it waits, others turn round before that place | A step at body height would shut a walker in. A steady crowd held a builder up for 1,909 of 2,400 ticks without the last rule, and 18 with it. After 300 ticks without a break the builder gives up, because somebody can be shut in between a wall and the steps |
| No room to get up | A lying walker slips into a gap below it, or pushes itself along a low tunnel. It turns round when it got less than 1 cell further | Otherwise it stays a body for ever and takes no skill |
| Hatch | A spawn is refused while ground, a bridge or a crate fills its place, and no bridge step is laid there | Walkers that entered inside a bridge stayed there for ever |
| Pour | Up to 12 particles for each action, only where there is room | Particles that overlap would burst apart |
| Edges of the level | What leaves at the sides or the bottom is lost. What flies over the top comes back | A high throw should not lose a walker |

The game designer judged these rules on 23 December 2026, and the producer adopted the changes to the throw, the deadly speed, the water and crates below the arm. Measured on 23 December 2026 with 1, 5, 10 and 20 walkers at 112 places each in the bucket: they first touch flat ground 78 to 253 cells from the hinge. Whether they survive a lower landing was measured with the old limit of 250, and no longer holds: with 207, most die 40 cells lower. A walker near the hinge flies much less far. All numbers stay in named constants, because the boss judges them in play.

**Known limits**, accepted by the producer on 23 December 2026:

- A dense crowd still holds a builder up: with a new walker every 10 or 15 ticks, for 766 and 1,367 of 3,000 ticks in the review. Then the builder can also give up after 300 ticks.
- In water 5.5 to 7.5 cells deep, a thrown walker floats while others wade past it. The boss judges this in play.
- A lying walker cannot get over a low step. In a tunnel with such a step at both ends it stays down until the player digs. The same is true in a tunnel 7 cells high with bumps of 1 cell in its roof. A walker that pushed on without turning round came out there after up to 3,251 ticks, but it never came out before a low step. Turning round only after a smaller advance, down to 0.02 cells, did not help.
- A replay has at most 4 MB. With a tool held down all the time, this is reached after about 4 hours of play. The session can then no longer be saved, and no replay opens before the player starts again.

A replay names its build by commit, lockfile, compiler, build profile and a hash of the simulation's sources, manifests and compiler flags, because a commit does not show changes that are not committed yet. The stored solution of task 5.1 has to be read without this comparison, because the commit that contains it has another identity.

### Layout of the sandbox

A proposal, in `crates/sim/src/sandbox.rs`. It follows the proof scene of the asset library, because the scenery goes with that ground. From left to right: a ledge under the hatch, a meadow, the catapult, a pool behind a rock wall, a second meadow, a gap in the ground, and the terrace with the exit.

- Walkers on the meadow reach the catapult's arm by themselves.
- A normal shot carries most walkers from the bucket over the pool. Those near the hinge fall into it.
- Two drops kill: about 151 cells from the ledge into the hollow, and 212 cells into the gap before the exit. Digging through the ledge lets the walkers fall about 116 cells instead, which they survive. Two heavy crates also save them, stacked where they come down: with their middle at x 186 to 190. Beside the crates they die. Deep water in the hollow softens the impact too, but the rules do not promise it: in trials it saved all of 5, but not all of 36 or 90 walkers.
- The ground before the gap is level, so one bridge spans it from any start between 785 and 804 cells.
- Rock kerbs at both edges turn walkers round. Without them, a walker would leave the level unseen.
- Two crates stand behind the hatch, because walkers turn round at a crate and would never pass one on the way.
- The pool holds about 1,100 particles at the start. The rest of the 5,000 is for the player to pour.
- The proof scene of the asset library has the same layout, so its preview shows how the level must look.

**Known limit:** the pool has no way out for a floating walker. In the game designer's trials, neither draining the pool nor pouring more water freed the walkers reliably. The boss judges in play whether this is right.

### Crates on offer

The spike found that small crates hang in calm liquid unless their density is far from the liquid's. The art has crates of 12 × 12 cells only. The tool therefore offers two of that size:

| Crate | Density | Evidence in `docs/physics-spike/results.md` |
|---|---|---|
| Light | 0.3 | Floats from the surface. In a test on 23 December 2026, rising water lifted it from a dry floor in 4 of 4 runs, one of density 0.5 in 1 of 4 |
| Heavy | 3.0 | Sinks to the floor in 10 of 10 runs. With density 2.0 it hangs |

A crate can be placed only where its square is free. Below the surface a light crate would hang, and the particles inside its square would burst out. So this is refused like any other placement that is not possible. Letting the crate appear and pushing the liquid aside was rejected, because it would still hang.

**Known limit:** water that covers a crate later can still hold it under the surface. Nothing corrects this. The player can carve the ground, drain the water or reset the level.

### Dependencies and supply chain

The versions come from the spike's decision record. Each direct dependency is listed and justified in `docs/dependency-inventory.md` (ADR 0044, Accepted). The lockfile is committed and the 7-day minimum release age applies (ADR 0061, Proposed, adopted as a project choice). `cargo-deny` checks licences and advisories. There is no CI. The checks run locally until the boss decides otherwise.

The bootstrap checklist of ADR 0140 (Proposed) is answered in `docs/assumptions.md`. Items about servers, containers and deployment are marked as not applicable.

### Camera

The boss accepted scrolling on 22 December 2026. The level is 2,048 × 1,024 art pixels at the scale of Lantern Falls. At 3440 × 1440, with each art pixel shown as 2 × 2 screen pixels and a tool strip of 48 art pixels, the view is 1720 × 672 art pixels.

The camera belongs to `crates/game`. It moves by keys and when the pointer rests at an edge of the view, and it moves by whole art pixels, so the picture does not shimmer. The simulation never reads it. A click is turned into a level position before it becomes an action, so replays do not depend on the camera. Following one walker was not chosen, because the player watches a crowd.

### Drawing the asset library

The first display task draws one sprite, one piece of terrain and the liquid from palette numbers in Bevy, on the boss's machine. Nothing else in the display starts before it works. The drawing rules are in `openspec/specs/asset-presentation/` and in `openspec/changes/archive/2026-12-23-add-asset-library/design.md`. The previews of the asset tool are the reference for how the result must look.

The game draws the whole view as one picture of palette numbers on the processor, with the asset tool's own code for ground and liquid. One shader turns the numbers into colours and enlarges them by a whole number. This differs from the archived asset design, which planned a material for each sprite and set a single picture aside only because Bevy offers no integer render target. Filling the picture on the processor needs none. It gives the game and the previews the same pixels, and a picture can be tested without a window. On 23 December 2026, 0 of 4,953,600 pixels differed between Bevy's output and the palette, in both colourways and at two cycle times.

The packed files are read as untrusted input: every size has a limit, and every number that the drawing uses as a place is checked while loading.

The game loads one walker set, puts its 12 colours into numbers 1 to 12 of the current palette, and chooses the set's warm or cool colours by the light that the colourway names. The catapult's arm, bucket, rope and winding gear have a frame for each step of two values, `catapult-angle` and `catapult-tension`, so none of them is turned at run time.

The catapult winds itself after each shot: see "Choices made in groups 1 to 3". The art needs only the tension value.

`crates/sim` takes its collision outlines from `assets/collision/`, so that there is one definition.

### Choices made in group 4

The specs left these open. Each is a proposal, held in one constant or one table of `crates/game`.

| Choice | Value | Reason |
|---|---|---|
| Zoom | The largest whole number that leaves 720 rows, and at least the one that keeps the view inside the level | 3440 × 1440 shows each art pixel as 2 × 2 |
| Scrolling by pointer | At 8 art pixels from an edge, after 0.2 seconds | Crossing the edge on the way to the strip does not scroll |
| Strip on narrow windows | One row from 1,228 art pixels. Below that, the message has the first row, and the rest flows into as many more as it needs | At 1920 × 1080 the picture is 960 art pixels wide, because the level is not high enough for a smaller zoom. The message was outside it |
| Aim by keyboard | W, A, S and D move the same cursor that the pointer moves, faster with Shift. The pointer takes over when it moves | Every command then works in the same way with both devices |
| Keys | By their place on the keyboard, not by their letter | They stay together on every layout. F1 lists them |
| Speed | One tick for each frame at about 60 Hz, up to three after a slow frame, and no picture between two ticks | The picture then moves evenly on a 60 Hz screen. A machine that falls further behind plays slower and does not try to catch up. A faster screen shows some ticks twice |
| Refusals | A sign at the place and the reason in words in the strip | No state is told by colour alone |
| Lost walker | Its picture fades by dots over the last 30 ticks | The palette has no transparent colours |
| Broken crate | Four quarters of the crate's own picture fly apart for 45 ticks, and the strip says what happened | It must look like an event, and needs no new art |
| Help | It holds the time. A key that plays closes it and acts | Whoever goes on playing has read it |
| Opening a replay | Saves the session first, if the player's own actions are in no file yet. The file that was the newest before is played | A replay that was only watched is not saved again, and F9 would otherwise play the session just saved |
| Replays | In the desktop's folder for program data, under `tumblekin/replays` | Saving never asks for a name. F9 plays the newest one, and a file can be named at the start |
| End of a replay | The game pauses there, and the player can continue from it | The end can be looked at |
| Reduced motion | Read from the desktop at the start, or set with `--still` or M | A desktop that does not know the setting counts as not asking |

### Scenery on ground that is dug away

The producer decided on 22 December 2026 that such a piece disappears. It needs no new art, and no physics. `crates/game` finds the ground that carries each piece from the dressing file and the terrain at the start, and compares it with the current terrain. The simulation never learns about scenery. Half is the limit because a cottage over a narrow shaft is still carried, and one with less than half of its ground looks as if it hangs. The number is a proposal.

### The word "Stopped"

The boss chose this word on 22 December 2026. It is only what the player reads. Names in code, files and replays keep `lost`.

The plate has 28 rows of art pixels inside its frame. The word needs 10 and the number 14. A trial on the approved strip had no overlap: the word starts in the first inner row, 30 art pixels from the plate's left edge, and the number stands 5 art pixels lower than on the other two plates. The contrast was 11.7:1 at dusk and 14.9:1 by moonlight. Placing the word beside the plate was rejected, because the gap to the first control is only 26 art pixels wide and the word needs 42.

## Risks / Trade-offs

- [Drawing from palette numbers does not work in Bevy as planned] → It is tried first, with one of each kind. If it fails, surface it before drawing anything else.

- [The level works but is not fun] → The boss plays it before any further work is planned. That is the purpose of this change.
- [Walkers flicker between walking and floating at the waterline] → Use different thresholds for entering and leaving the floating state, and test at the boundary.
- [Terrain changes from skills exceed the tick budget with 100 walkers] → Rerun the tick cost gate with 100 active walkers, 20 of them digging.
- [An upgrade breaks stored solutions] → The level check then fails visibly. Record a new solution as part of the upgrade.
