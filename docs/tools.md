# Tool sheets

One sheet for every tool of the player: what it does, what effects it has, and how to deal with them. The boss asked for this on 23 December 2026.

- **Built** sheets describe the game as it is. The rules are in `openspec/specs/`, and the numbers are constants in `crates/sim/src/` and `crates/game/src/play.rs`. If a sheet and the specification disagree, the specification counts.
- **Adopted** sheets are not built. The boss has adopted seven skills, and has approved their rules, supply and Clear all in `openspec/changes/add-skills-and-supply/`. Of these, Swim, Soft landing, Tunnel, supply and Clear all are built, and the boss accepted Clear all on 31 December 2026 (decision 154).
- All skills of the game that inspired this one are in `docs/skill-catalogue.md`.
- The tools of the necromancer mode are in `openspec/changes/add-necromancer-mode/design.md`. The boss approved their rules as a first version on 23 December 2026. They are not built.

A walker is 6 cells wide and 10 high, and walks 30 cells per second. One second has 60 ticks.

## Overview

| Tool | Key | Works on | Use it to | State |
|---|---|---|---|---|
| Dig | 1 | A walker | Go down | Built |
| Bridge | 2 | A walker | Go up, or cross a gap | Built |
| Block | 3 | A walker | Turn the crowd round | Built |
| Spawn | 4 | The hatch | Add a walker | Built |
| Crate | 5 | A free place | Block, step up, or float | Built |
| Pour | 6 | A place | Add water | Built |
| Remove | 7 | Ground | Open a way, or drain water | Built |
| Fire | 8 | The catapult | Throw walkers and crates | Built |
| Swim | 9 | A walker | Cross water, or get out of it | Built |
| Soft landing | 0 | A walker | Survive a long fall | Built |
| Tunnel | G | A walker | Go through a wall of ground | Built |
| Climb | H | A walker | Go up a wall | Adopted, not built |
| Jump | J | A walker | Cross a gap below a low ceiling | Adopted, not built |
| Gather | K | A walker | Stop a crowd and let it go on later | Adopted, not built |
| Push | L | A walker | Move a crate | Adopted, not built |
| Clear all | X, twice | All walkers | End a level that is decided | Built |

The keys of what is not built are proposals.

Pause, single step, reset, saving and replay control the game, not the level, so they have no sheet.

## Rules for all skills

- A skill goes to one walker, which is highlighted before the click. It starts in the next tick.
- It is refused for a walker that is falling, thrown, floating or getting up, and for one that has the skill already. A refusal changes nothing and is shown.
- A new skill replaces the old one.
- A **learnt** skill is different: so far these are Swim and Soft landing. It goes to a walker in any state, also a falling, thrown or floating one, does not interrupt what it does, and is kept until the walker leaves the level. While the skill is selected, every walker that has it carries its sign. The highlighted walker shows the signs of all that it has learnt, whatever is selected.
- In the practice level nothing runs out. Other levels can give a number: see "Supply".

## Supply

- A level says for each skill and each tool whether it is not offered, has no limit, or can be used 1 to 99 times. The number that is left stands in the lower right corner of the button, larger and bolder than the key in the lower left corner. At 0 the button is dull with a bar across it, and the game says that none is left.
- Only what is accepted uses one up: a refusal, ending a block or opening the basket uses none. A skill that is replaced or lost with its walker does not come back. Starting again brings all numbers back.
- What a level does not offer has no button, and its key only says so.
- Clear all is always there and has no number.
- When the last shot is used up, the bucket of the catapult keeps nobody any more.
- The practice level has no limits. `trial-swim` offers Swim 10, Bridge 2, Block 1 and Spawn 10, and nothing else. `trial-soft-landing` offers Soft landing 10, Bridge 1, Block 1 and Spawn 10. `trial-tunnel` offers Tunnel 1, Dig 1, Block 1 and Spawn 10.
- A main level offers at most eight kinds of skills. The limit of eight is still a proposal, and there are no main levels yet.

## Skills

### Dig (built)

| | |
|---|---|
| **What it does** | The walker removes the ground below itself in a shaft 8 cells wide, 10 cells deep per second |
| **Ends when** | It breaks through and falls, or meets rock, a crate or the catapult. Then it walks on |
| **Refused** | Also when rock is anywhere below its body |
| **Effects** | The hole stays. Other walkers fall in. Water runs through it. Scenery that stood on the ground disappears |
| **How to deal with it** | Stop a digger with Block or Bridge. Lead others over the hole with a bridge. A fall from rest of up to about 136 cells onto level ground is survived, because the impact stays below 207 cells per second |

