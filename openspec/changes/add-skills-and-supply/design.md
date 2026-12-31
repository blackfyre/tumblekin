# Design

## Context

Read on 23 December 2026: `crates/sim/src/walker.rs`, `simulation.rs`, `catapult.rs`, `sandbox.rs`, and `crates/game/src/strip.rs` and `play.rs`. At that time nothing here was built, and only Swim was tried, in a copy outside the project: see "The Swim trial". Swim and tiring have been built since. Where another number is worked out, that was done by hand or with a few lines of arithmetic, not in the simulation.

A walker is 6 × 10 cells and walks 30 cells per second. Gravity is 156.96 cells per second squared. An impact above 207 cells per second kills, and that does not change.

## Goals / Non-Goals

**Goals:** each skill opens a way that the others do not; one press without aiming; water that is dangerous and can be answered; steps that the boss can play one by one.

**Non-Goals:** main levels, a win screen, more skills, new sounds, and any use of chance.

## Decisions

### Learnt and done

| Kind | Skills | Given to | Effect on what the walker is doing |
|---|---|---|---|
| Learnt | Swim, Soft landing, Climb | Any active walker, also one that falls, flies or floats | None. It is kept until the walker leaves the level |
| Done | Dig, Bridge, Block, Tunnel, Jump, Gather, Push | A walker on the ground | Replaces the skill that is being done |

One rule for three skills is easier to learn than an exception for Swim alone. A walker can have all three learnt skills. Only the walker that has one is helped, so a crowd needs either many uses or a way that all can take. That is what the supply weighs.

### Numbers

| Rule | Value | Reason | Kind |
|---|---|---|---|
| Tiring | 600 ticks afloat | The boss's 10 seconds | Decided, and confirmed after playing (decision 155) |
| Tiring counts from a depth of | 8 cells | From this depth nobody can stand. In less, a thrown walker can float where others wade, and losing it there would look wrong | Derived |
| Warning | Last 180 ticks | Long enough to pause and give Swim | **Guess** |
| Swimming speed | 15 cells per second | Half of walking, so water costs time | **Guess**. The trial held 14.7 to 15.2 |
| Bank that a swimmer climbs | 4 cells above the surface | The same as a step on land, so the player learns one measure | Derived. In the trial 10 of 10 got out at 4, and 0 of 10 at 6 |
| Turn of a swimmer | Something solid directly ahead, and less than 1 cell in 30 ticks | A current that merely holds it up does not turn it. The time is like that of the lying walker of `add-sandbox-level` | The condition is decided (decision 51). The numbers are a **guess** |
| Swimmers out of the full practice pool | At least 9 of 10 in 30 seconds | The trial had 9 to 10 of 10 | Decided (decision 51) |
| Soft landing opens at | 80 cells per second downwards | A fall of about 20 cells. Jumps and low steps stay as they are | **Guess** |
| Speed while open | 60 down, sideways down to 30 | Slow enough to watch, and far below 207 | 60 down is decided (decision 158). 30 sideways is a **guess** |
| Braking | 10 down and 2 sideways, for each tick | 10: help at the last moment comes too late. 2: worked out for the old catapult, so that a shot over level ground lands near the usual place. Measured with the new one: 161 to 226 cells from the hinge, against 148 to 205 without the skill | **Guess** and derived |
| Tunnel | 12 high, 1 cell in 4 ticks | 2 cells of room above a walker. Half of walking speed | The speed is decided (decision 162). The height is a **guess** |
| Looking ahead for Tunnel and Jump | 30 cells | One second of walking. Without it, a press has to hit a few ticks, which is hard with a gamepad | **Guess** |
| Climbing speed | 15 cells per second | Half of walking | **Guess** |
| Jump | 56 up, 52 sideways, in cells per second | 10.0 cells high and 37.1 far. That clears a blocker but not a crate on the ground, so a crate still stops everybody | **Guess** |
| Gather | Stops at 4, 8, 12 or 16 cells | The crowd does not stand in one place | Derived |
| Push | After 60 ticks, 24 cells ahead | Time to see it coming | **Guess** |
| Speeds from Push | Crates and water 100 sideways and 40 up, walkers 50 and 30 | A crate should slide about 50 to 100 cells on rock. A walker flies about 19, half of a jump, so that Push does not replace Jump for a whole crowd | **Guess** |
| Clear all | Two presses in 3 seconds, then 180 ticks | `docs/tools.md` | Decided after playing (decision 154) |

