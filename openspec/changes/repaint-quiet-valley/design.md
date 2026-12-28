# Design

## Context

The trial scene is one still view of 960 × 540 art pixels, in both colourways, with 16 Shibas and a short animation of the crowd. It is painted outside the game. It has no exit, hatch, cottage, deadly gap or cut ground, and nobody has seen it scroll. It uses 128 colours in that one view and ignores the palette's budget. So it shows a direction. It does not prove that the game can look like this everywhere.

No architecture decision record was checked, because the gateway could not be reached. This plan adds no dependency, library or file format.

### Measured

Lightness is CIE L*, from 0 (black) to 100 (white), averaged over an area. "Today" is the game with the pictures of rounds 1 and 2. Values are for dusk / moonlight.

| What | Today | Trial | Round 1, first set | Round 1, middle set |
|---|---:|---:|---:|---:|
| Shibas in front | 69 / 71 | 71 / 73 | 69 / 71 | 69 / 71 |
| Shibas in the back row, by calculation | 54 / 56 | 53 / 55 | 54 / 56 | 54 / 56 |
| Walkable edge | 54 / 48 | 52 / 46 | 50 / 45 | 54 / 50 |
| Ground below it | 40 / 34 | 31 / 21 | 33 / 24 | 36 / 29 |
| Lightest background area of 32 × 32 art pixels | 98 / 99 | 61 / 38 | 44 / 40 | 49 / 46 |
| Pool | 60 / 55 | 28 / 26 | 30 / 26 | 40 / 36 |

- **"Today" and both sets of round 1** come from `check`, except the pool. That is one area of the still practice level at its start. `check` measures flat ground, every background layer as a whole, and every position of the moving colours.
- **"Trial"** is measured by hand in its one view, so it can differ by a few steps. For its Shibas, pixels as dark as their outline were left out by a threshold.
- The first version of this table had 41 / 34 for today's edge and 70 / 67 for today's pool. Both were measured by hand in another view and could not be repeated.

Today the lightest part of the background is far lighter than the crowd. In front of the sun the picture behind the Shibas had 78 / 75, but beside it only 31 / 22. In the trial one thing is still wrong: at dusk the glow at the right (61) is lighter than the back row and the walkable edge.

## Goals / Non-Goals

**Goals:** a picture in which walkers are clearest and edges come second, at every place of the level; a strip that holds all planned controls; every accepted rule about ground and background still met.

**Non-Goals:** more moving colours, a new theme, a different scale, or a change of level layout. Pixel art and colour cycling are settled.

## Decisions

### What stays clearest

The check measures four differences in each colourway, at every position of every cycle range:

| Rule | Limit | Trial, dusk / moonlight |
|---|---:|---:|
| Front walkers lighter than the walkable edge | 15 | 19 / 27 |
| Walkable edge lighter than the ground below | 15 | 21 / 25 |
| Walkable edge lighter than any background area | 4 | **-9** / 8 |
| Back row lighter than any background area | 5 | **-8** / 17 |

This reasoning is from before the verdict on the colours: see "Result of round 1". Task 1.9 decides which limits stay. With the trial's edges this allows a background of at most 48 at dusk and 42 by moonlight. The glow at dusk has to lose about 13 steps. It can keep its orange: the limit is about light, not hue. The sun, the moon, falls and lit windows get no exception. An area of 32 × 32 averages a small lamp away, but not a wide glow.

These limits are proposals from one view. If a round shows that one cannot be met at some place, the work stops and the boss gets both pictures.

The check looks at areas of 32 × 32 art pixels that lie 16 apart. The walkable edge is flat ground with its grown edge, and the ground below it is measured from 6 to 24 cells down, before the first darker step.

The check does not measure trees, props and crates against walkers, because nobody has measured them in the trial. They are judged in the grey picture.

### Colours come first, and stay in the ramps

