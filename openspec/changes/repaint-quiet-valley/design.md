# Design

## Context

**This design was changed on 29 December 2026** for the pictures that the boss chose (decisions 101 to 104 in `docs/game-brief.md`). "The chosen picture" below is scene A of Lantern Falls, "the pose sheet" is its sheet of 12 Shiba poses, and "the strip picture" shows the tool strip. They are concepts from an image generator, are kept outside the repository, and are not on the game's pixels or palette. The trial scene of 27 December 2026 came before them.

The trial scene is one still view of 960 × 540 art pixels, in both colourways, with 16 Shibas and a short animation of the crowd. It is painted outside the game. It has no exit, hatch, cottage, deadly gap or cut ground, and nobody has seen it scroll. It uses 128 colours in that one view and ignores the palette's budget. So it shows a direction. It does not prove that the game can look like this everywhere.

This plan adds no dependency, library or file format. The framework was searched on 29 December 2026 for rules on generated images and their licence. It has no Accepted decision on that. ADR 0111 (Proposed) is about marking generated content: see "Generated pictures".

### What stays valid

| Part of the plan of 27 December 2026 | Now |
|---|---|
| Palette: order, ranges, ramps, three paper entries, the vibrant colours | Stays |
| Low, broad cliff, island tower, three layers and their speeds, dark bushes | Stays. The chosen picture shows them |
| Calm ground in broad layers with few stones | Stays. The chosen picture shows it |
| Crowd in two rows | Stays, although the chosen picture shows one row |
| Strip: tags, blocks, plates, card, sizes, rows, messages, places of numbers and keys, no gaps | Stays |
| Rules of rounds 1 and 2 of `refine-lantern-falls-art`, way of working, order of rounds 1 to 5 | Stays |
| Background darker than play, glow darker and smaller, sun without a disc | **Goes.** The sky is a wide sunset, the sun and moon keep their shape |
| Dim windows in tower and cliff | **Changes.** They are lit, as in the chosen picture, but do not move and are never lighter than the exit |
| Look of a selected and an unavailable control | **Changes** after the strip picture |
| "The Shibas themselves" out of scope | **Changes.** They are round 6 |

### Fixes to the chosen pictures

| In the picture | In the game | Why |
|---|---|---|
| A Shiba is about 30 art pixels high, if the picture is read as a view of 540. It is roughly 30% larger than in the last trial scene | It stays 21 or 22 art pixels high with its ears, as today | The collision outline is 20 high, and "Art agrees with collision" allows 2 more. Larger Shibas would change play or hide each other |
| A pickaxe digs in the scene, a spade on the pose sheet | **A spade** | The tag for Dig on the strip picture has a spade, and so do the Shibas today. The strip picture has a pickaxe on the block of the tool Remove, so a pickaxe in a paw would mean the other thing |
| Shibas walk out of a door in the great tree | They come out of the hanging house | See "Conflicts" |
| Coloured icons, one with an orange Shiba | Dark ink | See "Conflicts" |
| Strokes beside poses that show noise or speed | Left out | In water, loose dots mean drowning, and a drop means tiring. Loose strokes in a crowd of 100 are noise |
| No cottage, no deadly gap, no far rim | All stay | The picture is one view, not the level |

### Conflicts

The rule stays in each case. The boss approved the plan with these answers (decision 107).

| Chosen picture | Accepted rule | Answer in this plan |
|---|---|---|
| The tree's door is the way in | `docs/story/lantern-falls.md`: the trail "enters through the little hanging house", and somebody small in the tree "has gone to bed". `portal.hatch` hangs above the ledge of the practice level | The hanging house stays (decision 109) |
| Icons in several colours | "Shared assets" and "Reserved palette numbers": icons use only shared numbers, and only walkers use the walker's colours | Ink, which the boss confirmed on 30 December 2026 (decision 113). The strip still has colour in its paper, wood and brass |
| The strip picture has no numbers, keys or word "Stopped" | "Numbers can be seen" in `add-skills-and-supply`, "Word for the lost count" | All three are added as planned |
| The walkers are only about 10 lighter than the grass edge: 74 and 64, measured by hand | "Order of lightness": walkers at least 15 lighter than the edge | The rule stays. In the vibrant palette the difference is 15.2 at dusk and 22.6 by moonlight, so the edge must not get lighter than today |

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

**Goals:** the look of the chosen picture, in which walkers can still be followed at every place of the level, also in front of the sun; a strip that holds all planned controls; every accepted rule about ground and background still met.

**Non-Goals:** more moving colours, a new theme, a different scale, or a change of level layout. Pixel art and colour cycling are settled.

## Decisions

### What stays clearest