All stay in named constants.

### The Swim trial

Task 1.1, done on 23 December 2026 in a copy outside the project. That code is not part of the game and is not kept here.

**What the boss accepted:** a walker that cannot swim tires after about 10 seconds afloat (decision 43), and the rules of this change (decision 48). After the trial the boss also accepted when a swimmer turns round and how many leave the full practice pool (decision 51). The other numbers in those rules stay first values to tune by playing. The trial shows that 15 cells per second and a bank of 4 cells can be built. It does not show that they play well.

| Trial | Result |
|---|---|
| Pool 120 wide and 30 deep, banks of 4 cells, 10 starting places, one swimmer each | 10 of 10 crossed and got out, at 14.7 to 15.2 cells per second |
| The same with banks of 6 cells | 0 of 10 got out |
| Practice pool filled to a surface of 200 to 203, 10 swimmers, 30 seconds | 9 to 10 of 10 out. 10 of 10 with three shots of the catapult |
| 20 swimmers in a pool 300 wide, 30 seconds | 19 out. 16 with falling crates |
| 20 swimmers in a pool 120 wide, 30 seconds | 11 out. Water spills and the surface sinks |

| Tick with 5,000 particles and 4 threads | Median | 99th percentile |
|---|---:|---:|
| Without swimmers | 4.17 ms | 5.76 ms |
| With 20 swimmers | 5.60 ms | 7.69 ms |

Other work was running during the measurement. The scene is not the reference scene of `simulation-timestep`, whose limit is 8.0 ms at the 99th percentile. More than 20 swimmers were not measured.

**What failed:** driving the body through the particles. It reached 10 to 14 cells per second with stalls and bow waves, and crowds sank together and stuck.

**What worked**, as the smallest design that did: a swimmer exchanges no forces with the liquid, keeps its height at the averaged surface, moves at the local flow plus 15 cells per second, and climbs out by rule. The programmer decides how it is built.

Settings of the trial, chosen by its programmer and not accepted by anyone:

| Setting | Value |
|---|---|
| Change of speed | At most 4 cells per second in each tick |
| Surface | The middle one of the tops of 7 columns, each 4 cells wide. Each tick moves the average by 5% of the difference |
| Height | The middle of the body 1.5 cells below the surface |
| Begins to swim | When its speed against the liquid is below 60 cells per second |
| Gives up a climb | After 120 ticks |

**Advice for levels (Proposal):** where a crowd shall get out, make the banks 2 cells high, as in `trial-swim`. Waves can lift swimmers over a bank of 6 cells, so a bank of 6 does not reliably hold a crowd in.

**Decided: swimmers do not push water aside** (decision 73, 23 December 2026). It stays as built, and `liquid-dynamics` gets an exception, "Swimmers and liquid". The reason is in the table: with displacement, tests of Swim fail, and one of the two ways also breaks the limit of 8.0 ms. Measured on 23 December 2026 with 100 swimmers, 5,000 particles and 30 crates, 4 threads. More is in `docs/sandbox-results.md` under "Many swimmers".

| Rule | Runs | Median | 99th percentile | Maximum | Tests of Swim |
|---|---:|---|---|---|---|
| As built: no displacement | 6 | 5.82 to 5.86 ms | 7.23 to 7.47 ms | 8.03 to 17.53 ms | pass |
| Displacement, and the water pushes back | 6 | 6.07 to 6.13 ms | 7.36 to 7.50 ms | 8.40 to 11.67 ms | 3 fail: a long swim, the highest bank, a current |
| Displacement, and the water does not push back | 3 | 6.72 ms | 8.37 to 8.39 ms, over the limit of 8.0 | 9.53 to 11.52 ms | 2 fail: a long swim, the highest bank |

With displacement, the rules for swimming would have to be tuned again. The price of the exception: a swimmer makes no waves.

**Numbers of the scenario "Swimmers do not raise the level":** measured on 23 December 2026 in the pool of the tests. After 10 swimmers had fallen in from 40 cells, the level was 0.05 cells lower than without them. 10 ordinary walkers afloat raised it by 2.2 to 3.2 cells in four runs. In a run of 5 seconds without walkers it varied by at most 0.04 cells. So the limit of 1 cell tells the two rules apart. Worked out before, for comparison: a walker's body covers about 52 cells of area at 0.9 of the liquid's density, so 10 of them raise a pool 200 wide by about 2.3 cells.