- 210 of 216 allowed entries are in use. The ramps for sky, mountains, cliff, forest, leaves, bark, earth, stone, timber, iron and gold keep their numbers. They were to get new colours, but the boss kept the old ones.
- Paper has no ramp. It gets three entries at the end, 210 to 212, so 213 are used and 43 stay free. At least 40 must stay free. Wood uses `timber` and brass uses `gold`.
- No range is added, moved or given another speed.
- Whether the ramps are enough for the painted sky and the cliff was open. Round 1 answered it: they are.

Dusk is the reference colourway, and its colours stand inside every PNG of the theme. So round 1 has to rewrite the palette in all of them. A new command of `tools/assets/pixels.mjs` does only that and fails if one pixel's number would differ.

Round 1 is judged on the game's current drawings in the new colours, together with one new piece of ground of 512 × 512 art pixels. After the boss's answer the colours are settled, and `rebuild-catapult` can paint its final pictures. A later change to a ramp that the catapult uses (`timber`, `iron`, `gold`, `stone`, `tension`) must be told to whoever carries that change.

### Result of round 1

**The boss did not accept the first colours.** The verdict of 27 December 2026 after playing: "new colors are too muted, wou should the middleground between the old and the new color sets". The direction stays. The middle set below was the answer to it.

**The boss did not accept the middle set either.** After comparing all three: "Let's keep the most vibrant one the muted versions don't look as good" (27 December 2026). So the colours of the game stay as they were before this change. Only the three entries for paper are new. Everything below about the two muted sets is history.

**The old colours against the limits,** from `check`:

| Difference | Limit | Dusk | Moonlight | |
|---|---:|---:|---:|---|
| Front row over walkable edge | 15 | 15.2 | 22.6 | Passes |
| Walkable edge over ground | 15 | 13.7 | 14.2 | Misses by 1.3 / 0.8 |
| Walkable edge over any background area | 4 | -43.8 | -50.6 | Misses by 47.8 / 54.6 |
| Back row over any background area | 5 | -43.2 | -43.1 | Misses by 48.2 / 48.1 |

The lightest area is the sun or the moon. The limits and the specification are unchanged, so `check` fails, and so do the five tests of the asset tool that expect a library without a fault. This stays so until task 1.9.

| Difference | Limit | First set, dusk / moonlight | Middle set, dusk / moonlight |
|---|---:|---:|---:|
| Front row over walkable edge | 15 | 19.4 / 26.1 | 15.4 / 20.9 |
| Walkable edge over ground | 15 | 17.0 / 20.6 | 17.2 / 20.8 |
| Walkable edge over background | 4 | 5.7 / 4.8 | 4.4 / 4.0 |
| Back row over background | 5 | 10.5 / 15.8 | 5.2 / 9.8 |

**The middle set** starts at the exact middle of the old colours and the first set, taken for each palette entry in OKLab. Ground, trunk, timber, stone and far trees stay exactly there. The limits did not change, and these places differ:

| Place | Exact middle, dusk / moonlight | Middle set | Why |
|---|---:|---:|---|
| Lightest background area | 69.8 / 69.3 | 49.2 / 46.0 | The exact middle breaks the rule for the edge by 22 / 27 steps, and the rule for the back row by 20 / 19 |
| Walkable edge | 51.8 / 46.6 | 53.6 / 50.0 | Paler, so that the background may be lighter too |
| Great fall, one area | 52 / 49 | 44 / 41 | Same rule. The hue stays |
| Pool, one area | 45 / 40 | 40 / 36 | Same rule, because water counts as background |
| Low sky, one area | 53 / 45 | 42 / 34 | Same rule. Its colour is stronger than in the exact middle, to make up for the lost light |

The light tones of clouds, mountains, lake, mist and lit cliff are darker than the middle for the same reason. The leaves are paler, because the edge uses their ramp.

- **Dark tones stay at the middle, and only light ones are pressed together,** so the range of light is wider than in the first set.
- **Hue was corrected by eye at the horizon.** A yellow glow turns to mustard when it gets this dark, so it is orange. By moonlight the horizon stays blue in place of a greenish grey.
- **Little room is left.** The front row at dusk and the background by moonlight are less than one step from their limits. Round 3 must not make the edge paler at dusk, and round 4 must not make the sky lighter.
- **History:** both muted sets are kept in `colours/` in this change, as `round-1-*.toml` and `middle-*.toml`. The game does not read them.