The boss allowed a sky brighter than the Shibas (decision 104). The vibrant colours need the same for the pool, the falls and the lit cliff, which are lighter than the walkable edge as well. So the limit on the background goes for all of them. That it covers more than the sky is a reading of decisions 103 and 104 together, not the boss's words.

What then keeps a walker clear is not that it is lighter, but that it has a dark outline and a light rim. One of the two stands out against anything.

| Rule | Limit | Vibrant colours, dusk / moonlight | |
|---|---:|---:|---|
| Front row lighter than the walkable edge | 15 | 15.2 / 22.6 | Stays, passes |
| Walkable edge lighter than the ground below | 15 | 13.7 / 14.2, since round 3 19.2 / 19.2 | Stays, passes |
| Walkable edge lighter than any background area | 4 | -43.8 / -50.6 | **Goes** |
| Back row lighter than any background area | 5 | -43.2 / -43.1 | **Goes** |
| Front row: outline, body or rim against every colour behind it | 3:1 | 3.9:1 / 4.1:1 | Exists already, passes |
| Back row: outline, body, shade or face shade against every colour behind it | 3:1 | 3.3:1 / 3.4:1 | **New**, passes |

- The last row was calculated on 29 December 2026 from the palette entries and the set's colours, at rest. `check` repeats it at every position of every range, and gives 3.3:1 as the lowest value.
- **The back row depends on its face.** Without the shade of the face, 29 entries at dusk come only to between 2.4:1 and 3:1. So the face and belly of the redrawn Shibas must stay as large as they are now.
- **The digging pictures may show less face and belly,** 54 pixels instead of 75. This is the producer's decision, not the boss's. It relies on task 5.3, which draws a digging Shiba in full light and in front.
- **The missed rule is not weakened.** Round 3 met it with darker entries of the same ramp. Until then `check` only reported a miss as a notice. Since then a miss fails the check again.
- **Numbers do not prove that a crowd is easy to follow** in front of the sun. The boss judges that in grey in round 4.
- The limit of 15 between walkers and edge holds in Lantern Falls only. In the pictures of the other worlds the edge is lighter than the walkers: 88, 81 and 79 against about 74, measured by hand. There the dark outline does the work. The 15 between edge and ground hold in every world.

The check looks at areas of 32 × 32 art pixels that lie 16 apart. The walkable edge is flat ground with its grown edge, and the ground below it is measured from 6 to 24 cells down, before the first darker step. The lightest background area stays in the report as information.

The check does not measure trees, props and crates against walkers. They are judged in the grey picture.

### Colours come first, and stay in the ramps

- 213 of 216 allowed entries are in use, with paper. The ramps for sky, mountains, cliff, forest, leaves, bark, earth, stone, timber, iron and gold keep their numbers. They were to get new colours, but the boss kept the old ones.
- Paper has the entries 210 to 212. 43 stay free, and at least 40 must. Wood uses `timber` and brass uses `gold`.
- **The last three entries are kept for the red wheels of the catapult.** The palette has no red. After that it is full, and nothing else in this change may ask for a colour.
- No range is added, moved or given another speed.
- Whether the ramps are enough for the painted sky and the cliff was open. Round 1 answered it: they are.

Dusk is the reference colourway, and its colours stand inside every PNG of the theme. So round 1 has to rewrite the palette in all of them. A new command of `tools/assets/pixels.mjs` does only that and fails if one pixel's number would differ.

Round 1 is judged on the game's current drawings in the new colours, together with one new piece of ground of 512 × 512 art pixels. After the boss's answer the colours are settled, and `rebuild-catapult` can paint its final pictures. A later change to a ramp that the catapult uses (`timber`, `iron`, `gold`, `stone`, `tension`) must be told to whoever carries that change.

### Result of round 1

This section is history. Decisions 103 and 104 close what it leaves open.

**The boss did not accept the first colours.** The verdict of 27 December 2026 after playing: "new colors are too muted, wou should the middleground between the old and the new color sets". The direction stays. The middle set below was the answer to it.

**The boss did not accept the middle set either.** After comparing all three: "Let's keep the most vibrant one the muted versions don't look as good" (27 December 2026). So the colours of the game stay as they were before this change. Only the three entries for paper are new. Everything below about the two muted sets is history.

**The old colours against the limits,** from `check`:

| Difference | Limit | Dusk | Moonlight | |
|---|---:|---:|---:|---|
| Front row over walkable edge | 15 | 15.2 | 22.6 | Passes |
| Walkable edge over ground | 15 | 13.7 | 14.2 | Misses by 1.3 / 0.8 |
| Walkable edge over any background area | 4 | -43.8 | -50.6 | Misses by 47.8 / 54.6 |
| Back row over any background area | 5 | -43.2 | -43.1 | Misses by 48.2 / 48.1 |

