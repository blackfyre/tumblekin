# Skill catalogue

All 52 skills of *Lemmings 2: The Tribes*, the inspiration for how the game plays. The boss asked for this list on 23 December 2026, to decide afterwards what to adopt. **Decided** on the same day: the seven skills of the first set below are adopted, with the working names Swim, Soft landing, Tunnel, Climb, Jump, Gather and Push. Swim, Soft landing and Tunnel are built: see their sheets in `docs/tools.md`. The others are not. `openspec/changes/add-skills-and-supply/` has their rules. Nothing else here is decided. What the game adopts gets names, pictures and rules of its own.

| Fit | Meaning |
|---|---|
| **Have it** | Built, under the name in the last column |
| Small | Uses the walkers and the ground as they are |
| Physics | Uses our bodies, impacts or water, so it could be better here than in the original |
| New | Needs a way of moving or aiming that the game does not have |
| Large | Needs a new material |

The column "Fit" and the notes are an estimate and are not tested. "Permanent" means that the walker keeps the skill until the level ends.

## Recommendation (proposal)

From the game designer, 23 December 2026. **The boss has adopted the first set.** The rest is still a proposal. Names in brackets are working names.

It rests on four rules: a skill is adopted only if it opens a way that the others do not; it works on one press, without aiming or steering, so that it plays alike with a gamepad; it uses impact, water or bodies where it can; and a level offers at most eight kinds, picked from the ten that would then exist.

### First set: seven new skills beside Dig, Bridge and Block

In the order in which they would be built. "Only it solves" means: with the skills of this set, in a level that does not let the player place crates, pour water or remove ground by hand. None of these situations has been built or tested.

| Skill | The situation that only it solves | Overlapping relatives that stay out |
|---|---|---|
| **Swimmer** (Swim) | A wide pool in rock, under a ceiling too low for a bridge. It also gets a floating Shiba out | Kayaker: the same for one use. Surfer: needs the fan |
| **Floater** (Soft landing) | A drop onto rock that is always deadly, or a shot of the catapult onto much lower ground. It makes the impact softer, which is our rule | Parachuter: differs mainly in wind. Slider: works only along a wall |
| **Basher** (Tunnel) | A wall of ground that reaches the ceiling, with the exit behind it. Through the side of a pool, it lets the water out | Club Basher, Flame Thrower: the same tunnel in another size |
| **Climber** (Climb) | A high rock wall at the end of a ledge too short for a bridge | Rock Climber, Booter: the same for more kinds of surface |
| **Jumper** (Jump) | A bottomless gap under a ceiling too low for a bridge. Perhaps also the hop onto a floating crate, which is not tested | Hopper, Diver, Pole Vaulter: other jumps |
| **Attractor** (Gather) | A crowd that must stop where it stands and later go on in the same direction, for example in the bucket of the catapult | None. It is the closest to our own Block: two blockers can also hold a crowd, but they turn it round |
| **Bomber** (Push) | A heavy crate that blocks a passage of rock. No skill can move a crate today, and no tool removes one | Exploder: loses the Shiba. Bazooka, Mortar: weapons, and need aiming |

- **Push would differ from the original:** a wound spring lets go and throws crates, water and Shibas nearby, but removes no ground and harms nobody by itself. A Shiba that it throws can still be lost by a hard impact. That avoids a weapon, and keeps it apart from Burst in the approved necromancer mode, which removes ground and throws nobody.
- **No skill beats every level.** Swim, Soft landing and Climb help only the Shiba that has them. A crowd still needs a way, so the supply decides.
- **Gamepad:** all seven should work with the approved layout, because they go to a highlighted Shiba. The practice level would have ten skills beside its tools. Whether stepping through that many is comfortable, and whether they fit the tool strip, is open.
- Every skill needs an OpenSpec change with its numbers, and new pictures in every walker set.

### Later set: seven

| Skill | Why later |
|---|---|
| Fencer | The way up through ground. Useful once Tunnel has proved itself |
| Miner | A sloping way down that a crowd survives. Dig and Tunnel together do much of it |
| Platformer | A level bridge for low ceilings. It would weaken Jump and Swim, so those come first |
| Laser Blaster | A shaft straight up, which could drain a pool from below. Needs another picture than a laser |
| Walker | Calls off a skill or turns one Shiba round. Comfort more than a new way |
| Roller | A real rolling body that knocks crates. Its control must be tried first |
| Thrower | A real ball. Overlaps with crates, and its throw may need aiming |

### Leave out: 35