What else round 1 showed:

- **The ramps are enough.** Sky, hills, lake, the low cliff with houses and a fall, the island tower and dim windows were marked out in flat areas, with 73 palette numbers and no new one. The sky needs 12 of its 16 steps. Dim windows use `gold` and `timber`, because `lamp` is bright and moves. The lightest area was 40 at dusk and 31 by moonlight, in the first set. This was a picture outside the library, not a source.
- **The first set was itself a correction.** An earlier try at dusk had the right lightness, but its hills were brown-grey, its earth olive-brown and its glow ochre. The first set kept the lightness and took hue and strength of colour from the accepted trial scene: a mauve and rose sky, blue-violet hills, red-brown earth and an orange glow.
- **In the middle set the glow round the sun or moon is the lightest background** in both colourways. The great fall is darker.
- **The sun lost its shape.** It is a faint disc in both colourways, because an area as large as the disc counts in full. Its two entries also colour the flowers and a few blossoms in the grass, which are now orange at dusk and blue by moonlight. Round 4 removes the disc, and round 5 gives the flowers other entries. After that the two entries are free for something else.
- **The interface colours are unchanged,** so the present strip and the menu are still violet. The strip changes in round 2. The menu pages share `ui-panel`, so round 2 has to look at them too.
- **The piece of ground** is columns 448 to 959 of `terrain.diggable`. Its layers stay, most of the short marks are gone, and a few long beds are new: 35,404 of 262,144 pixels changed. The marks thin out towards both sides, so no seam shows. Round 3 does the same for the rest.

### How the new sources come about

`AGENTS.md` forbids regenerating a source from an old paint script. So:

1. Each task names the file and the areas that change, such as "the cliff in `background.distant`".
2. The work reads the current PNG, changes only those areas by command, and writes it back. `compare HEAD` lists what changed, and the report includes that list.
3. A person may have repainted a file in the meantime. That is why the work starts from the current file each time, also within a round.
4. The scripts of the trial are evidence. They are not copied into the repository, not run on a source, and none of their output is pasted in. They could not be used as they are: they have no ramps, another set of colours and only one view.
5. A new asset has no current file. It gets a new PNG and a record that states how it was made.

For ground and background the named areas add up to nearly the whole file. The rule still holds, because each area is changed from its current state and compared. The files of rounds 1 and 2 stay in the history.

### Ground

Broad layers, few stones, and a pale top row that the light seems to catch. `terrain.edge-grown` gets the light, `terrain.edge-cut` stays plainer, so a fresh hole still shows. The far rim, the mist, the back of hollows and the border of crates keep their rules. The limit of 0.075 for "Quiet ground" stays.

### Background

| Layer | Speed sideways, up and down | Shows |
|---|---|---|
| `background.backdrop` | 0.2, 0.2 | Sky, small glow, far hills, lake |
| `background.distant` | 0.45, 0.2 | Island tower, the low cliff with its houses, falls |
| `background.near` | 0.7, 0.5 | Dark bushes and reeds, with the openings that keep falls and pool free |

The files are 2,048 × 1,024 art pixels. The trial shows less than a quarter of that, so most of each layer is still to be designed. The windows of the tower and the cliff are dim, because bright ones drew the eye away from the walkers. The story writer checks what tower and cliff mean, and the game designer checks that nothing looks like ground, danger or an exit.

### Tree, props and water

The crown of the great tree becomes large clusters of leaves, lit from one side. The cottage, posts, ribbons, mug and work bag keep the rules of `lantern-falls-props`. Water becomes much darker and keeps its moving colours and its pale surface line, which must still reach 3:1.

### The crowd's back row

