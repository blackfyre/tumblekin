# Design

## Context

The simulation removes a lost walker at once and reports it, and the game fades out its picture (`Loss` in `crates/sim/src/simulation.rs`). Nothing of the walker stays. The player's actions are recorded by tick, and the seed is stored, but no rule uses chance.

`add-skills-and-supply` is approved and is built first. It brings ten skills, tiring, supply, Clear all and a tool strip with one row at 1920 × 1080. Nothing of this change is built or tried.

## Goals / Non-Goals

**Goals:** a second toolset that makes the player weigh each loss; a dark side that is kind, tempting and predictable; a use of its own for each of the 13 skills; the first mode unchanged, down to its state hashes.

**Non-Goals:** a new level, a goal to win, the mode in trial levels, and any use of chance.

## Decisions

The boss approved these rules and numbers on 23 December 2026 as a first version, to be tuned by playing. What is still a proposal says so.

### Which side has which skill

| Side | Skills | Works on |
|---|---|---|
| Light | Dig, Bridge, Block, Swim, Soft landing, Tunnel, Climb, Jump, Gather, Push | The living |
| Dark | Raise, burst, wall | The lost |
| Both | Spawn, Crate, Pour, Remove, Fire, Clear all | The level |

All seven new skills are on the light side. Three reasons:

- **One sentence explains it:** the light side helps those who still walk, the dark side works with those who have stopped.
- **It gives the dark side a price that is felt.** While the player is there, nobody can be given Swim, and a tiring walker has only 10 seconds.
- **Any other split gives a living skill a second meaning.** Gather or Push on the dark side would look like a command or an attack, which does not suit a kind necromancer. Learnt skills must be reachable for a walker in danger, so they belong together.

What a walker has learnt or is doing goes on when the player changes sides. Ending a block or a gathering is a use of a light skill, so it needs the light side.

### Remains

| Question | Rule | Reason |
|---|---|---|
| Which losses leave remains? | A deadly impact, drowning and tiring | These are the losses that happen at a place in the level |
| Which do not? | Leaving the level, and Clear all | The first has no place. The second would be the cheapest source: up to 100 at once, on purpose |
| Where do they lie? | They sink straight down through air and water until ground, a crate or the resting catapult carries them, and sink again when that goes | They use the same grid rules as walkers, so no physics body is needed |
| How many? | At most 30. One more takes away the oldest | A limit for speed and for a readable picture |
| How long? | Until they are used | A clock would punish thinking |

Remains are not bodies. Walkers pass them, and Push, water and the catapult do not move them. When Dig, Tunnel, Remove or a burst takes their ground, they sink.

### The three dark skills

| Skill | Used on | Effect | Fills the meter by |
|---|---|---|---|
| **Raise** | Remains | A raised walker stands up there, if there is room and fewer than 100 walkers are active | 20 |
| **Burst** | Remains or a raised walker | Uses it up and removes all ground but rock within 16 cells. It moves nobody by itself, but whoever loses the ground falls | 25 |
| **Wall** | A raised walker | It stands still and turns all other walkers round, also under water, until the player ends it. It is gone when a crate or a thrown walker hits it at 60 cells per second or faster | 15 |

Wall no longer lasts for good. Block and Gather can both be ended, so a third skill that holds a crowd and cannot be ended would be a trap. Ending it costs nothing and adds nothing.

### Each skill has its own use

| Looks alike | What only the one can do | What only the other can do |
|---|---|---|
| Block and wall | Block needs no loss and no meter, and works on the light side | Wall stands where water is 8 cells deep or more, turns swimmers there, and withstands Push. It keeps no living walker from the exit |
| Gather and wall | Gather keeps the direction of the crowd | Wall turns it |
| Crate and wall | A crate stops a jumper and carries walkers | Wall does not float, fall over or get pushed away. A jumper gets over it |
| Dig, Tunnel and burst | Dig goes down as far as the ground does. Tunnel makes a level way for a crowd. Both need a living walker on dry ground | Burst opens every direction at once, also from the floor of a pool, where no living walker can work |
| Remove and burst | Remove works anywhere, 6 cells wide to each side | In the practice level Remove can do what burst does. A main level offers Remove only where it says so |
| Swim and raise | A swimmer crosses at the surface and is rescued | A raised walker crosses on the bottom and is not rescued |

