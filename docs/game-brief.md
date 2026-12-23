# Game brief

Status: 23 December 2026. The boss's answers up to that day are recorded below. Choices marked **Proposal** are still open.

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

After seeing the second options page, on the same day, the boss accepted all four of its worlds:

> I like all world designs (d, e,f, g) we could use all for different level themes

Asked which one comes first, whether the view may scroll, and whether the first playable uses this art, the boss answered:

> Lantern Falls first, scrolling is fine, use this art

After seeing the finished first theme, on the same day, the boss approved it with one change, and settled the walkers:

> art approved, but give the catapult more character first and we're sticking to the shiba walkers for now! But let's develop the other walkers for when we expand the lore

Choosing between four story directions, on the same day, the boss said:

> Back by Morning, let's go with that one

Asked about the recommended options for the story, its props, texts and pictures, the loss of a Shiba, the title and the catapult, on the same day, the boss answered:

> Yes to all

Asked about the plan for names, texts and pictures, the boat on the bank without a ribbon, two more ending pictures, the lying Shiba in ending picture 3 and the word "Stopped", on the same day, the boss answered:

> yes to all five

About the toymaker's shadow, which could not be recognised in the small cottage window, on 23 December 2026, the boss said:

> The shadow is nice touch

Asked to judge the four new props, and whether to dim the empty window of the cottage, later on the same day, the boss answered:

> yes to both, props are fine, dim the empty window

On the same day the boss added a target device:

> New requirement: trimui smart pro, nextui pak compatibility

Later that day the boss added, about the controls:

> I'm aware of the different control scheme, but I'd like the game to be playable with gamepads as well as keyboard+mouse

Asked about the order of the work, the test device and the commit of these records, still on 23 December 2026, the boss answered:

> Yes to all, and open a github repo, Public, MIT license. Fill the readme, add screenshots

Everything below that goes further is marked **Proposal** or **Confirmed**. A proposal is not a decision.

## Decisions by the boss

Given on 22 December 2026:

1. The game meant is *Lemmings 2: The Tribes*. "Sandbox catapult" means its practice mode plus the catapult. Pourable sand is not part of the first playable.
2. The physics spike is approved with the recommended stack (`rapier2d`, grid terrain, an in-house particle liquid, and Bevy as a replaceable shell) and its limits (8 ms per tick, 5,000 particles, 100 walkers).
3. Commits stay local. There is no remote, no push and no GitHub repository. *Replaced by decision 32.*
4. The game looks less like *Lemmings 2*. An asset library is to be created. The Blackfyre design system was named as inspiration at first and no longer constrains the game art.
5. The game is drawn as pixel art with colour cycling: pixels keep their palette number while the palette's colours rotate.

6. All four worlds of the second options page become level themes: Lantern Falls, Copper Coast, Toymaker's Bench and Glow Deep.
7. Lantern Falls is built first.
8. The camera scrolls.
9. The first playable uses this art, not placeholder shapes.

10. The walkers of Toymaker's Bench are wind-up Shiba Inus, as drawn on the comparison page, with better arm proportions. They replace the bears.

11. The art of Lantern Falls is approved. The catapult gets more character first.
12. The wind-up Shiba Inu is the walker of the game for now, in every theme, starting with the first playable. This widens decision 10.
13. The other walkers are developed for later, when the lore grows: hooded travellers, horned hoppers and glow newts. Until the boss brings them in, the game does not use them.
14. The story is "Back by Morning", as written in `docs/story/` for all four worlds.
15. Lantern Falls gets four new props: a steaming mug, the toymaker's shadow in the cottage window, teal ribbons and an open work bag.
16. The game shows level names, short texts, three opening pictures and four ending pictures.
17. A lost Shiba winds down gently. The landing picture gets longer, every walker set gets a picture for a loss in the water, and the counter gets a softer symbol than the cross.
18. The title is "Tumblekin: Back by Morning". It needs a proper name check before anything is published. The repository, folders and crates are not renamed. *Decision 32 published the repository before a full check: see `docs/story/names.md`.*
19. Lantern Falls uses catapult A, the lantern tower.
20. Names, texts and pictures appear as the OpenSpec change `add-story-presentation` plans it.
21. The boat of Lantern Falls lies on the bank, at least 12 cells from the water, without a ribbon. The jetty stands on solid ground.
22. A player who lost nobody sees two pictures of their own in the ending, 2b and 3b, in place of 2 and 3.
23. In ending picture 3 the waiting Shiba lies with its chin on its paws, as in play.
24. The word for lost Shibas is "Stopped", beside the moon. The count and its rule do not change.

