# Design

## Context

The trial scene is one still view of 960 × 540 art pixels, in both colourways, with 16 Shibas and a short animation of the crowd. It is painted outside the game. It has no exit, hatch, cottage, deadly gap or cut ground, and nobody has seen it scroll. It uses 128 colours in that one view and ignores the palette's budget. So it shows a direction. It does not prove that the game can look like this everywhere.

No architecture decision record was checked, because the gateway could not be reached. This plan adds no dependency, library or file format.

### Measured

Lightness is CIE L*, from 0 (black) to 100 (white), averaged over an area. "Today" is the game with the pictures of rounds 1 and 2. Values are for dusk / moonlight.

| What | Today | Trial |
|---|---:|---:|
| Shibas in front | 69 / 71 | 71 / 73 |
| Shibas in the back row | no such row | 53 / 55 |
| Picture behind the crowd | 78 / 75 | 20 / 12 |
| Walkable edge | 41 / 34 | 52 / 46 |
| Ground below it | 40 / 34 | 31 / 21 |
| Pool | 70 / 67 | 28 / 26 |
| Lightest background area of 32 × 32 art pixels | 98 / 100 | 61 / 38 |

For the trial's Shibas, pixels as dark as their outline were left out by a threshold. Over all walking frames without the outline, the front row has 69 / 71, which the limits below also allow.

Today the picture behind the crowd is lighter than the crowd, and the walkable edge is as light as the ground. The trial turns both round. One thing is still wrong in it: at dusk the glow at the right (61) is lighter than the back row (53) and the walkable edge (52).

The last row was measured in different ways: for today over the whole files of `background.backdrop` and `background.distant`, for the trial over the open part of its one view.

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

With the trial's edges this allows a background of at most 48 at dusk and 42 by moonlight. The glow at dusk has to lose about 13 steps. It can keep its orange: the limit is about light, not hue. The sun, the moon, falls and lit windows get no exception. An area of 32 × 32 averages a small lamp away, but not a wide glow.

These limits are proposals from one view. If a round shows that one cannot be met at some place, the work stops and the boss gets both pictures.

The check does not measure trees, props and crates against walkers, because nobody has measured them in the trial. They are judged in the grey picture.

### Colours come first, and stay in the ramps

- 210 of 216 allowed entries are in use. The ramps for sky, mountains, cliff, forest, leaves, bark, earth, stone, timber, iron and gold keep their numbers and get new colours.
- Paper has no ramp. It gets three entries at the end, 210 to 212, so 213 are used and 43 stay free. At least 40 must stay free. Wood uses `timber` and brass uses `gold`.
- No range is added, moved or given another speed.
- **It is not proven that the ramps are enough** for the painted sky and the cliff. Round 1 answers this before anything large is painted.

Dusk is the reference colourway, and its colours stand inside every PNG of the theme. So round 1 has to rewrite the palette in all of them. A new command of `tools/assets/pixels.mjs` does only that and fails if one pixel's number would differ.

Round 1 is judged on the game's current drawings in the new colours, together with one new piece of ground of 512 × 512 art pixels. After the boss's answer the colours are settled, and `rebuild-catapult` can paint its final pictures. A later change to a ramp that the catapult uses (`timber`, `iron`, `gold`, `stone`, `tension`) must be told to whoever carries that change.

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

- **The new ramps are not enough for the painted sky.** Round 1 finds out. Then the sky gets simpler, or entries of the clouds are given up, which would need the boss's word.
- **The picture becomes too dark on a poor screen.** The limits set differences, not a floor. Round 1 is also looked at with the screen's brightness low.
- **Darker water looks less dangerous.** The game designer checks round 5.
- **Rounds accepted before are painted again.** Their rules and checks stay, so what was learnt is kept.
- **Going back:** every round is a separate set of commits outside `main`. Until the last round is accepted, `main` has the present pictures.
