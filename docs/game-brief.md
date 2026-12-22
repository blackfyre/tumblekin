# Game brief

Status: 22 December 2026. The boss's answers of the same day are recorded below. Choices marked **Proposal** are still open.

## The request

The boss's words:

> I've really enjoyed lemmings on my Amiga, the one that had the sandbox catapult. Let's setup a project to create a game that's similar, written in rust and has a proper 2d physics engine, with fluid dynamics

What this states:

- a game similar to that Lemmings game;
- written in Rust;
- a proper 2D physics engine;
- fluid dynamics.

On 22 December 2026 the boss added, about the look:

> I'd like the game to be less lemmings 2 in it's looks and more inspired by the Blackfyre design system, so an asset library creation seems to be in order

Later on the same day the boss settled the art form:

> I'd like to see pixel color cycling animations in the game, so the visuals will have to in that direction

After seeing the first options page, still on 22 December 2026, the boss withdrew the design system as a guide:

> Maybe the application of the design system wasn't the best of my ideas. I'd like to see a couple additional visual options.

Everything below that goes further is marked **Proposal** or **Confirmed**. A proposal is not a decision.

## Decisions by the boss

Given on 22 December 2026:

1. The game meant is *Lemmings 2: The Tribes*. "Sandbox catapult" means its practice mode plus the catapult. Pourable sand is not part of the first playable.
2. The physics spike is approved with the recommended stack (`rapier2d`, grid terrain, an in-house particle liquid, and Bevy as a replaceable shell) and its limits (8 ms per tick, 5,000 particles, 100 walkers).
3. Commits stay local. There is no remote, no push and no GitHub repository.
4. The game looks less like *Lemmings 2*. An asset library is to be created. The Blackfyre design system was named as inspiration at first and no longer constrains the game art.
5. The game is drawn as pixel art with colour cycling: pixels keep their palette number while the palette's colours rotate.

Still open: the visual direction, the licence and the final name.

## Which game is meant

**Confirmed** by the boss: *Lemmings 2: The Tribes* (DMA Design, published by Psygnosis, 1993, released on the Amiga).

| Question | Finding | Source |
|---|---|---|
| Did it have a practice mode? | Yes. The player tries any eight skills in one of four practice levels. | [1] |
| Did it have catapults? | Yes. The Medieval tribe has a catapult that fires lemmings to the left. Several other tribes have cannons with the same function. In the Cavelem tribe, a triceratops flicks lemmings with its tail. | [2] |
| Which skills handled sand or similar material? | The Sand Pourer pours a mound for making ramps. The Glue Pourer pours glue that flows along until it stops. The Filler pours cement that covers traps and fills pits. | [2] |
| Which skills handled water? | Lemmings drown in water unless they are a Swimmer, Kayaker or Surfer. | [2] |

Not confirmed by a source:

- **Whether a catapult appeared in a practice level.** No source found says so. This does not affect the project, because the boss wants both the practice mode and the catapult.
- **Whether the Amiga version matches source [2] in detail.** That guide covers the Mega Drive version. No copy of the Amiga manual was found.

Sources, read on 22 December 2026:

1. <https://en.wikipedia.org/wiki/Lemmings_2:_The_Tribes>
2. Player guide, Mega Drive version: <https://www.video-games-museum.com/en/faqs/Megadrive/3027-Lemmings-2-The-Tribes.pdf> (sections on skills, traps, "Water" and "Cannons")

## Core loop

**Proposal**, based on the genre that the request names:

1. Walkers enter the level from a hatch, one after another. They walk on their own, turn at walls and fall off edges.
2. The player cannot steer them. The player assigns a skill to one walker at a time, from a limited supply.
3. Skills change the level or the walker: dig, build a bridge, block the way.
4. The level is won when enough walkers reach the exit. Walkers can die by falling too far, drowning or being crushed.

## What the physics adds

The boss asked for a physics engine and fluid dynamics. How each one affects play is a **Proposal**:

- **Rigid bodies.** Crates, logs and boulders fall, stack, roll and can be pushed. They can block a path, form a bridge or crush walkers.
- **Catapults.** A real mechanism throws whatever stands on it, walkers and crates alike. A thrown walker tumbles, lands, then gets up and walks on if it survives.
- **Destructible terrain.** Digging and impacts remove ground. Whatever rested on it falls.
- **Liquids that flow, push, float and drown.** Breach a dam and the water runs out. The current pushes loose bodies. Light bodies float and heavy ones sink, so a crate can become a raft. A walker submerged for too long drowns.

The intended appeal is that these interact: drain a lake into a pit, float a crate across it, and throw the crowd over the rest.

## Sandbox mode

**Confirmed:** a practice mode with a catapult. **Proposal** for its content: one level with no win or loss condition, where the player can freely spawn walkers, assign every skill without a limit, place crates, pour liquid, remove ground, use a catapult, pause, advance one step and reset.

It comes first because the boss asked for it, and because it exercises every physical system without needing level design.

## Look and feel

**Confirmed** by the boss: the look moves away from the look of *Lemmings 2*. It does not have to follow the Blackfyre design system. The older game remains the inspiration for how the game plays, not for how it looks. The art is pixel art with colour cycling.

**Open:** the visual direction. The boss chooses it from two options pages, with directions A to C and D to G, all in pixel art with colour cycling. No asset for the library is drawn before that.

**Proposal** for the look:

- Each direction has its own world, palette, light, walker character and tool strip.
- Colours cycle where it carries meaning: liquid, the exit, the catapult's tension and status lights. How much of the background cycles depends on the direction. Walkers never cycle.
- Cycling never affects the simulation or a replay. It stops on a still picture when the system asks for reduced motion, and nothing flashes more than three times in a second.
- Walkers have a silhouette of their own and can be read in a crowd of about 100 at real size. When style and readability conflict, readability wins.

`docs/asset-inventory.md` lists the assets for the spike scene and the first playable. The OpenSpec change `add-asset-library` describes how they are made and checked.

## First playable

**Proposal**, except that the boss confirmed leaving out pourable sand. In scope: the sandbox level above, with walkers, three skills (dig, bridge, block), one catapult, crates, one liquid, an exit that counts rescued walkers, and recorded replays. Placeholder art made of simple original shapes. Whether the first playable shows the asset library instead is an open decision for the boss.

Out of scope for the first playable:

- a campaign, level progression, scoring, tribes or themes;
- a level editor;
- more than one liquid, and pourable sand, glue or cement;
- final art, unless the boss decides that the first playable shows the asset library;
- music and sound;
- multiplayer, online features and accounts;
- controller and touch input;
- platforms other than the boss's Linux machine;
- packaging, distribution and a store page.

Pourable sand was considered, because the original has a sand skill. The boss confirmed on 22 December 2026 that it is not meant.

## Originality

Names, art, sound and levels are original. Nothing is copied from the Lemmings games, and their name does not appear in the title, branding or player-facing text. This is a project rule, not legal advice.