**Tiring:** a floating walker lies flat, so its depth is measured from the surface to the ground, as the rule already says, and not from its feet.

**Settled after the trial.** The boss answered "Yes" to both on 23 December 2026 (decision 51):

1. *Turning.* A swimmer turns round only when something solid is directly ahead. Getting less than 1 cell further in 30 ticks is not enough, because a current can cause that in open water. The trial used the same condition.
2. *Full practice pool.* At least 9 of 10 swimmers get out within 30 simulated seconds, instead of all of them. The trial had 9 to 10 of 10.

**`trial-swim`, tried on 23 December 2026 (task 1.7).** 10 swimmers with banks of 2 cells get out of a pool 120 wide. The fault was another one: walkers that cannot swim got out as well, because the water carries a floating walker along.

| Pool, with banks of 2 cells | Particles | Rescued without Swim | Farthest drift | Rescued with Swim |
|---|---:|---|---:|---|
| 120 wide, 30 deep | 900 | Up to 2 of 10, 4 of 40, in 4 of 7 runs | Out of the pool | 10 of 10 in 6 of 6 runs |
| 140 wide, 30 deep | 1,050 | Up to 1 of 10, in 2 of 7 runs | Out of the pool | 10 of 10 in 6 of 6 runs |
| 160 wide, 24 deep | 960 | 0 in 7 runs | 152 | 10 of 10 in 6 of 6 runs |
| **200 wide, 20 deep (built)** | 1,000 | 0 in 48 runs with 1 to 30 walkers | 175 | 10 of 10 in 40 of 40 runs |

The runs differ in how fast the walkers enter, from every 6 to every 150 ticks, and in when they learn to swim, from 40 to 700 ticks after they enter. 700 is after they fell in. These trial runs are not kept. The level check keeps the solution, the wrong attempt and four runs without Swim.

**Place on the screen.** The level is 640 × 512 cells, not 1,024 × 512, and its way takes the columns 78 to 478. Because the level is narrow, the camera shows it with 3 screen pixels for each art pixel at 3440 × 1440, and its view is 574 cells wide. The way then stands about 9 cells left of the middle. It cannot stand further right, because at 1920 × 1080 the camera opens at the left edge and shows 480 cells. At that size the way fills the width.

**Proposal** for every other level: a pool that shall stop walkers that cannot swim is at least 200 cells wide.

A bridge at the bank ends at the ceiling and then turns round everyone who comes after it, also swimmers. Without Remove ground the player has to start the level again.

**Not tested:** the displayed game (`crates/game`), and a steady current, which the scenarios "Strong current" (40 cells per second) and "Held up by a current" (15) need.

### How tiring fits the rule for drowning

Two counters, each with one cause. The one for a head under liquid stays at 300 ticks, restarts at each breath, and applies to swimmers too. The new one counts ticks afloat and restarts only when the walker is back on its feet. One counter for both was rejected: a breath must save a walker from the first and must not save it from the second.

Three scenarios of `add-sandbox-level` say that a floating walker "survives" or that nobody dies in a normal shot. Tiring makes them untrue, so this change modifies them. The picture of a loss in water serves both causes.

### When the aid closes

Built on 31 December 2026. The specification says when the aid closes. The reasons:

- **Something at its side does not close it.** If a wall closed it, the walker would fall on beside the wall, get faster, and open and close again and again. Clear all reads touching in the same way.
- **It closes when something throws the walker upwards.** It brakes only a way down.
- **A crate that falls faster than 80 cells per second carries nobody.** Otherwise a walker on a crate whose ground is removed would fall to its end with a closed aid.
- **Under an open aid the body turns upright**, as that of a swimmer does, so that the walker lands on its feet and the picture agrees with the body. This changes no speed.

The aid does not hold up a load: a heavy crate that falls onto a sinking walker presses it down, and the walker can be lost. The boss confirmed that a heavy crate stays dangerous (decision 159).

The hash of a walker without the skill is what it was before, so recorded games without it keep every state hash, unless the level has a supply with limits: the supply lists one more skill, which is a part of the state.

### Meeting the rest of the level