- Every second walker, by its number, belongs to the back row for its whole life. A walker so never changes its look because others come near.
- It is drawn first, so the front row covers it. While it walks or stands on something, it is drawn one cell higher. In the air, in water and at work it is drawn at its true place.
- It is darker by using the darker numbers that every walker set already has: light becomes main, main becomes shade, face and white become face shade. By calculation this gives 54 / 56, close to the 53 / 55 of the trial. It needs no palette entry.
- A walker under the pointer, one that has been chosen and one that carries out a skill are drawn in full light, at their true place and in front. The player must see who gets an order.
- The simulation does not know about rows. Clicking uses the true position.

**A limit:** the rule of 9:1 between light and outline guarantees that a walker stands out against any colour. The darker look reaches only about 5.6:1, so it does not have that guarantee. It is measured against the background instead, and the front row keeps the full rule.

**Risk:** a single Shiba of the back row far from others may look as if it hovers by one cell, or as if its darker coat means something. The round shows this case in motion. If the boss sees it so, the raise goes and only the order and the darker coat stay.

### Tool strip

One row is 76 art pixels high: skills as paper tags of 36 × 50 on strings, tools as wooden blocks of 36 × 42, time and menu as brass plates of 28 × 28, and the counts on one paper card of 164 × 54.

| Picture | Example | Today, 14 controls | Planned, 21 controls |
|---|---|---:|---:|
| 1,720 wide | 3440 × 1440 | 1 row, 48 high | 1 row, 76 high |
| 960 wide | 1920 × 1080 | 2 rows, 96 high | 1 row, 76 high |
| 860 wide | 1720 × 1440 | 3 rows, 144 high by calculation | 2 low rows, 96 high |
| 640 wide | 1280 × 400 | 3 rows, 144 high by calculation | 2 low rows, 96 high |

At 3440 × 1440 the strip takes 28 art pixels more of 720 than today. The low rows for narrow pictures use tags without their upper end, and are only calculated: 16 skills and tools need 635 of 640 art pixels. Task 2.3 proves it before anything is painted.

**With four skills now** the groups stand together, directly after the card. The wood that stays free is at the right end. **With ten skills** all controls end at 954 of 960.

| State | Look, also in grey |
|---|---|
| Idle | Hangs or sits flat |
| Pointer on it | A light border all round. The trial does not show this state |
| Selected | Raised and lighter, with a line under the icon |
| Unavailable, or none left | Darker ground, flat, without a string or a light edge. The icon keeps 3:1 against it, as the specification asks. The trial's icons are fainter than that |

**Clear all** is the last wooden block, with a wider space before it. After the first press it is raised like a selected tool, and the message says what a second press does. During the countdown it shows the seconds in place of its key. Its rules belong to `add-skills-and-supply`. Until that change adds it, there is no block for it and no gap.

**Messages** stand on a slip of paper directly above the strip, at the left, and only while there is one. "Running slow" has its own slip at the right end of the same line. A message of two full lines today needs about 490 art pixels in one line.

**Numbers.** The trial has the number of uses in the lower left corner and the key in the lower right. The approved rule "Numbers can be seen" in `add-skills-and-supply` puts the number in the lower right. The rule wins: the key moves to the lower left.

**Free places.** The trial shows bare wood beside four tags. "Rows of the tool strip" in `add-skills-and-supply` says "without empty places". The rule wins here too. A gap would look like something missing, and each level offers different skills.

**Contract.** `hud.slot` goes. `hud.tag`, `hud.block` and `hud.plate` come, with four states each, and `hud.counter` becomes the card. Icons of skills and tools grow from 9 × 9 to 13 × 13 cells. Icons are shared by all themes and become dark ink, so every later theme needs light grounds for them. Today `check` measures icons and lettering only against `ui-panel`, treats `ui-dark` as an outline, and wants the middle of a slot to be plain. It has to measure ink against the real ground of each kind and state instead, and allow quiet wood grain.

### Order of the rounds