### Bridge (built)

| | |
|---|---|
| **What it does** | The walker builds 12 rising steps in the direction it faces, about 50 cells long and 24 high, in about 10 seconds. Then it walks on |
| **Ends early at** | An obstacle, a blocking walker, the catapult's arm, the hatch, or the edge of the level. The builder turns round |
| **Effects** | The steps are solid ground: others walk on them, and they can be dug or removed |
| **With a crowd** | It never shuts a walker in. It waits for those who pass, and gives up after 5 seconds without a break. A dense crowd therefore holds it up |
| **How to deal with it** | Hold the crowd back with Block before you build. Remove a bridge in the wrong place with Remove or Dig |

### Block (built)

| | |
|---|---|
| **What it does** | The walker stands still and turns every walker round that reaches it |
| **Ends when** | The player uses Block on it again, gives it another skill, removes its ground, or a body or water 8 cells deep moves it |
| **Effects** | It is not rescued while it blocks. Builders turn round at it too |
| **How to deal with it** | End the blocking with key 3 and a click. A thrown walker or a flood gets past it |

## Tools of the level

### Spawn (built)

| | |
|---|---|
| **What it does** | One walker enters through the hatch, facing right |
| **Refused** | With 100 active walkers, or while ground, a bridge or a crate fills the hatch |
| **Effects** | More walkers to rescue, and a denser crowd |
| **How to deal with it** | Clear the hatch with Remove if it is a bridge or ground. No tool removes a crate |

### Swim (built)

| | |
|---|---|
| **What it does** | Learnt. In water the walker swims in the direction it faces at 15 cells per second, and climbs out at a bank up to 4 cells above the surface. It turns round only when something solid is directly ahead, such as a wall, and it gets less than 1 cell further in 30 ticks. A current that merely holds it up does not turn it. It does not tire |
| **Refused** | For a walker that can swim already |
| **Effects** | Water becomes an obstacle with an answer. Given to a tired walker, it saves it. A strong current still carries a swimmer away, and 5 seconds with the head under water, for example under a heavy crate, still end it |
| **Known limit** | A swimmer does not push water aside and is not lifted by it, so it swims on evenly but makes no waves. A walker that falls in does push water aside until it has slowed down |
| **How to deal with it** | A higher bank or a light crate turns it round. Fill the pool to at most 4 cells below the bank. The practice pool takes about 360 particles. In a test at least 9 of 10 swimmers get out of it within 30 seconds (`crates/sim/src/tests/swim.rs`) |
| **Not judged yet** | The speed of 15 and the bank of 4 cells are first values, to be tuned by playing |

### Soft landing (built)

| | |
|---|---|
| **What it does** | Learnt. When the walker falls faster than 80 cells per second, which takes a fall of about 20 cells, its aid opens: a Shiba's scarf fills with air. It slows down to 60 cells per second and survives the landing, whatever the height. Sideways it slows down to 30 |
| **Ends when** | The aid closes on ground, on a crate, on the catapult, afloat, and when something throws the walker upwards. A wall at its side does not close it, and neither does a crate that falls with it. The skill stays, and the aid opens again in the next fall |
| **Refused** | For a walker that has it already |
| **Effects** | Works after a shot of the catapult too: over level ground the walkers come down 161 to 226 cells from the hinge, and also survive on ground 100 cells lower. Given too late, it does not slow the fall enough: 5 cells above the ground a walker that falls at 240 is lost |
| **Does not help** | Against a wall hit sideways at more than 207 cells per second, or in water, where the walker floats and tires. A heavy crate that falls onto a sinking walker presses it down, and the impact can end it |
| **How to deal with it** | It helps only the walker that has it. For a crowd, make the fall shorter |
| **Judged** | The boss confirmed the scarf, the speed of 60, and giving the skill to a Shiba that already falls, and a heavy crate stays dangerous (decisions 156 to 159) |

### Tunnel (built)