The lightest area is the sun or the moon. The limits and the specification were unchanged then, so `check` failed, and so did the five tests of the asset tool that expect a library without a fault. Task 1.10 ended this on 29 December 2026: see "What stays clearest".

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
- **The sun lost its shape.** It is a faint disc in both colourways, because an area as large as the disc counts in full. Its two entries also colour the flowers and a few blossoms in the grass, which are now orange at dusk and blue by moonlight. That holds for the muted sets only. In the vibrant colours the disc shows, and it stays.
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

Broad, wavy layers, few stones, and a bright top row of grass. `terrain.edge-grown` gets the light, `terrain.edge-cut` stays plainer, so a fresh hole still shows: in the chosen picture a dug tunnel has a thin orange rim and no grass. The far rim, the mist, the back of hollows and the border of crates keep their rules. The limit of 0.075 for "Quiet ground" stays. The chosen picture has about 0.06, measured by hand on one area.

That rule also says that ground shows layers. The other three worlds have rock, cloth and roots, so this change limits the layers to Lantern Falls. The limit of 0.075 stays for all.

### Background

| Layer | Speed sideways, up and down | Shows |
|---|---|---|
| `background.backdrop` | 0.2, 0.2 | Wide sunset with the sun, or the moon, far hills, lake |
| `background.distant` | 0.45, 0.2 | Island tower with its great key, the low cliff with houses and rope bridges, one fall |
| `background.near` | 0.7, 0.5 | Dark bushes and reeds, with the openings that keep falls and pool free |

The files are 2,048 × 1,024 art pixels. The chosen picture shows less than a quarter of that, so most of each layer is still to be designed. The windows of the tower and the cliff are lit, but stay small and do not move, so that the exit remains the clearest moving light. The key on the tower fits the story, in which clockwork lights the valley. The story writer checks what tower, clock and cliff mean, and the game designer checks that nothing looks like ground, danger or an exit.

**Result of round 4** (30 December 2026):

- **The horizon is 58 art pixels higher** than before, so that lake and island can be seen at 1920 × 1080 too.
- **The sun and moon stand left of the island,** not beside the cliff as in the chosen picture. The layers shift against each other, and at the right end of the level the cliff would cover them there. In the middle of the level the tower passes in front of them.
- **One fall, not three.** It stands at the left end of the cliff, because further right the exit hides it at 1920 × 1080.
- **The game designer found two faults, and both are corrected.** The rock beside the cliff filled the gap over the pool like a stone to cross on. It is now an uneven crag without lit faces. The fall seemed to land on the path before the exit. Now most of it is a dull, still veil with few moving strands.
- **After the story writer's check** the clock is dull and never says four, which is the hour of the toymaker's own clock. The rope of the lamps touches neither island nor cliff, the stair leads to a house, and nobody is seen in a window.
- **The boss accepted it** on 30 December 2026, also in motion, with the sun beside the island, the clock at seven, the smoking chimney and the lamps for rowers (decisions 129 to 131). Whether the player ever learns who is awake in the tower stays open until the story is written (decision 132).
- **The island's reflection was repaired on 31 December 2026,** at the boss's request (decision 151). Its right side ended in a straight vertical edge, because seven rows stopped at the same column. Nine rows of it now end at different places between columns 969 and 999, three of them with a gap, like its lower part. 69 pixels of `background.distant` changed, all with a palette number that was there before, so dusk and moonlight share the repair. The left side had no such edge.
- **The cliff's reflection was repaired in the same way on 31 December 2026,** at the boss's request (decision 152). It ended in a straight vertical line left of the waterfall, at column 1202. Five rows of it now end at different places or have a gap. 35 pixels of `background.distant` changed, between columns 1190 and 1207, with a palette number that was there before, so dusk and moonlight share the repair.
- **Drawing time is unchanged.** Both sets of pictures were painted in turn, 1,200 times each, twice, on a busy machine. The median differs by at most 1.5%, at 3440 × 1440 and at 1280 × 720, still and scrolling. Task 7.2 measures the whole change.

### Tree, props and water

The crown of the great tree becomes large clusters of leaves, lit from one side. The cottage, posts, ribbons, mug and work bag keep the rules of `lantern-falls-props`. Water keeps its vibrant colours, its movement and its pale surface line, which must still reach 3:1.

The tree of the chosen picture is much thicker than today's. It stands behind walkers, and its roots must not look like steps or walls. If the wider trunk hides the ledge or the hatch in the practice level, the trunk gets thinner and the level stays.

**Result of round 5** (30 December 2026). The boss accepted it on the same day, with two rows and without the raise (decisions 133 to 135):