| Round | What the boss sees afterwards |
|---|---|
| 1 Colours | The present drawings in the new colours, and one new piece of ground |
| 2 Strip | The whole wooden strip with today's controls, and a picture with all 21 |
| 3 Ground | New earth, edges, hollows and holes |
| 4 Background | Sky, tower, cliff, falls and bushes |
| 5 Things and crowd | Tree, props, water, crates, and the crowd in two rows |

Between rounds the game mixes old and new. So everything stays off `main` until round 5 is accepted, because a push there publishes a release. The catapult's final pictures join on the way.

### Views that each round shows

The practice level at 3440 × 1440 and 1920 × 1080, in both colourways, in colour and in grey, with 100 Shibas, and once with moving colours off. Round 4 adds three camera positions, because the layers shift against each other.

- **3440 × 1440:** the picture is 1,720 art pixels wide. Falls and openings of the near layer must fit there as well as at 960.
- **Reduced motion:** the picture stands still at the moment that the palette states. All limits hold there too. The strip never moves by itself.
- **Grey:** the limits are about lightness, so they are the grey picture in numbers.

### Drawing cost

| | Known | Not known |
|---|---|---|
| Development machine | A scrolled picture takes 0.52 ms at 3440 × 1440 and 0.48 ms for a view of 1280 × 720 (medians, 23 December 2026) | The cost of this change. Task 6.2 measures it |
| Smart Pro | With 100 walkers and no liquid, a picture takes 4.4 ms still and 5.9 ms scrolling at zoom 2, and 5.2 and 12.4 ms at zoom 1 (medians, `docs/builds.md`) | The third background layer, this change, and showing the picture |

The number of layers and their size stay, so their cost should hardly change. The back row looks up one more number for each of its pixels. The strip gets lower at 1280 × 720 with zoom 2, by calculation from 144 to 96 of 360 rows. This is reasoning, not a measurement. Nothing here makes liquid cheaper, which is the main cost on the device.

### A person who draws pixel art

An option, not a condition. Three pieces would gain most: the crown of the great tree, the cliff with its houses, and the icons that show a Shiba, such as Gather, Jump and Push. Ground, water and the strip gain little. A person would paint over the finished PNG files with the same palette, which the library already allows, and the record would name the origin and the licence. It costs money and goes outside this machine, so the boss decides.

## Relations to other changes

| Change | What it needs | When |
|---|---|---|
| `refine-lantern-falls-art` | Section 3 closed with a pointer to this change. Its `level-view` delta and "Tool icons" removed, because they would enter the specifications without being built. Section 4 done for rounds 1 and 2. Then archive | After approval, before round 2 |
| `add-skills-and-supply` | Task 2.4 waits for round 2 here in place of round 3 there. In "Controls stay in view" and "Rows of the tool strip" the scenarios that say "it has two rows" at 1920 × 1080 become "one row". The shared first row becomes a rule for pictures too narrow for one row. "Without empty places" stays | After approval. Archived after this change, because it replaces "Controls stay in view" again |
| `add-game-menu` | The scenario "Strip at 1920 × 1080" says "it has two rows" and becomes "one row". "Running slow" keeps one place: the slip at the right | Before round 2 |
| `rebuild-catapult` | Nothing in its text. Round 1 here is what it waits for | After round 1 |
| `add-gamepad-controls` | Its layout has to be compared with the new strip | Before it starts |

`AGENTS.md` needs the status of this change, round 3 as moved here, and the strip in step 3 of the build order as round 2 of this change. `docs/game-brief.md` needs the boss's answer to this plan and, after it, a note at decisions 69 and 72 that their pictures are replaced. The producer owns both files.

## Risks / Trade-offs

- **The picture becomes too dark on a poor screen.** The limits set differences, not a floor. Round 1 is also looked at with the screen's brightness low.
- **Darker water looks less dangerous.** The game designer checks round 5.
- **Rounds accepted before are painted again.** Their rules and checks stay, so what was learnt is kept.
- **Going back:** every round is a separate set of commits outside `main`. Until the last round is accepted, `main` has the present pictures.