| Skill | Water | Crates | Bucket and throw |
|---|---|---|---|
| Swim | Works afloat. Still lost with the head under water for 300 ticks | Turns at one that stands out by more than 4 cells. A light one does | Kept. A swimmer that falls short saves itself where there is a bank |
| Soft landing | Closes when the walker floats. It does not swim | Lands on them | Opens on the way down. Gives no protection against a wall hit sideways |
| Tunnel | Ends when water 8 deep arrives. Lets a pool out | Turns round at one | Refused in the bucket, where no ground lies ahead |
| Climb | A swimmer with Climb climbs out of a pool with high walls | Turns round at one | Kept. The arm is not climbed |
| Jump | Lands in it and floats | Lands on one up to 10 higher, so also from a low bank onto one afloat, which is not tried | Can start from the resting arm. In the air the arm does not throw it |
| Gather | Water 8 deep carries it off and ends it | One that hits it ends it | Not needed to load: walkers stay in the bucket by themselves until the shot (decision 93). A shot below a gathering walker ends the gathering |
| Push | Pushes water. Cannot be given to a floating walker | Moves them, whatever they weigh | Moves walkers off the arm, but not the arm |

### Combinations that count

- **Swim + Climb:** out of a pool with high walls, such as the one of the practice level.
- **Climb + Soft landing:** up one side and down the other, whatever the height.
- **Gather + Fire:** Gather holds a crowd on the bank until the bucket is free. Not tried. Loading itself needs no Gather, because walkers stay in the bucket.
- **Tunnel + water:** a pool let out from the side. Whoever digs is carried back by it.
- **Jump over a blocker:** one walker leaves a crowd that is held.
- **Push + water:** a light crate is pushed off the bank and floats. Not tried.

### Looking for the one trick

- **Gather and Block** both hold a crowd. Block turns it, Gather keeps its direction, and Gather stops only those who walk.
- **Climb** would beat most levels if it were given to everyone. Only the supply prevents that. A crate, an overhang or a blocker also stops a climber.
- **Climb at the edge of the level** would lose walkers unseen behind the kerbs. Therefore nobody climbs in the outermost 8 cells.
- **Push** could throw a crowd over a gap. It carries walkers about 19 cells, so a gap that shall stop it needs at least 24.
- **Jump** carries 37 cells. A gap that shall stop it needs at least 42.

### The practice pool

Its water is placed up to 180 but settles near 173, about 31 cells below the lower bank at 204, so Swim alone does not lead out. Two ways should: fill the pool to at most 4 cells below that bank, which took about 360 particles in the trial, or give Climb as well, which is not tried. The level is not changed, because its shape is approved, and its solution and dressing depend on it. If the boss misses an easy way out, a low bank is a small change later.

### Supply

A level names what it offers. A skill or a tool that is not offered has no button, so a main level has a shorter strip and fewer steps for a gamepad. At most eight kinds of skills in a main level is a proposal from `docs/skill-catalogue.md`.

There are no main levels yet, and walkers enter only when the player lets them in. The trial levels therefore prove the supply, and they offer Spawn with a number.

What is left is part of the state hash only in a level with limits, so recorded games of levels without them keep their hashes. A skill at 0 can still be selected, because Block also ends a block. The control for Crate has one number for light and heavy crates.

### Clear all

It ends a level that is decided, mostly blockers that are left. It destroys nothing: that suits the story, and otherwise it would be the cheapest digger in every level. Walkers that fall or fly wind down when they touch something, so the picture of a resting Shiba never hangs in the air. It needs no picture of its own: `walker.impact` ends with the Shiba asleep. The pixel artist judges whether its puff of dust disturbs.

"Touch something" means that it carries the walker from below, under its middle. The edge of a small ledge in a wall touches it from below too, but at the side, and the walker goes on falling. One that lies still counts as stuck only after it has found no room to get up, because a walker that tips off an edge is just as slow. A walker that flies against a cliff slides down first and is lost at the foot. If any contact counted, its resting picture would hang on the cliff. The producer clarified this on 31 December 2026, and the boss sees it in task 2.6. Whoever finds no rest, for example in the air above a rocking crate, is lost 600 ticks after the countdown, so Clear all always ends. No fall through a level takes that long, so the limit is not met in normal play. Whoever is still in the air when the countdown ends is lost even if it lands at the exit: only the countdown leaves time for a rescue.