- **The trunk is about 95 art pixels wide instead of about 65,** wider at its foot. It hides neither the hatch nor the ledge. The door is dark and closed, and the round window is dim, so neither is taken for the exit. The fungi are gone, because they looked like steps.
- **The low branch carries three small clusters of leaves with sky between them.** A single wide one looked like a platform.
- **Some pieces stand elsewhere in the practice level,** a few cells away where they hung over a slope, and further where the wider trunk needed the place: signpost, one lantern post, one fern and the second tree, whose door would have stood beside the exit. All scenery there now stands behind the walkers. No collision changed.
- **Water** has long flat bands of light instead of many short strokes. Colours, ranges and the surface line are the same. The light of the exit is the same picture as before, inside a new arch and hedge.
- **Swimming walkers of the back row stay in it,** at their true place. Swim is learnt and kept, so it does not count as carrying out a skill here.
- **The game designer found seven faults, and all are corrected:** white warnings in the back row, a door in the colour of the Shibas, reeds in front of walkers, leaves like platforms, bushes like humps at the foot of the tree, pieces over slopes, and the straight sides of the exit's hedge.
- **The raise is gone.** The back row was drawn one cell higher at first. A single Shiba of it on open grass showed a gap under its feet, and the boss wants it on the grass (decision 135).
- **What this costs in a dense crowd:** by calculation from the walking pictures, with walkers 3.5 cells apart, 4% of a head of the back row can be seen instead of 17%. Its face is hidden either way. At 7 cells it is 55% instead of 61%. The front row shows as much as before: 73% of a head and 64% of a face at 3.5 cells. So the scenario "Dense crowd" now asks for the front row's heads and faces, and only for a darker look of what shows behind them.
- **An independent review of the code** led to one more step in the order: the walker under the pointer or chosen is drawn last, in front of those at work too. Two tests were added.
- **No conflict with `asset-presentation` any more:** "Change of walker state" allows the drawn outline to move by the simulated change plus 1 art pixel when a walker becomes a physics body or back. The raise moved it by 2. Without it both rows are drawn at their true place, so that specification stays as it is.
- **Drawing time:** three runs each, with 58 walkers in the level, on a busy machine. The median is 0.40 to 0.45 ms before and 0.41 to 0.47 ms after with a still camera, and 0.85 to 0.98 ms before and 1.04 to 1.16 ms after while scrolling. Task 7.2 measures the whole change.

**Rounds 5 and 6 joined** (30 December 2026):

- **A bobbing walker keeps its row, coat and place.** The picture treats a body as afloat while water reaches it. This changes only which picture of a body is drawn. The front row of walkers at work needs one that digs, builds or blocks, so it cannot contradict this. A test covers a bobbing walker of the back row.
- **The picture of drowning waits for 40 ticks under liquid without a break** (decision 142). A walker that bobs goes under for 5 ticks at the median and for 36 at most, and the picture flashed each time. Until then it keeps the picture of floating, swimming or tiring, and never tumbles. The simulation still counts to 300 from the first tick, so about 4.3 seconds of warning remain. This changes the scenario "Walker under liquid".
- **White stays white with the new Shibas too:** all loose bubbles and drops of floating, tired, drowning and swimming use it. They were compared in both rows and both lights.
- **How often a walker in the water still tumbles in the picture:** 22 of 17,071 ticks in `trial-swim`, in 5 short leaps after a fall, in which fewer than 3 particles are near the body. Without the rule it was 1,668 ticks and 185 changes. Counted from the first tick afloat, in both recordings and 12 runs with one walker each. Neither recording has such a leap.
- **The search for water uses the grid** that the simulation already sorts in each tick for its rules about walkers. With 100 floating walkers and 4,965 particles, a picture takes about 0.46 ms instead of 0.77 ms (medians), and 200 pictures were the same. The simulation got a question that only reads, and no rule uses it. In a tick in which a new plank pushes particles aside, the answer can be from just before that.
- **First measurement for task 7.2, against `main`:** painting alone, in the practice level, with 58 walkers. With a still camera the median grows from 0.20 to 0.24 ms, and while scrolling from about 0.52 to 0.62 ms, at 3440 × 1440 and at 1280 × 720. That is about 20%, more than the 10% of the task, and at most 0.1 ms. With a still camera nearly all of it came with the higher tool strip. While scrolling, strip, background and round 5 have about equal parts. `frame_times.rs --hidden` shows no clear difference: with a full level the simulation takes nearly all of its time. The numbers for the finished change are below.

**Drawing time of the finished change against `main`** (task 7.2, 30 December 2026, development machine). Painting alone, medians of four runs of 200 pictures each, both builds in turn, the liquid found again for every picture:

| Scene | View | Camera | `main` | This change | |
|---|---|---|---:|---:|---:|
| Practice level, 58 walkers, 905 particles | 3440 × 1440 | Still | 0.46 ms | 0.52 ms | +13% |
| | | Scrolling | 0.81 ms | 0.92 ms | +13% |
| | 1280 × 720 | Still | 0.46 ms | 0.51 ms | +13% |
| | | Scrolling | 0.77 ms | 0.88 ms | +14% |
| With 3,905 particles, 8 to 58 walkers | Both | Both | 3.2 to 3.6 ms | 3.0 to 3.4 ms | 1 to 6% less |

- **The limit of 10% is missed in the practice level,** by at most 0.11 ms for a picture. The boss accepted this on 30 December 2026 (decision 147), so it is no longer open. A picture has 16.7 ms at 60 Hz. The cause is the one of the first measurement: the higher tool strip, and while scrolling also the new background and the pieces of round 5.
- **With much liquid nothing is lost,** because finding its pixels takes most of the time, and that work has hardly changed.
- **`frame_times.rs --hidden` shows no clear difference:** with 41 walkers and 4,936 particles the game's work for a frame has a median of 10.2 to 10.6 ms on `main` and 10.3 to 10.6 ms with this change, in runs taken in turn. It draws at 3440 × 1440 only. The machine was shared: single runs beside other builds were slower and are left out, up to 19.3 ms with this change and 11.3 ms on `main`.

### The crowd's back row

- Every second walker, by its number, belongs to the back row for its whole life. A walker so never changes its look because others come near.
- It is drawn first, so the front row covers it. Like every walker, it is always drawn at its true place (decision 135).
- It is darker by using the darker numbers that every walker set already has: light becomes main, main becomes shade, face becomes face shade. White stays, because the bubbles of a drowning walker and the drops of a tired one are white: a warning must not depend on a walker's number (corrected in round 5, before that white became face shade too). By calculation this gives 54 / 56, close to the 53 / 55 of the trial. It needs no palette entry.
- A walker under the pointer, one that has been chosen and one that carries out a skill are drawn in full light, at their true place and in front. The player must see who gets an order.
- The simulation does not know about rows. Clicking uses the true position.

**A limit:** the rule of 9:1 between light and outline guarantees that a walker stands out against any colour. The darker look reaches only about 5.6:1, so it does not have that guarantee. It is measured against the background instead, and the front row keeps the full rule.

**Risk:** a single Shiba of the back row far from others may look as if its darker coat means something. The boss saw this case and wants to keep the coat (decision 135).

### The Shibas

The pose sheet gives the look: a large head, a short body, bright orange, a teal scarf, a gold key. It has 12 poses. The game has 16 states with 66 frames.

| On the sheet | State |
|---|---|
| Stand, walk, dig, bridge, block, swim, tired, climb, tumble | The state of the same name, `walker.thrown` for the tumble |
| Waving | `walker.rescued` |
| Asleep | The end of `walker.impact` |
| Startled, running | None as it is. It can guide `walker.fall`, without the cry |
| Nothing | `walker.recover`, `walker.float`, `walker.drown`, `walker.lost-in-water` are drawn from the rules in `docs/story/shiba.md` |

- **Drawn at real size from the start.** Nothing is scaled down from the sheet. At 22 art pixels a face has room for an eye, a muzzle and little else, so each pose has to work as an outline.
- **On two legs,** except where a state lies, gets up, falls, floats or swims.
- The drawing area, pivot, frame counts, timing and outline of the contract do not change, so nothing changes in play.
- The scarf is the collar of the story, which the ribbons match. The story writer confirms that "collar" may stay in the texts.
- Light comes from above only, the rim stays at 9:1 against the outline, and any two states keep 15% difference in outline.
- The set's own colours may move towards the orange of the sheet. They are not colours of Lantern Falls. All limits are then measured again.
- **Why a round of its own, after the strip:** `add-skills-and-supply` still has to draw Soft landing, Tunnel, Jump, Gather and Push for the Shibas. Drawn before this round they would be drawn twice. The numbers of rounds 2 to 5 stay, because other changes name them.

**Model sheet** (30 December 2026). The boss recognised most states in motion, but found fault with the proportions of five (decision 141). These numbers are measured from `walker.walk` and `walker.stand`, in art pixels with the outline:

| Part | In `walker.walk` and `walker.stand` | Limit for every other pose |
|---|---|---|
| Head from the side | 16 wide with the nose, 12 high with the ears | The same. Ears may hang, or stand 2 to 3 higher in a fall |
| Head from the front, from `walker.block` | 16 wide, 13 high | The same. With hanging ears or full cheeks up to 20 wide |
| Trunk from the side | 10 or 11 wide, 9 from the neck to its lower end | Up to 11 long when it lies or stretches |
| Trunk from the front, from `walker.block` | 14 wide, 8 high | The same |
| Hind leg | At most 10 from the hip to the tip of the foot, 3 or 4 of them below the trunk. 5 thick | At most 12 from the hip |
| Front leg | 5 long where it hangs at the side. 4 or 5 thick | At most 12 from the shoulder to the tip of the paw |
| Paw or foot | 5 or 6 wide, 3 to 5 high | The same |
| Tail | 8 wide, 7 high | The same |
| Scarf | A band 2 or 3 high at the neck, its end 7 to 9 long behind it | Its end may be up to 14 long when wind or water pulls it |
| Key | 9 wide and 8 high, 3 wide when seen from its edge | The same, also turned by a quarter |

- **Where the limits come from.** At most 2 more than the longest leg of `walker.walk`, the same head, and a body at most a quarter longer: the producer's proposal, and the pictures of `walker.walk` agree with it. The longest leg there is 10, so the limit is 12.
- **Kept as they are, because the boss accepted them:** `walker.stand`, `walker.dig`, `walker.bridge` and `walker.block`. The arms of `walker.block` reach 10 beyond its trunk, more than the sheet would allow. `walker.impact` was not part of this round, and its lying body is longer than the sheet allows. `walker.lost-in-water` was drawn again afterwards, as the boss chose (decision 145): the paddling stops, the eyes close, the paws fold against the chest and it sinks slowly.
- **No check measures this.** In a finished picture a leg cannot be told from the trunk by its colour, so a check would guess. The limits are kept where the poses are laid out, and judged with all states beside `walker.walk` at the same scale.
- **In the water** a Shiba that floats or tires shows its whole body. What lies under the surface has the darker numbers of the set, and broken white lines show the ripples. Afloat it has raised ears, open eyes and quick paws. Tired it lies lower, with hanging ears, heavy lids and slow paws, and its head dips with full cheeks.
- **Why getting up could not be read:** 3 frames in 42 ticks, which is 0.7 seconds, straight after a tumble and before a walk, and its first frame looked like sleep. Now it has stars above its head, stands on all fours, then on two legs. The contract has not changed. Five frames in about 70 ticks would show more, but the simulation sets the 42 ticks, so that is a change of the rules.

### Generated pictures

The boss decided on 29 December 2026: "As a guide only: every picture is drawn again for the game" (decision 108).

- An agent or a person draws each asset new on the game's pixels. No generated picture is reduced, traced or cleaned up into one.
- The record of an asset says `origin = "original"`, and its method says that a generated picture was the guide. "Permitted origins" and the MIT licence hold as for the art before.
- ADR 0111 (Proposed, so not a default) would ask for a mark on generated media. None is used in the game.

Each picture is also compared with "Permitted origins" before it serves as a guide, because nobody knows what the generator took it from.

### Tool strip

One row is 76 art pixels high: skills as paper tags of 36 × 50 on strings, tools as wooden blocks of 36 × 42, time and menu as brass plates of 28 × 28, and the counts on one paper card of 164 × 54.

| Picture | Example | Today, 14 controls | Planned, 21 controls |
|---|---|---:|---:|
| 1,720 wide | 3440 × 1440 | 1 row, 48 high | 1 row, 76 high |
| 960 wide | 1920 × 1080 | 2 rows, 96 high | 1 row, 76 high |
| 860 wide | 1720 × 1440 | 3 rows, 144 high by calculation | 2 low rows, 96 high |
| 640 wide | 1280 × 720 at two screen pixels for each art pixel, as on the Smart Pro | 3 rows, 144 high by calculation | 2 low rows, 96 high |

At 3440 × 1440 the strip takes 28 art pixels more of 720 than today. The low rows for narrow pictures use tags without their upper end. 16 skills and tools end at 625 of 640 art pixels. Time and the menu stand beside the card in the first row there. A window of 1280 × 400 shows one screen pixel for each art pixel, so its picture is 1,280 wide and has one high row. An earlier version of this table named it as the example for 640.

**The zoom does not change.** The higher strip leaves a view that would fit the level at half the zoom in a window of 1920 × 1080, and everything would become half as large. So the zoom is chosen as if the strip were still 48 high.

**With four skills now** the groups stand together, directly after the card. The wood that stays free is at the right end. **With ten skills** all controls end at 955 of 960.

| State | Look, also in grey |
|---|---|
| Idle | Hangs or sits flat |
| Pointer on it | A light border all round |
| Selected | Raised, with a small lit lamp on top |
| Unavailable, or none left | Darker ground with a bar across it from corner to corner. The icon keeps 3:1 against its ground, as the specification asks. In the strip picture it is fainter than that |