| Group | Reason |
|---|---|
| All eight wind skills: Ballooner, Magic Carpet, Jet Pack, Twister, Surfer, Parachuter, Hang Glider, Icarus Wings | The fan steers a walker directly, against "help but not steer", and needs constant aiming, which is awkward with a gamepad |
| Scooper, Club Basher, Stomper, Flame Thrower | Dig, Tunnel or Miner at another speed, angle or size |
| Exploder, Bazooka, Mortar | A Shiba used up, or a weapon. Neither suits a kind toymaker |
| Filler, Sand Pourer, Glue Pourer | Each needs a second material. The boss ruled out sand for the first playable |
| Archer, Roper, Spearer | They need aiming, or give only a small platform that Bridge gives too |
| Stacker, Planter | A wall is what Block or a crate gives, and climbing is what Climb and Bridge give |
| Hopper, Diver, Pole Vaulter, Kayaker, Slider, Rock Climber, Shimmier, Booter, Runner | Variants of Jump, Swim, Soft landing and Climb. Runner mostly makes other skills reach further |
| Skater, Skier | Skater needs ice, which no theme has. Skier was needed in a single level |
| SuperLem | Follows the pointer: steering again |

## Wind skills

Moved with the fan, a tool with which the player blows at walkers.

| Skill | What it does | Fit | Note |
|---|---|---|---|
| Ballooner | Rises straight up on a balloon until it bursts. Takes no other skill meanwhile | New | Light body that rises. Needs the fan, or our wind would come from elsewhere |
| Magic Carpet | Glides just above the ground and sinks slowly after an edge, until it hits something | New | Overlaps with Hang Glider |
| Jet Pack | Hovers for about 10 seconds, also survives a long fall | New | Needs the fan |
| Twister | Spins on the spot and drills through ground when blown | New | Needs the fan. A player's notes advise to guide it slowly |
| Surfer | Rides on water when blown, and falls off and drowns if left alone. Also for a walker that is already in the water | Physics | A body on our water. The current could push it in place of a fan |
| Parachuter | Survives any fall and can be blown sideways. Permanent | Physics | A softer impact, which is our rule for falls. Better than Floater if there is wind |
| Hang Glider | Sails down at an angle until it hits something | New | Good for wide gaps |
| Icarus Wings | Flies level until it hits something. The fan can push it in any direction | New | Overlaps with Hang Glider |

## Skills that remove ground

| Skill | What it does | Fit | Note |
|---|---|---|---|
| Digger | Digs straight down | **Have it** | Dig |
| Basher | Digs a level tunnel | Small | Like Dig, sideways. The most useful gap in our set |
| Miner | Digs down at an angle | Small | Like Dig, diagonal |
| Scooper | Like Miner, faster and steeper | Small | Overlaps with Miner |
| Club Basher | Like Basher, with a higher tunnel | Small | Overlaps with Basher |
| Fencer | Cuts a tunnel that rises slightly | Small | The way up through ground, which nothing else gives |
| Stomper | Like Digger, faster | Small | Overlaps with Dig |
| Laser Blaster | Stands still and burns a shaft straight up, to a limited height | Small | Could also drain a pool from below |
| Flame Thrower | Burns away a small area in front | Small | Overlaps with Basher |
| Exploder | Blows itself up after 5 seconds and leaves a hole. Outside the Classic tribe it also throws walkers nearby | Physics | The walker is lost. Against the tone of the story |
| Bomber | Holds a bomb that leaves a hole, and throws and stuns walkers nearby. The bomber survives | Physics | A push on crates, walkers and water. Shows off the physics |

## Skills that add ground

| Skill | What it does | Fit | Note |
|---|---|---|---|
| Builder | 12 steps upwards | **Have it** | Bridge |
| Platformer | 12 bricks level | Small | Like Bridge, level. Crosses a gap without rising |
| Stacker | An upright wall of 12 bricks | Small | A barrier. One source says three sets of 12 bricks |
| Planter | Grows a plant that can be climbed | Small | Walkers got stuck in it |
| Filler | Pours liquid that sets and fills pits | Large | A second liquid that turns into ground. Ruled out for the first playable |
| Sand Pourer | Pours a heap or ramp | Large | The boss ruled out pourable sand on 22 December 2026 |
| Glue Pourer | Pours glue that sets and can bridge a gap | Large | As Filler |

## Skills that shoot or throw

Archer and Roper need a second click to aim. The sources disagree about the others: one general page says that all six do, but their own pages do not mention it.