Raised walkers take no light skill. If they could dig or tunnel, burst would have no use, and each loss would give a free worker.

### Raised walkers

A raised walker walks, turns, climbs steps and falls by the same rules as a living one, with these differences:

- It neither drowns nor tires, and liquid does not lift it off the ground. It walks along the bottom.
- It takes only burst and wall, and has none of the skills that the lost walker had learnt. Otherwise two that look the same would act differently.
- The exit does not take it, and it is not counted as rescued.
- When it is lost, it leaves no remains and is not counted a second time. So each loss gives at most one raised walker, and the supply cannot grow without end.

Thrown by the catapult or by Push, it is a physics body with 3.0 times the liquid's density, like the heavy crate. The spike showed that small bodies close to the liquid's density hang in the water.

### How the new tools meet the dead

| Tool or rule | Living walker | Raised walker | Wall | Remains |
|---|---|---|---|---|
| Swim | Turns round at a wall in the water | Refused | Refused | No effect |
| Tiring, drowning | Leaves remains | Never happens | Never happens | - |
| Soft landing | Survives, so leaves no remains | Refused. A hard impact ends it | Refused | No effect |
| Climb | Turns round at a wall | Refused. It turns round at a high wall of ground | Refused | No effect |
| Tunnel, Bridge | Turn round at a wall, as at a blocker. Never shut a raised walker in | Refused, but uses the passage and the bridge | Refused | Sink when their ground goes |
| Jump | Gets over a wall, as over a blocker | Refused | Refused | No effect |
| Block | - | Turns round | - | No effect |
| Gather | - | Is held and let go like the living | Is not held | No effect |
| Push | - | Is pushed like the living | Stands. A pushed crate that hits it at 60 or more ends it | No effect |
| Fire | - | Is thrown | Is thrown when it stands on the arm, and is a raised walker again | Sink when the arm leaves them |
| Clear all | Lost, without remains | Ends too, without being counted | Ends too | Stay |

**On the resting catapult** (from `rebuild-catapult`, answered on 31 December 2026): a raised walker stays in the bucket until the shot, as a living one does. Remains lie on the arm and sink when it leaves them. On level ground a shot from the bucket lands 148 to 205 cells from the hinge, and from between the bucket and the hinge 9 to 97: see `docs/tools.md`. The test for "Thrown into the pool" needs these distances.

During the countdown of Clear all and until no walker is active, raise is refused, like a spawn. Otherwise Clear all might never finish.

### Only the living count

Without this rule the best plan would be to lose everyone on purpose. With it, each loss gives a tool and costs a rescue.

`docs/story/necromancer.md` gives the same answer from the other side: what walks is an echo, and the Shiba itself sleeps safely until it is fetched. This means:

- **"Only the living count" is no longer a penalty but simply true.** An echo is nobody, so it cannot be rescued or lost. "Stopped" does not go down when a walker is raised.
- **There is nobody to bring home.** The exit does not take a raised walker. If it were counted, the player would believe that the lost Shiba is safe because of it.
- **Using one up harms nobody.** That makes burst fit for a kind necromancer.

**An alternative, not approved:** a raised walker that reaches the exit gives its turn back, leaves the level and takes 20 off the meter, as much as raise added. It still does not count as rescued. This rewards care instead of waiting, and nobody gains by raising and returning alone. It needs the boss's decision and one sentence changed in the approved story ("the exit does not take it"). It is the first thing to try if waiting for the meter turns out dull.

### The meter

- The player starts on the light side and can change sides at any time. Like every other action, a change that is made while the game is paused happens in the next tick.
- The meter goes from 0 to 100. What a dark skill adds does not arrive at once, but at 10 per second. The meter shows both the part that has arrived and the part that is still coming.
- On the light side, when nothing is coming, it falls by 1 per second. On the dark side it does not fall, unless the player is held.
- At 100 the player is turned to the dark side, even if they had already gone back, and is held there. While held, the meter falls by 2.5 per second, and what is coming goes on arriving as far as there is room. The hold ends when the meter stands at 50 and nothing is coming. Without another dark skill that takes 20 seconds.

**Dark skills no longer cost nothing during the hold.** With the old rule the best plan was to fill the meter on purpose, use up to 30 remains without a price, and leave with 50. Now each skill adds its usual amount, and so makes the hold longer: raise by 8 seconds, burst by 10, wall by 6. One rule holds at all times, and the pull becomes "one more, and then I stop". Refusing dark skills during the hold was rejected, because the player would have 20 seconds with nothing to do.