These follow the strip picture. Its mint green for border and lamp is not among the interface colours, whose accent is amber and would vanish on brass. The teal of the `ribbon` entry does it without a new colour. The lamp never moves or blinks. The bar must leave the number readable.

**Clear all** is the last wooden block, with a wider space before it. After the first press it is raised like a selected tool, and the message says what a second press does. During the countdown it shows the seconds in place of its key. Its rules belong to `add-skills-and-supply`. Until that change adds it, there is no block for it and no gap.

**Messages** stand on a slip of paper directly above the strip, at the left, and only while there is one. "Running slow" has its own slip at the right end of the same line. A message of two full lines today needs about 490 art pixels in one line. "F1 shows all keys." stands there only for the first 10 seconds of a level. With no end it would keep a slip over the level for ever.

**Numbers.** The trial has the number of uses in the lower left corner and the key in the lower right. The approved rule "Numbers can be seen" in `add-skills-and-supply` puts the number in the lower right. The rule wins: the key moves to the lower left. On the wooden blocks both stand on a small piece of paper, because ink on an unavailable block has less than 4.5:1. Plates show no key: they have no room for "Space" and "Esc". The message names it while the pointer is on them, as before.

**Free places.** The trial shows bare wood beside four tags. "Rows of the tool strip" in `add-skills-and-supply` says "without empty places". The rule wins here too. A gap would look like something missing, and each level offers different skills.

**Contract.** `hud.slot` goes. `hud.tag`, `hud.block` and `hud.plate` come, with four states each, and `hud.counter` becomes the card. Icons of skills and tools grow from 9 × 9 to 13 × 13 cells. Icons are shared by all themes and become dark ink, so every later theme needs light grounds for them. Before round 2, `check` measured icons and lettering only against `ui-panel`, treated `ui-dark` as an outline, and wanted the middle of a slot to be plain. Since round 2 it measures ink against the real ground of each kind and state instead, and allows quiet wood grain.

### Order of the rounds

| Round | What the boss sees afterwards |
|---|---|
| 1 Colours | Done |
| 2 Strip | The whole wooden strip with today's controls, and a picture with all 21 |
| 3 Ground | New earth, edges, hollows and holes |
| 4 Background | Sky, tower, cliff, falls and bushes |
| 5 Things and crowd | Tree, props, water, crates, and the crowd in two rows |
| 6 Shibas | All 16 states. It starts after round 2, may run beside rounds 3 and 4, and is accepted before round 5, which shows the crowd |

Between rounds the game mixes old and new. So everything stays off `main` until rounds 5 and 6 are accepted, because a push there publishes a release. The catapult's final pictures join on the way.

### Views that each round shows

The practice level at 3440 × 1440 and 1920 × 1080, in both colourways, in colour and in grey, with 100 Shibas, and once with moving colours off. Round 4 adds three camera positions, because the layers shift against each other.

- **3440 × 1440:** the picture is 1,720 art pixels wide. Falls and openings of the near layer must fit there as well as at 960.
- **Reduced motion:** the picture stands still at the moment that the palette states. All limits hold there too. The strip never moves by itself.
- **Grey:** once with the crowd in front of the sun and once in front of the moon.

### Drawing cost

| | Known | Not known |
|---|---|---|
| Development machine | A scrolled picture takes 0.52 ms at 3440 × 1440 and 0.48 ms for a view of 1280 × 720 (medians, 23 December 2026) | The cost of this change. Task 7.2 measures it |
| Smart Pro | With 100 walkers and no liquid, a picture takes 4.4 ms still and 5.9 ms scrolling at zoom 2, and 5.2 and 12.4 ms at zoom 1 (medians, `docs/builds.md`) | The third background layer, this change, and showing the picture |

The number of layers and their size stay, so their cost should hardly change. The back row looks up one more number for each of its pixels. The strip gets lower at 1280 × 720 with zoom 2, by calculation from 144 to 96 of 360 rows. This is reasoning, not a measurement. Nothing here makes liquid cheaper, which is the main cost on the device.

### A person who draws pixel art

**Settled:** the boss decided on 30 December 2026 not to look for one (decision 120). What follows was the question.

An option, not a condition. Three pieces would gain most: the crown of the great tree, the cliff with its houses, and the icons that show a Shiba, such as Gather, Jump and Push. Ground, water and the strip gain little. A person would paint over the finished PNG files with the same palette, which the library already allows, and the record would name the origin and the licence. It costs money and goes outside this machine, so the boss decides.

## Relations to other changes