While the game waits for the second use, the control is raised like a selected tool. During the countdown it shows the seconds in place of its key. The first use lasts 3 seconds of real time, also in a pause. The countdown is part of the simulation, so it stands still in a pause and is played back.

### Room in the tool strip

Seven skills and Clear all are eight buttons. `add-game-menu` is built before: it takes the 2 buttons for replays off the strip, keeps those for sound off it, and adds 1 for the menu (decision 64). So there are 14 - 2 + 1 + 8 = 21 controls: 16 skills and tools, 4 for time, and the menu.

**Since 27 December 2026** the strip of `repaint-quiet-valley` replaces this layout (decision 95 in `docs/game-brief.md`). All 21 controls stand in one row at 1920 × 1080 and end at 954 of 960 art pixels, by its calculation. Messages stand on the line above the strip. Only narrower pictures need two rows, with the counts and the controls for time and the menu in the first. The table shows the choice of 23 December 2026, for the old strip:

| Way | For | Against |
|---|---|---|
| **Controls for time and the menu stand in the first row (chosen then)** | Every button stays visible. Two rows. The second row then has skills and tools only, with about 6 places left | The first row takes 569 for counts and message, 210 for 5 buttons and 36 for gaps: 815 of 960 art pixels |
| A third row | No new layout | Takes 48 of 540 rows from the view |
| Several skills behind one button | Few buttons | Hidden skills are harder to find, and a gamepad needs more presses |
| Clear all without a button | Saves one place, not three | Nobody finds it |

At 3440 × 1440 all 21 fitted in one row of the old strip: 1,522 of 1,720.

**The number left and the key.** Both first had the same small digits. After playing, the boss asked for a larger number and a small key (decision 153). The number has digits of its own now, `hud.supply-digits`: 7 × 9 art pixels with lines 2 pixels thick, against 5 × 7 with lines of 1 pixel for the key. Below the icons a tag has 10 free rows and a wooden button 9, so taller digits would touch an icon. On wood the paper of the number lies over the lower border of the button to gain a row. The controls keep their sizes, so all 21 still end at 955 of 960 art pixels. The paper of the key lost its uppermost row, which had covered two pixels of the icon of Fire.

### Keys

| Key | Tool | Key | Tool |
|---|---|---|---|
| 9 | Swim | J | Jump |
| 0 | Soft landing | K | Gather |
| G | Tunnel | L | Push |
| H | Climb | X | Clear all |

Keys 1 to 8 stay, so nobody has to learn them again. The new letters are free, also beside V and B of `add-sound`, P of `add-story-presentation` and F2 of `add-necromancer-mode`. None lies beside R, which starts the level again.

### Where a passage goes

Readings of "Tunnel" that the first text left open, settled while building it on 31 December 2026:

- **What stops the walker first decides**, also for the refusal. So a player never spends a Tunnel on a walker that a crate or a blocker turns round before the wall.
- **Low steps stay.** The passage ends where a walker could walk on. Otherwise it would eat a bridge or a gentle slope behind the wall, which others need. A step below a roof too low for a walker is no way on, so it goes with the ground.
- **Rock counts where a walker needs room**: in the lower 10 of the 12 cells. In the 2 above, it stays and stops nobody. A rock step of 1 or 2 cells in an old hole is climbed, because the passage is 2 cells higher than a walker. At a higher one the walker turns round, also where the hole itself is high enough: on the step, the roof of its passage would shut it in.
- **Close followers turn round** at the end of the passage, as at any wall. To let them wait would be a new rule for walking. The boss confirmed it (decision 163). In `trial-tunnel` they come back from the other end of the room and all get through.
- **A sign for the way.** `level-view` asks that a walker shows that it has accepted Tunnel while it still walks. `marker.tunnel`, an arrow into a wall, does this. It is no sign of a learnt skill and is shown whatever is selected.

### Stepping with a gamepad

`add-gamepad-controls` is approved and is built after this change and `add-necromancer-mode` (decision 96). Its shoulder buttons step through 7 tools. With ten skills there are 13, because Spawn and Fire have buttons of their own. Its text needed these additions, which were made on 31 December 2026:

- Stepping follows the order of the strip and goes round at both ends, so no tool is more than 6 presses away.
- It leaves out what the level does not offer and what is used up. With eight skills and no tools, 4 presses are enough. A blocker or a gatherer can be ended with any device while the skill is selected, so a skill whose number is 0 stays in the steps while a walker does it.
- Holding a shoulder button steps on, 6 times per second after 0.4 seconds. Both numbers are guesses.
- Clear all is Select held + left button, the pair that is still free. It also needs two presses.