| Skill | What it does | Fit | Note |
|---|---|---|---|
| Archer | Shoots an arrow that stays where it lands as a small piece of ground | New | Needs aiming |
| Thrower | Throws a ball that stays and blocks | Physics | The ball could be a real body |
| Spearer | Throws a spear that becomes a short platform | New |  |
| Bazooka | Fires a shot that makes a hole and throws walkers nearby | Physics | As Bomber, at a distance. Weapons do not suit the story |
| Mortar | Like Bazooka, in a high arc | Physics | As Bazooka |
| Roper | Shoots a hook with a rope that others walk on | New | Needs aiming. Strong for gaps and climbs |

## Skills of movement

| Skill | What it does | Fit | Note |
|---|---|---|---|
| Walker | Stops the current skill, or turns a walker round | Small | Also a way to call off any mistake |
| Runner | Runs, hops off edges, and jumps and throws further. Permanent | Small |  |
| Jumper | Jumps once, over a gap or a low wall | Small | A basic move that we lack |
| Hopper | Keeps hopping until it hits a ceiling or falls too far | Small | Overlaps with Jumper. The sources disagree whether a wall stops it or turns it round |
| Skater | Crosses ice. Permanent | New | Only with ice, which no theme has |
| Swimmer | Swims and climbs out at the bank. Permanent | Physics | The one the boss missed. **Have it**: Swim |
| Kayaker | Takes a walker that is already drowning to the shore once, in a boat | Physics | Swimmer for a single use |
| Roller | Rolls along the ground at a steady high speed, also on slopes | Physics | A real rolling body is possible |
| Climber | Climbs upright walls, and falls at an overhang. Permanent | Small | Nothing climbs in our game yet |
| Booter | Walks on walls and ceilings with magnetic boots | New | Overlaps with Climber and Shimmier |

## Other skills

| Skill | What it does | Fit | Note |
|---|---|---|---|
| Blocker | Stands still and turns others round. Offered only in the Classic tribe | **Have it** | Block |
| Attractor | Plays music, and everybody nearby stops and dances until the player gives the musician another skill | Small | Keeps a crowd in one place. Did in most tribes what Blocker did in the first game. Suits the Shibas, and gives the sound something to do |
| Floater | Survives any fall under an umbrella. Permanent | Physics | The impact rule makes it valuable |
| Slider | Slides down walls and survives any height. Permanent | Small | Overlaps with Floater wherever the drop is a wall |
| Rock Climber | Like Climber, also over overhangs of up to 45 degrees. Permanent | Small | Overlaps with Climber |
| Shimmier | Jumps up and moves along a ceiling | New |  |
| Diver | Jumps forward and lies stunned for a moment | Small | Overlaps with Jumper |
| Skier | Skis faster than a walk, speeds up downhill, slows down uphill and jumps off bumps | Physics | Was needed in one level |
| Pole Vaulter | Vaults over a gap or up a step | New | Overlaps with Jumper |
| SuperLem | Flies after the pointer. Only one at a time | New | Awkward with a gamepad |

## Not skills, but part of the toolset

| Tool | What it does | Here |
|---|---|---|
| Fan | Blows at walkers with a wind skill, and moves swinging chains | Missing |
| Nuke | Every remaining walker explodes after a countdown, and no new ones enter | Missing. "Clear all" is proposed in `docs/tools.md` |
| Fast forward | Speeds the game up | Missing |
| Supply | At most eight different skills in a level, each with a number | Missing. Proposed in `docs/tools.md` |

## Limits of this list

- The number of skills depends on whether Walker counts: this list has 52 with it. Wikipedia counts 51, which are the 8 of the first game and 43 new ones, and a second list on the fan wiki gives the same 51 by name, without Walker.
- Checked again on the same day: every name in the fan wiki's list for this game is here once, and none is missing.
- The descriptions come from fan pages, not from the original manual, and nobody checked them in the original game. Console versions left some skills out. Not listed: Magic Bridge and Pyramider, which only the versions for small Nintendo and Sega consoles had, and User, which only the demo for the PC had.

Sources, read on 23 December 2026: <https://lemmings.fandom.com/wiki/List_of_Skills_in_Lemmings_2:_The_Tribes> and the pages that it links to, <https://lemmings.fandom.com/wiki/Skill>, <https://en.wikipedia.org/wiki/Lemmings_2:_The_Tribes>, <https://almarsguides.com/retro/walkthroughs/gameboy/games/lemmings-2-the-tribes/misc/lists/skills/>, and a player's notes from the 1990s, <https://discmaster.textfiles.com/view/7506/hackers_encyclopedia.iso/pc/softdox/lem2sk.txt>.