Given on 23 December 2026:

25. The toymaker's shadow stays. Both cottages of Lantern Falls therefore have a larger round window. The producer read this from the first answer of that day.
26. The four new props of Lantern Falls are accepted as drawn.
27. The round window of the cottage without the toymaker is dim, so that nobody takes it for the exit.
28. The game is to run on the TrimUI Smart Pro as a NextUI pak. No OpenSpec change covers this yet, and nothing has been tested on the device.
29. The game is to be playable with a gamepad as well as with keyboard and mouse. The OpenSpec change `add-gamepad-controls` proposes how.
30. The order of the work: finish `add-sandbox-level`, then gamepads on the desktop, then a feasibility test on the TrimUI Smart Pro. `add-story-presentation` comes after these.
31. The boss has a TrimUI Smart Pro with NextUI to test on.
32. The repository is public on GitHub, with a full README and screenshots. This replaces decision 3.
33. The licence is MIT.

Still open: the verdict on the practice level, and the full check of the title.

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

**Confirmed** by the boss: there are four level themes, and Lantern Falls is the first.

| Theme | World |
|---|---|
| Lantern Falls | A painted river valley at dusk |
| Copper Coast | A loud, chunky island in 32 colours under a copper sky |
| Toymaker's Bench | A lamp-lit bench of wood, brass and cloth |
| Glow Deep | A cavern lit by fungi, crystals and lava |

The options pages showed each world with walkers of its own. Since decision 12 the walkers no longer belong to a world.

**Proposal** for the look:

- A theme is a complete, swappable set of art without the walkers: terrain, scenery, background, palettes and the look of the tool strip. Changing the theme changes neither the rules nor the level.
- A walker set is art of its own and works in every theme. Changing it changes neither the rules nor the level.
- What a control means never changes with the theme. Icons, cursors and lettering are shared.
- Colours cycle where it carries meaning: liquid, the exit, the catapult's tension and status lights. How much of the background cycles depends on the theme. Walkers never cycle.
- Cycling never affects the simulation or a replay. It stops on a still picture when the system asks for reduced motion, and nothing flashes more than three times in a second.
- Walkers have a silhouette of their own and can be read in a crowd of about 100 at real size. When style and readability conflict, readability wins.

`docs/asset-inventory.md` lists the assets for the spike scene and the first playable. `openspec/specs/asset-*/` and `openspec/specs/lantern-falls-props/` state how they are made and checked. `docs/theme-directions/` shows the four worlds that the boss chose.

## Story

**Confirmed** by the boss: the story is "Back by Morning". The toymaker has gone out for the night on a round of repairs and left a note. The Shibas cannot read it, so they follow the trail through the worlds, always one door behind. A Shiba that is lost has a spring that stopped. At the end the toymaker walks the round again and fetches every one of them.

**Confirmed** by the boss: the details in `docs/story/`, of which `story.md` is the spine, and decisions 15 to 17 and 20 to 27 above.

**Proposal**, because the boss was not asked: the new props of the other three worlds.

The first playable gets only the word "Stopped" and the pictures of a lost Shiba. Names, texts and story pictures come after it, in `add-story-presentation`.

## First playable

**Proposal**, except that the boss confirmed leaving out pourable sand. In scope: the sandbox level above, with walkers, three skills (dig, bridge, block), one catapult, crates, one liquid, an exit that counts rescued walkers, and recorded replays. **Confirmed:** it uses the Lantern Falls art and the Shiba walkers from the asset library, and the camera scrolls, because a level is larger than the screen.

Out of scope for the first playable:

- a campaign, level progression, scoring or tribes;
- the three themes after Lantern Falls, and any walkers other than the Shibas;
- a level editor;
- more than one liquid, and pourable sand, glue or cement;
- music and sound;
- multiplayer, online features and accounts;
- controller and touch input;
- platforms other than the boss's Linux machine;
- packaging, distribution and a store page.

Decisions 28 and 29 came after this list. The first playable stays as listed, and both follow in OpenSpec changes of their own (decision 30).

Pourable sand was considered, because the original has a sand skill. The boss confirmed on 22 December 2026 that it is not meant.

## Originality

Names, art, sound and levels are original. Nothing is copied from the Lemmings games, and their name does not appear in the title, branding or player-facing text. This is a project rule, not legal advice.