The turn is never a surprise. The meter shows it in advance, and a dark skill that would fill the meter says so before it is used.

**Rejected:** a random moment of change, because a plan could not count on it. A dark side that harms living walkers directly, because it adds a threat but no decision, and does not fit a kind necromancer.

### Supply

**Dark skills have no numbers.** Remains are already a supply, one for each loss, and the meter is the price. A third limit would hide which of them stopped the player. The practice level gives the ten light skills without a limit, as in the first mode.

The mode is offered only in the practice level. Trial levels each prove one skill with a fixed supply, and raised walkers would spoil that proof. A later change with levels for this mode has to decide whether the dark skills are among the eight kinds that a main level may offer: today `skill-supply` asks for a number for every skill there. Proposal for that change: they are not among the eight, and have no number.

### Careful by rule

A necromancer who is never careless knows what will happen. So before a dark skill is used, the game shows where a burst will open the ground, and marks every living walker that stands on it. It also shows what the skill adds to the meter. Refusing a burst near the living was rejected: letting a crowd down through a floor is a good plan.

Texts say what the player does for the others. They do not threaten, blame or joke about the lost. Pictures show nothing broken, hurt or commanded against its will.

### Showing the side

- The dark side is shown in moonlight and the light side at dusk. Both exist.
- The strip names the side in a word, and the skill buttons change. So the side never depends on colour alone.
- In this mode the control that changes between dusk and moonlight (C, and D-pad down in `add-gamepad-controls`) changes sides instead. No new key is needed, and the approved gamepad layout, which is built after this change, needs no new control for it.
- Colours still never change the simulation. The side does, and the colours follow it.
- The change of colours is a single step, without a flash, so that the limit of three flashes in a second holds even when somebody changes back and forth quickly: at most one change in 30 ticks is accepted.

### Room in the tool strip

Only the skills of the active side are shown. Raise, burst and wall take the first three skill places and the keys 1, 2 and 3. The other seven places stay empty on the dark side, so that no tool moves under the pointer when the side changes. All 13 skills side by side were rejected: they leave no room for the meter.

**Since 27 December 2026** `repaint-quiet-valley` brings another strip (decision 95 in `docs/game-brief.md`). Its 21 controls end at 954 of 960 art pixels, by its calculation, so the button for the side and the meter need a second row at 1920 × 1080. At 3440 × 1440 one row should be enough. The numbers below are those of the old strip and have to be worked out again before task 3.2:

| Second row in a picture 960 art pixels wide | Art pixels |
|---|---:|
| Border | 10 |
| 10 skill places and 6 tools | 672 |
| Button for the side | 42 |
| Meter with the word for the side, at most 4 places | 168 |
| Three gaps of 18 | 54 |
| **Together** | **946** |

The button for the side is new and makes 25 controls beside the meter. The old layout of `add-skills-and-supply` held 24 in one row at 3440 × 1440, 1,666 of 1,720 art pixels, so in this mode the old strip had two rows there as well. In the first mode nothing changes. This was worked out by hand from `crates/game/src/strip.rs`.

With a gamepad the shoulder buttons step through the skills of the active side and the tools, in the order of the strip.

### Starting the mode

F2 starts the practice level again in the other mode, and a start option `--two-sides` starts the game in it. The option was `--necromancer` before. The game never uses that word. There are no menus yet. A replay stores the mode with the level.

### Pictures

Remains are the key of the Shiba, made of light and standing in the ground. `docs/story/shiba.md` forbids loose parts and a resting Shiba left behind, because that could be taken for a blocking one. A key of light is small, clear and belongs to nobody else. It comes close to the rule on loose parts, so the boss still judges the picture. A key is in the air or in water only while it sinks. As soon as something carries it, it stands in the ground.

**Since 29 December 2026** the concept pictures of decision 102 are the look that the game is planned around, and one of them shows this mode by moonlight. Where it differs from the text here, the text goes first. The rules do not change.