| | |
|---|---|
| **What it does** | The walker walks up to the ground ahead, up to 30 cells, and carries a sign on the way. Then it removes a level passage 12 cells high, 15 cells per second |
| **Ends when** | It comes out on the other side. At rock, a crate or a blocking walker it turns round. It also ends when it falls or floats |
| **Refused** | When no removable ground too high for a step lies within 30 cells ahead, or when something else stops the walker before it: rock, a crate, a blocking walker or an edge |
| **Effects** | The passage stays, and all others can use it. Water runs through it. Crates above it fall. It goes through a bridge that stands in the way like a wall. Steps of up to 4 cells behind the wall stay, unless the roof above them is too low for a walker |
| **With a crowd** | Whoever follows closely turns round at the end of the passage, and gets through when something turns it back |
| **Known limits** | Rock in the way counts only in the lower 10 cells. An old hole of 3 cells is crossed. Behind one of 8 cells the walker turns round at the next wall. It is not rescued while it tunnels |
| **How to deal with it** | Give another skill to stop it. Before a pool, expect the water to carry the walker back |
| **Judged** | The boss confirmed the paws, the speed, and that close followers turn round (decisions 160, 162 and 163). The height of 12 and the way of 30 cells are first values, to be tuned by playing |

### Crate, light or heavy (built)

| | |
|---|---|
| **What it does** | Places a crate of 12 × 12 cells. Key 5 again changes between light and heavy |
| **Refused** | With 30 crates, or where the square is not free of ground, water, walkers, crates and the catapult |
| **Effects** | Walkers turn round at it, and walk on top of it when they get there. It falls, stacks and can be thrown. The light one floats, the heavy one sinks |
| **Known limit** | Water that covers a crate later can hold it under the surface |
| **How to deal with it** | No tool removes a crate. Take away its ground, float it off, throw it, or bridge over it. The catapult's arm breaks one that blocks its way back |

### Pour (built)

| | |
|---|---|
| **What it does** | Adds up to 12 particles of water. Hold to pour 15 times per second |
| **Refused** | With 5,000 particles in the level |
| **Effects** | Water flows, pushes bodies, lifts light crates, and carries a walker away from a depth of 8 cells. More water costs more computing time |
| **How to deal with it** | Drain it: remove ground below or beside it. Rock cannot be removed. Walkers wade through up to 8 cells |

### Remove (built)

| | |
|---|---|
| **What it does** | Removes a circle of ground with a radius of 6 cells. Hold to go on |
| **Refused** | Where there is only air or rock |
| **Effects** | Whatever stood there falls: walkers, blockers and crates. Water runs out. Scenery on that ground disappears |
| **How to deal with it** | Ground does not come back. Bridge over the hole, or reset the level |

### Fire (built)

| | |
|---|---|
| **What it does** | The arm snaps up, hits a crossbar and bounces. It throws everything that stands on it, walkers and crates alike, equally far whatever it carries. An open basket closes in the same moment |
| **Refused** | Until the arm is back and wound, about 3.3 seconds after the last shot. Four lamps light up meanwhile, and a latch closes when it is ready |
| **Loading** | Walkers that walk into the bucket stay in it and turn at its ends until the next shot, also while the arm is being wound. A walker with Dig finds no ground there, one with Block stands still, and one with Bridge walks on |
| **Effects** | Thrown walkers tumble, land, get up and walk on away from the catapult. From the bucket they land 148 to 205 cells from the hinge on level ground, 8 of 10 of them between 154 and 189, and all survive. On lower ground the impact is harder: 100 cells lower, all are lost. Those between the bucket and the hinge fly much less far: 9 to 97 cells from the hinge. In the practice level that is in front of the pool or in it |
| **How to deal with it** | Wait until the walkers are in the bucket. Without a shot they get out by opening the basket: see below. Water 8 cells deep or a crate that pushes them takes them out too. A crate dropped on them knocks them down. They crawl out from below it and get up: within 10 seconds in at least 99% of drops, and in rare cases after about 20. In a pit less than 20 cells wide a crate can hold walkers down for good. Two or three crates can do it in wider pits too, but rarely: in 4 and 5 of 960 drops each. Then dig away the ground below them or beside them. That usually frees them, but not always: in one series all 20 digs did, in another one walker was still down in 4 of 20 |

### Basket of the catapult (built)

The player reads "basket". The code and the specifications call it the bucket. It has no button in the strip and no key of its own.

| | |
|---|---|
| **What it does** | A click on it folds the side down where walkers come in, and all walk out there, within 2 seconds. Another click closes it. By keyboard: the aim (W, A, S, D) and Enter |
| **When a click means something else** | With a skill or a tool chosen, the click uses that and never opens the basket. Esc puts it away. A walker chosen with Tab waits for a skill as well |
| **Refused** | While the arm is raised or on its way back. While it is being wound it opens, and winding goes on |
| **Effects** | While it is open it keeps nobody: whoever walks up turns at the inner side and walks out again. Fire closes it and shoots at once: whoever is still in it is thrown, and whoever has a foot on the bank walks on there. A crate can fall out over the open side |
| **How to deal with it** | Close it before the next load, or Fire while the right walkers are still in it. A walker with Block holds those behind it back, so release it. A crate in the way does not stop the side from closing: it is pushed away. Starting again closes it |