### Trial levels

Seven levels of 1,024 × 512 cells, so that every background fits, except `trial-swim`, which is 640 wide: see "Place on the screen". Play uses an area at most 400 cells wide, which a 1920 × 1080 screen shows at once. The rest is rock. Walkers enter on the left and face right. All floors are rock unless the table says otherwise, so Dig does not get round the task. Unless the table says otherwise, the level offers Spawn 10. Sizes are in cells.

| Level | Materials and shape, from hatch to exit | Supply | Goal | Intended solution | Wrong attempt that fails |
|---|---|---|---|---|---|
| `trial-swim` | Rock pool 200 wide and 20 deep, banks 2 above the surface, rock ceiling 16 above it. A room 100 wide with the hatch before it, and one with the exit behind it | Swim 10, Bridge 2, Block 1 | 8 of 10 | Swim for each | Bridge ends at the ceiling. Without Swim they tire |
| `trial-soft-landing` | Rock ledge 180 above a rock floor, exit on the floor. The ledge is 120 long, the exit 242 from its edge. The impact is about 238 | Soft landing 10, Bridge 1, Block 1 | 8 of 10 | Soft landing for each | Walking off the ledge, or off a bridge, which is higher still |
| `trial-tunnel` | Wall of earth 40 thick from floor to ceiling, exit behind it | Tunnel 1, Dig 1, Block 1 | 9 of 10 | One Tunnel for all | Dig is refused on the rock floor |
| `trial-climb` | Floor 45 long, then a rock wall 60 high, exit on top | Climb 10, Bridge 1, Block 1 | 8 of 10 | Climb for each | One bridge rises at most 24 |
| `trial-jump` | Gap 32 wide without a floor, rock ceiling 22 above the ground, exit beyond | Jump 10, Bridge 1, Block 1 | 8 of 10 | Jump for each | Bridge ends at the ceiling after about 26 cells |
| `trial-gather` | **Open.** The game designer designs it without a catapult, and the boss sees the design before it is built: task 7.0. The first design was a shot over a gap. It no longer needs Gather, because walkers stay in the bucket by themselves (decision 93) | - | 8 of 10 | - | - |
| `trial-push` | Rock passage 16 high with a heavy crate, exit 20 behind the crate, passage 120 longer, closed at its end | Push 2, Jump 1, Tunnel 1 | 8 of 10 | Push the crate past the exit | Jump hits the crate. Tunnel is refused in rock |

They are not in the story, have no names for players and no scenery. A start option opens them, because there is no menu. One larger level for all skills was rejected: a level has one hatch and one exit, and one skill could hide the fault of another.

### Pictures

Every walker set must supply every state, or `check` fails. So each step draws its states for all four sets, although the game uses only the Shibas.

| State | Shows | Frames | Step |
|---|---|---:|---:|
| `walker.swim` | Swimming, calm, head up | 6 | 1 |
| `walker.tired` | The last 3 seconds afloat, slower and lower than `walker.float` | 4 | 1 |
| `walker.climb` | Climbing a wall, and pulling itself out of water | 4 | 1 |
| `walker.soft-landing` | Sinking slowly, upright. What holds it is for the artist and the story writer | 2 | 3 |
| `walker.tunnel` | Removing ground ahead. Scraping with both front paws in turn, leaning ahead, with earth that flies back (decision 160). Without a tool it cannot be taken for Dig | 6 | 4 |
| `walker.jump` | Taking off, in the air, landing | 3 | 6 |
| `walker.gather` | Making music | 4 | 7 |
| `walker.held` | Listening. Must not look like Block or like a stopped Shiba | 2 | 7 |
| `walker.push` | Winding a spring, then letting go. No weapon | 5 | 8 |

That is 9 states and 36 frames for each set, 36 states and 144 frames together. The frame numbers were a proposal to the pixel artist, and the three states of step 1 keep them. Shared by all sets: icons for the seven skills and Clear all, signs for the three learnt skills, and `marker.tunnel` for a walker on its way to the ground.