| Change | What it needs | When |
|---|---|---|
| `refine-lantern-falls-art`, `add-skills-and-supply`, `add-gamepad-controls` | What the plan of 27 December 2026 asked of them. This branch took in `main` on 29 December 2026, and with it the text of the first two. `add-gamepad-controls` now asks for a comparison of its layout with the new strip before it starts. **Open:** section 4 of `refine-lantern-falls-art` | Before it is archived |
| `add-game-menu` | The scenario "Strip at 1920 × 1080" says "it has two rows" and becomes "one row". "Running slow" keeps one place: the slip at the right. **Adopted**, with `main` | With task 2.1 |
| `add-skills-and-supply` | Its new Shiba states follow round 6. Its icon for Dig is a spade. **Adopted** on 29 December 2026 | Before its section 3 |
| `rebuild-catapult` | The list below. **Adopted** on 29 December 2026, on its own branch | Before its final pictures |
| `add-necromancer-mode` | The list below. **Adopted** on 29 December 2026 | Before its task 1.1 |

### Text that `rebuild-catapult` needs

**Adopted on 29 December 2026**, all seven points, in its `design.md` and `tasks.md` on its own branch.

The change is on its own branch and is not edited here. Look A is decided (decision 105). Its motion and rules do not change.

1. **"Pictures" in its `design.md`:** look A in place of sketch D-c: four red wheels with pale petals and a brass hub, a shallow carved wooden bowl, four lanterns on the sloping rear strut, the teal ribbon below them, a brass lever as the latch, and a winding key at the back.
2. **One crossbar only.** The picture of the throw shows a second one at the top of the arm. It must not exist. The specification there already says where the one crossbar is: it touches the raised arm at most 18 cells from the hinge.
3. **The place of that crossbar.** In the picture it stands about 23 cells from the hinge, measured by hand, and the arm does not touch it. It has to be drawn lower and nearer to the hinge.
4. **The outer lip** is 8 cells high in the outline. The bowl in the picture is shallower, so the lip follows the outline.
5. **Red.** The palette of Lantern Falls has no red and room for exactly three more entries. The wheels get those three and use `timber` for their shadow.
6. **The winding key** at the back is new and does not collide. It must not look like the key of a stopped Shiba in the necromancer mode.
7. **The gear must show nine steps** of winding. The picture shows three states.

### Text that `add-necromancer-mode` needs

**Adopted on 29 December 2026**, all seven points, under "Pictures" in its `design.md` and in its tasks 1.1, 1.2 and 4.1. Point 2 stays a proposal there. About point 6: by its approved rules a key sinks through air and water until something carries it, and stands in the ground from then on.

Its rules are approved and stay. Only what its pictures say changes. The boss still judges the pictures and their tone in its task 1.2.

1. **"Pictures" in its `design.md`:** an echo walks on two legs, as Shibas do. The concept shows four legs. The story calls it "the walk without the Shiba", so it is the same walk.
2. **How an echo then differs.** The same text asks for "a different outline, not only different colours". With two legs the easy difference is gone. Proposal: an echo is an open line without a filled body, has no scarf, and trails two threads of light. The pixel artist proves it in the picture of 20 echoes among 80 Shibas.
3. **The line needs a dark edge.** A pale line alone cannot reach 3:1 against the moon or its light on the water.
4. **A wall stands on ground.** The concept shows an echo and its wall of light in the air over the pit. "Wall" in its specification already says "on the ground". The picture shows it on the bank and once on the floor of the pool.
5. **The wall is the echo itself.** The concept draws a net of light from the echo to the far bank. No walker is stopped there, so nothing may be drawn that looks like a longer obstacle.
6. **Keys of light** stand in the ground, as its design says. In the concept some float.
7. **Its strip** uses the paper tags and the wooden board: tags for Wake, Crumble and Stay, a control for the side, and the meter. No concept shows them.

## Risks / Trade-offs

- **The picture is loud.** A bright sky pulls the eye from the walkers, and the old limit that prevented it is gone. Round 4 is judged with 100 Shibas in front of the sun.
- **The real picture may disappoint.** The concept is smoother and has more colours than 216 entries and 22 pixels for a Shiba allow. Each round shows the real thing early.
- **The Shibas lose charm at real size.** Then the head gets larger within the outline, not the Shiba.
- **Rounds accepted before are painted again.** Their rules and checks stay, so what was learnt is kept.
- **Going back:** every round is a separate set of commits outside `main`. Until the last round is accepted, `main` has the present pictures.
- **The size of the work grows** by 66 frames for the Shibas.
- **The final Shibas are not judged in a large crowd or by moonlight.** The boss accepted them knowing this (decision 146). Watch in the first real levels whether single Shibas and their states can still be told apart there.