- **An echo walks on two legs**, as the Shibas do. The story calls it "the walk without the Shiba", so it is the same walk. The concept shows four legs.
- **It has a different outline, not only different colours**, and looks like an echo and not like a hurt Shiba. *Proposal, which the boss judges in task 1.2:* an echo is an open line without a filled body, has no scarf, and trails two threads of light. The pixel artist proves it in the picture of 20 echoes among 80 Shibas.
- **Its line has a dark edge.** A pale line alone cannot reach 3:1 against the moon or its light on the water.
- **A wall stands on ground**, as "Wall" in the specification says, on a bank or on the floor of a pool. The concept shows one in the air over the pit.
- **The wall is the echo itself.** It stops walkers only where it stands, so nothing is drawn that looks like a longer obstacle. The concept draws a net of light to the far bank.
- **The strip** uses the paper tags and the wooden board of `repaint-quiet-valley`: tags for Wake, Crumble and Stay, a control for the side, and the meter. No concept shows them.

An echo needs every pose that a raised walker can have: walk, stand, fall, thrown, get up, wall and burst.

### The story

The old reason for keeping the mode out of the story, that a kind toymaker cannot have a dark side, is withdrawn: the boss rejected it (decision 52). `docs/story/necromancer.md` says that the mode is the toymaker's second walk, which the boss approved (decision 56). The practice level still has no story. Levels for the second walk are not approved scope.

Its words, also approved:

| Here | Light side | Dark side | Meter | Remains | Raised walker | Raise | Burst | Wall |
|---|---|---|---|---|---|---|---|---|
| **There** | Lamp | Moon | Owed | Key | Echo | Wake | Crumble | Stay |

The specifications keep the working names for the rules, and the game shows the words of the second row. The names "Jekyll" and "Hyde" are not used in the game.

**Where rule and story do not fit yet:**

| Rule | Story | Answer, still a proposal |
|---|---|---|
| While held, "Owed" falls faster than on the light side | Rest pays it back, but the moon side keeps the toymaker at work | The story writer finds a reason, for example that they sit down beside a sleeper |
| Leaving the level and Clear all leave no remains | Every stopped spring keeps a last turn | The rule stays. The game need not explain it |
| The oldest of more than 30 remains disappears | The toymaker knows whose turn each one was | The rule stays, for speed. Its light goes out, and the Shiba is still fetched |
| The light side is shown at dusk | The second walk happens after four at night | As proposed there, the colours are read as lamplight. The boss judges it in the first pictures |

### One state for both modes

The mode is a property of the level. In the first mode there are no remains, no meter and no raised walkers, and the state hash gets no new words. So existing tests keep their meaning. A walker's number comes from the count of spawned walkers today. Raised walkers need numbers of their own from a second count, because they are not spawned. A separate simulation for this mode was rejected, because every later fix would be needed twice.

No technology, dependency or format is chosen here, so no ADR was consulted.

## Conflicts with other changes

| Change | Conflict | Proposed answer |
|---|---|---|
| `add-skills-and-supply` | `skill-supply` asks for a number for each skill in a main level | None now, because the mode is only in the practice level. A later change with levels decides |
| `add-skills-and-supply` | `clear-all` counts every active walker that it ends as lost | In the second mode "active" in that count means living walkers. The first mode is not touched |
| `add-skills-and-supply` | The strip has one row at 1920 × 1080 for 21 controls | This mode has more, so it has two rows there. The promise for 21 holds |
| `add-gamepad-controls` | Its stepping knows no sides | One sentence for whoever carries it: step through the skills of the active side |

## Risks / Trade-offs

- **The practice level does not need this mode.** It shows the tools, but gives no reason to be careful, and Remove is there without a limit. Whether the mode is fun can be judged only in part before it has a level of its own. That needs a later change.
- **Waiting for the meter can be dull.** 1 per second is slow. If the boss waits instead of playing, try the alternative at the exit first.
- **The hold can become long.** Each dark skill adds 6 to 10 seconds. The player chooses that, and sees the seconds, but only a playtest shows whether it is felt as fair.
- **Raised walkers collect in the level**, because nothing takes them out but burst, a hard impact, the edge and Clear all. They count towards the 100.
- **Two kinds of walkers in one crowd can be hard to tell apart** in a group of 100. The art must be checked in a crowd at real size.
- **Tick cost.** 20 swimmers alone brought the trial of `add-skills-and-supply` to 7.69 ms at the 99th percentile, of 8.0. Raised walkers count towards the same limit of 100 and do not swim, and remains need only a look at the ground. It has to be measured.
- **Tone.** Using up an echo can still feel unkind. The boss judges this with the first pictures, before the rest of the art is drawn.