**The Shibas follow round 6 of `repaint-quiet-valley`.** That round draws their 16 present states again, the three of step 1 among them. The Shiba pictures of steps 3 to 8 are drawn after it and in its style, so that nothing is drawn twice. The icon for Dig is a spade and that for Remove a pickaxe, both drawn in round 2 there. So no Shiba holds a pickaxe, also not in `walker.tunnel`.

How the pictures of step 1, drawn on 23 December 2026, and the sign for Tunnel are meant to be used:

| Picture | Pivot, in cells of its area of 24 × 24 | Ticks for each frame | Use |
|---|---|---:|---|
| `walker.swim` | The middle of the body, (12, 15) | 8 | Upright, never turned with the body, because it already lies. The surface is 1.5 cells above the pivot, as in the Swim trial |
| `walker.tired` | The middle of the body, (12, 15) | 18 | Placed like `walker.float`, but never turned with the body, so that its slumped outline stays readable. Its feet hang about 3 cells lower in the drawing |
| `walker.climb` | The feet, (12, 20) | 8 | The wall is 3 cells ahead of the pivot |
| `marker.swim` | Its lower middle | still | Above the head. Two white waves with a dark outline, no colour needed |
| `marker.tunnel` | Its lower middle | still | Above the head of a walker that still walks up to the ground, whatever is selected. An arrow into a wall, light with a dark outline. It points the way the walker faces |

### Build order

1. Swim with tiring. 2. Supply, Clear all and the strip. 3. Soft landing. 4. Tunnel. 5. Climb. 6. Jump. 7. Gather. 8. Push.

Swim comes first because it answers the boss's clearest wish. Supply is second, because every later trial level uses it. Push is last, because pushing water has the least certain result. Each step ends with something that the boss can play.

## Conflicts with other changes

| Change | Conflict | Proposed answer |
|---|---|---|
| `repaint-quiet-valley` | Both replace "Controls stay in view" | This change is archived after it. Its round 2 builds the strip that task 2.4 fills. The Shiba pictures from step 3 on follow its round 6 |
| `add-sound` | Fixes eleven events with an effect. The release of Push and the countdown of Clear all are new events | They stay silent here, and both can be seen. New effects need an addition to that change |
| `add-gamepad-controls` | Steps through 7 tools and has no control for Clear all | The additions above, before it is built |
| `add-necromancer-mode` | Its light side has three skills, and it knows neither tiring, supply nor Clear all | Whoever revises it decides whether the light side gets ten, and what tiring and Clear all leave behind |
| `rebuild-catapult`, answered by the producer on 31 December 2026 | Walkers stay in the bucket until the shot, it is 24 cells long, and shots land nearer | The scenario "In the bucket" of "End of a gathering" is taken out, because staying in the basket (decision 93) already does this. `trial-gather` gets a new design (task 7.0). The distance of "Shot over level ground" is measured again (task 3.1). Jump and Push out of the bucket are wanted, as ways out without a shot (tasks 6.1 and 8.1). The end of staying when no shot is left is in task 2.1 |
| `docs/story/shiba.md` | Knows only a head under water as a loss in the water | One line from the story writer |

## Architecture guidance

The gateway of the framework was not available in this session, so no ADR was checked. The change adds no dependency, format or part. Whoever carries it checks the ADRs before step 1.

## Risks / Trade-offs

- **Swimmers cost time.** One swimmer works in calm water, but 20 brought the 99th percentile of the tick to 7.69 ms, and the limit is 8.0. Measured since: 100 swimmers took at most 7.47 ms at the 99th percentile, but one tick of 17.53 ms, in one run of six, broke the limit of 16 ms for every tick. Its cause is most likely outside the simulation: see "Many swimmers" in `docs/sandbox-results.md`. Task 9.2 measures all skills together.
- **Crowds of swimmers are less reliable than one.** In a narrow pool they spill the water and the surface sinks below the reach of the bank.
- **Fast water from Push** could stir the liquid, which had jets in the spike. The step has a limit for this.
- **Looking ahead can surprise.** The player sees a walker go on for a second before it acts. A sign over it shows that the skill was accepted.
- **Learnt skills are hard to see in a crowd.** Signs appear when they matter, not always.
- **Many pictures.** 36 states are more than half of what the walkers have today (52).
- **Only a playtest can settle** whether Jump should wait for the edge, and whether Gather makes Block pointless. The boss has settled the 10 seconds, the supply numbers and Soft landing for a falling walker since (decisions 153, 155 and 157).