### Clear all (built)

| | |
|---|---|
| **What it does** | All active walkers wind down after a countdown of 3 seconds. Mostly for blockers that are left at the end |
| **Protection** | It needs two uses within 3 seconds. The first one only says what a second one does. Another use during the countdown calls it off |
| **Refused** | When no walker is active, or when everybody winds down already |
| **Effects** | Every walker that is left counts as "Stopped". Those in the air wind down when something carries them from below: who flies against a cliff falls to its foot first. No ground is lost, and nobody new enters until all are gone. It is over at the latest 10 seconds after the countdown |
| **How to deal with it** | First end the blocking of those that can still be rescued. Whoever reaches the exit during the countdown is rescued |

## Dangers

| Danger | What happens now | How to deal with it |
|---|---|---|
| Hard impact | Only the impact kills, not the fall. A walker is lost when it hits something solid at more than 207 cells per second, measured towards the surface. Speed along the surface does not count, nor does how it got so fast. From rest, that is a fall of about 136 cells onto level ground | Below the ledge, two ways are reliable: stack two heavy crates where the walkers come down, or dig a hole through the ledge for a shorter fall. Bridge over a gap. Deep water softens the impact for a few walkers but does not reliably save a crowd: below the ledge all of 5 survived, but not all of 36 or 90 |
| Water over the head | It paddles up. It is lost only when its head stays under for 5 seconds, for example below a ceiling | Drain the water, or open the ceiling |
| Water at the surface | A walker that cannot swim is lost after 10 seconds afloat (600 ticks) in water of at least 8 cells. The count goes on while it bobs, and starts again only when it stands on its feet. For the last 3 seconds (180 ticks) it slumps and hangs lower, with its head sunk to one side | Give it Swim, also at the last moment. Or let it touch the ground: drain the water below 8 cells |
| Edge of the level | A walker that leaves at a side or at the bottom is lost | Block, or an obstacle |

## Planned

The skills of this section are not built. The rules are in `openspec/changes/add-skills-and-supply/`, which the boss approved on 23 December 2026 (decision 48 in `docs/game-brief.md`). Except for the 10 seconds and the number of swimmers that get out of the full practice pool, all numbers are first guesses, to be tuned by playing.

**Learnt** skills are Swim, Soft landing and Climb: see "Rules for all skills". The others are **done** once and follow the rules for all skills above.

### Climb (adopted, not built)

| | |
|---|---|
| **What it does** | Learnt. The walker climbs walls of ground and rock at 15 cells per second and walks on at the top |
| **Ends when** | An overhang of more than 2 cells makes it let go, turn round and fall |
| **Refused** | For a walker that has it already |
| **Effects** | A swimmer that can climb gets out of any pool with open walls. A climber can fall from a great height |
| **How to deal with it** | A crate or a blocking walker turns it round. Nobody climbs in the outermost 8 cells of the level |

### Jump (adopted, not built)

| | |
|---|---|
| **What it does** | The walker jumps once, about 10 cells high and 37 far. It waits up to 30 cells for an edge or an obstacle, and otherwise jumps at once |
| **Refused** | For a walker that is not on the ground |
| **Effects** | Clears a gap or a blocking walker, but not a crate on the ground. Landing more than about 126 cells below is deadly |
| **How to deal with it** | A gap of 42 cells is too wide. Against a wall it falls down and turns round |

### Gather (adopted, not built)

| | |
|---|---|
| **What it does** | The walker stands and makes music. Whoever walks within 16 cells stops, and later goes on in the same direction |
| **Ends when** | The player uses Gather on it again, gives it another skill that is done, removes its ground, fires the catapult below it, or a body or water moves it |
| **Refused** | For a walker that is not on the ground |
| **Effects** | Holds a crowd, also in the bucket. Walkers that do a skill go on. The one that makes music is not rescued meanwhile |
| **How to deal with it** | End it with its key and a click. Give a held walker a skill to send it off alone |

### Push (adopted, not built)

| | |
|---|---|
| **What it does** | After 1 second the walker pushes crates, water and walkers up to 24 cells ahead, once |
| **Refused** | For a walker that is not on the ground |
| **Effects** | Heavy and light crates fly equally far. Walkers fly about 19 cells. It removes no ground and kills nobody by itself, but a pushed walker can fall to its loss |
| **How to deal with it** | Keep the crowd behind the walker. Ground in between protects |
