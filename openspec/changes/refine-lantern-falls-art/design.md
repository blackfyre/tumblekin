# Design

## Context

Judged on 23 December 2026 from pictures that `crates/game/examples/pictures.rs` drew on that day. Their names are used below. They are not in the repository, and task 1.1 draws them again. Places are in art pixels from the left top corner of the picture. A picture is 1720 × 720 art pixels for a 3440 × 1440 screen, and 960 × 540 for 1920 × 1080 (names with `-at-1080`). One cell is 2 art pixels.

Looked at: 01 and 02 at dusk in both sizes, 08 and 10 at dusk, a part of 04, 08 by moonlight, 02 in grey, and the strip of 01 in grey. Not looked at: 03, 05 to 07, 09, and 11 to 13. The game in motion was not judged.

## Weaknesses, in order of their effect on the boss

The order is the artist's judgement. The boss named only the landscape first and the strip second.

### Landscape

| # | Weakness | Where it shows |
|---|---|---|
| 1 | **The earth is loud and all the same.** One pattern of short diagonal streaks fills everything below the grass, about half of the view when it is scrolled down. It has no layers and no place for the eye to rest. A strip of it shifted by 512 px, its repeat, still agrees with itself (correlation 0.64 for (0–600, 510–650) of the grey picture), because the few stones and roots hide little. Further down it only gets darker until it is a dull, nearly black field | `08-limit-dusk`, (0–1140, 350–670). `04-released-dusk`, (560–1140, 400–640) |
| 2 | **The hollow below the ledge looks like a hole in the picture.** The background shows through it: a green house with three lit windows stands inside the ground. The grass on its sides has the colours of the forest behind, so its shape is lost. A root of the great tree hangs over its right edge | `01-start-dusk`, (355–445, 465–550), house at (370–410, 490–540), root at (405–450, 455–478) |
| 3 | **The background pushes forward.** The cliff has the strongest contrast of light and dark in the picture and the same orange as the earth. Its soft, blurred streaks do not match the crisp pixels of everything else. The falls are the brightest moving thing, right beside the play area. The dark forest has the values of the leaves and grass in front, so cottage, tree and forest merge | `08-limit-dusk`, (1380–1720, 100–320). `02-walkers-dusk-grey`, (0–640, 300–470) |
| 4 | **The gap before the exit looks unfinished.** Below the falls the background is a flat dark area with a few dotted bands. The player sees no depth and no danger, although this drop is deadly. The moss on its sides comes in loose patches | `01-start-dusk` and `08-limit-moonlight`, (1617–1665, 460–670) |
| 5 | **Masonry looks pasted on.** The wall beside the pool is a rectangle with straight borders, without mortar, shadow or earth that overlaps it. The kerbs at the left border show only as a cut strip | `01-start-dusk`, (1264–1312, 505–672) and (0–12, 210–310) |
| 6 | **Water at the start has a dotted frame.** White dashes run round the pool, and the lake shows between water and bank. Both are gone in `02-walkers-dusk`, after the water has settled | `01-start-dusk`, (1155–1250, 545–670) |
| 7 | **An empty stretch.** Between the lantern post and the catapult stand only two boulders on 340 px of level ground. This is where the crowd waits, so it must stay calm, but it needs not be bare | `01-start-dusk`, (580–915, 440–485) |

### Tool strip

| # | Weakness | Where it shows |
|---|---|---|
| 8 | **Icons that do not say what they do.** The dustbin of Remove means "delete", not "take away ground". The cross in a box of Crate means "close". Fire is a few crossed lines. Start again looks like the letter C | `01-start-dusk`, x = 582, 498, 624 and 810, y = 699 |
| 9 | **All buttons look alike.** Every ring is the same bright gold, so the selected one differs only by a second ring and a small notch. Skills, tools, time and replays differ only by a gap of 18 px | `01-start-dusk` and its grey version, (295–930, 680–720) |
| 10 | **No room at 1920 × 1080.** The buttons end at 933 of 960 px, so one more tool starts a third row. The strip already takes 96 of 540 px, and the row of the message is mostly empty | `01-start-at-1080-dusk`, (0–960, 444–540) |

Good, and to be kept: the sky, the mountains, the cottage, the tree's bark, the roots under the ledge, the grass along the top, settled water, and the colours of both times of day.

## Goals / Non-Goals

**Goals:** a landscape that the boss accepts; walkers that stand out at least as well as today; a strip in which each button is recognised; room for tools that come later.

**Non-Goals:** a new look for the theme, new palette entries, more moving colours, and icons for undecided skills.

## Decisions

### Rounds

Landscape comes before the strip, because the boss noticed it most. Round 1 is the ground alone, since it is the largest surface and decides how strong the background may be in round 2. If the boss asks for changes, the same round is repeated with only the named points. The next round does not start before the boss has accepted the last one or has said to go on.

Each round shows the same views before and after: the practice level at dusk and by moonlight, in colour and in grey, at 3440 × 1440 and 1920 × 1080, with a crowd of 100, and once with cycling off.

### Sources are edited, never made again

Every change starts from the current PNG and touches only the area that the task names, through `read` and `write` of `tools/assets/pixels.mjs`. `compare HEAD` then lists what changed. No old paint script is used.

No palette entry is added and no reference colour changes. 210 of 216 allowed entries are in use, and a changed reference colour would rewrite every PNG of the theme. The existing ramps are enough: `earth` has 7 steps, `stone` 6 and `cliff` 7.

### Round 1: ground

- **Earth.** Wide, slightly bent layers replace the streaks as the main shape. The streaks stay as a fine grain between two neighbouring steps of the ramp. The lightest and darkest step are kept for stones, roots and the lip under the grass. The layers live in `terrain.diggable`, the stones, roots and finds in `terrain.detail`, so the rule for repeats still holds. Stones stand in groups instead of an even scatter.
- **How quiet.** In grey, the spread of brightness (standard deviation, where 1 is white) at (640–1060, 510–650) of `01-start-dusk` was 0.104 before round 1. The limit is 0.075. `check` measures the pattern with its detail at every place of a level, without the shading by depth: 0.073 at dusk and 0.069 by moonlight. The same place of the picture then has 0.082 at dusk and 0.071 by moonlight, because the shading by depth crosses it.
- **First a sample.** One area of 512 × 512 px is painted and shown in the level before the rest, because a wrong direction is cheapest to turn there.
- **Back of hollows.** Ground that is dug away already shows a dark wall behind it. A hollow that belongs to the level shows the background instead. The drawing rule gets a second case: an air cell of the start with ground on both sides in its row, close enough together, shows the same dark wall. The distance is a value of the theme. The first value is 64 cells: the hollow is about 48 wide, the gap about 28 and the pool about 54. The rule uses only the grid of the start, so it is worked out once, and `crates/sim` does not change. A painted piece of scenery behind the hollow was rejected, because every later level would need its own.
- The wall also ends the view through the pool to the lake above the water line. If the boss misses the lake there, a smaller distance or a rule for whole hollows brings it back.
- **Shading by depth.** The wall of a hollow does not count as open air when depth is measured. Without this the ground beside the hollow, the pool and the gap stayed light down to the bottom, in patches. The wall is 3 steps darker than ground at the same depth, instead of 4 steps everywhere, because the calmer pattern left it plain black. This also holds for dug ground. Masonry darkens by at most 1 step, so that its stones can still be told apart at the foot of the pool's wall.
- **Far rim.** The wall ends in an uneven edge, at most 2 cells above the lower rim, with the grass of the near side 3 steps darker and without flowers. Its blades reach a little higher. A straight edge made the hollow look like a filled box. Where digging opens the surface, the same rim shows.
- **Dips.** A hollow of fewer than 8 rows of cells is only a dip in the surface and shows no wall, because it was a dark strip behind the grass.
- The far rim and the rule for dips came after the first version of "Back of a hollow". The boss accepted the picture on 23 December 2026, and the requirement now states both.
- **A deadly hole.** The boss chose this look on 23 December 2026: no grass on the far edge, and faint, still mist at the bottom, only where a fall is deadly. The first version showed it only in holes without a floor, which left out the gap of the practice level. That was narrower than the answer of the boss.
  - *Rule.* In each row the drawing looks at the air between two sides that are at most as far apart as the theme's distance for hollows. If a side is a surface, it measures the fall straight down beside it, as the simulation lets a walker fall. More than `SURVIVABLE_FALL` of `crates/sim`, about 136 cells, or no floor at all, makes the hole deadly. The constant is derived there from the hardest impact that a walker survives, so there is no second number.
  - *Play.* The rule reads the ground as it is, so the game asks again after each change and repaints the columns that differ. A shaft gets the look when it becomes too deep. A bridge that covers every column takes it away. Liquid that covers the floor takes only the mist away, because shallow water does not soften a fall.
  - *Limits.* Crates, walkers and the depth of liquid do not count, although they can soften a fall. A drop that is open to one side, such as the ledge, is no hole and keeps its grass. In a hole wider than the theme's distance, mist lies only where there is no floor. The previews of the asset tool do not know the simulation, so they show the look only in holes without a floor.
  - *Colours.* The mist uses two steps of the `stone` ramp, over 44 rows of cells, and thins out in wisps. The role `mist` was not used, because it cycles and belongs to the falls. `liquid` and `lake` were rejected because they mean water. Walkers are drawn later, so the mist hides none.
- **Wooden crates.** The outer ring of the wooden crate moves two steps up its ramp, from the darkest entry of `timber` to the third. Against the dark wall this gives 2.5:1 by moonlight and 2.6:1 at dusk, instead of 1.04:1. One step would give 1.45:1 and 1.5:1, too little to follow the outline. The shape stays, and the stone crate stays as it was.
- **Edges.** Moss on the sides becomes longer runs with bare earth between them. The cut edge stays without grass.
- **Masonry.** `terrain.edge-solid` only draws edges to air. The border between masonry and earth is therefore softened in the pattern itself: darker joints and moss, and no light line at the border. If that is not enough, a drawing rule for this border is a new question for the boss, not a silent addition.
- **Tree.** Its place in the dressing moves right until no root hangs over the hollow. Signpost and lantern post keep clear of its door.
- **Water at the start.** Two causes were found. The dashes came from the drawing: the drops start in even rows, and each small gap between two of them got a surface line of its own. Gaps of one cell between drops now count as water, and dents of one pixel in the surface are filled. The strip between water and bank comes from the level, which leaves out the drops nearest to a slope. A fix would change state hashes and the recorded solution, so it is left alone. The strip now shows the dark wall instead of the lake, and is gone once the water has settled.

### Round 2: depth

- **Cliff.** Repaint it in flat facets with crisp borders. Its lightest steps stay for a few edges near the sun. Its spread of brightness in grey, 0.194 today at (1395–1495, 190–420) of `01-start-dusk`, falls below that of the mountains, 0.132 at (560–760, 260–390). Measured after the repaint without the pixels of the fall that crosses the place, which the requirement excepts: 0.074 at dusk (0.152 before) and 0.069 by moonlight (0.171 before), against 0.116 and 0.130 for the mountains. With the fall it is 0.147 and 0.153.
- **Falls.** They keep their range, speed and place. Fewer pixels use the lightest entries at any one moment, most of all near the ground. Nothing new cycles. After the repaint 21,448 pixels of the falls cycle instead of 35,184.
- **Forest.** Lighter and more violet steps behind the cottage and the tree, so that both stand free.
- **Lower part of `background.distant`.** Where it can still be seen, it ends in mist and rock instead of a flat area.
- **The empty stretch.** Two or three low pieces from existing scenery, at most 12 cells high, behind the walkers. The game designer checks their places first, because the crowd waits there. A new prop would need the story writer and the game designer, so none is planned.
  - *Places, in cells across:* a fern at 354, mushrooms at 378 and flowers at 434.
  - *Judgement of the game designer, 23 December 2026:* the fern is accepted. The first proposal had flowers at 382 and mushrooms at 434, and the designer had the two swapped. The mushrooms are outlined, nearly as high as a walker and coloured like the Shibas. At 434 they merge with walkers just before the catapult's bucket, where players time Block and loading. After seeing the pictures of the swapped places, the designer accepted all three on the same day.

- **A near layer.** The boss said on 23 December 2026: "A very discrete parallax effect on the background could be interesting", and said yes to a third layer.
  - *Movement.* `background.near` lies between `background.distant` and the level. It moves at 0.7 of the level's speed sideways, against 0.45 for `distant` and 0.2 for the backdrop. Up and down it moves at 0.5, against 0.2 for the other two. At 0.2 the ground would hide the trees almost completely at 1920 × 1080 (seen in a first version). The ground covers their feet, so nobody sees them slide along the shore. Nothing moves while the view stands still.
  - *Drawing.* A few groups of trees with wide openings, so that lake, sun, island and falls stay in view. The groups have no level top edge and no lights, and they thin out downwards instead of standing on a line, so nobody takes them for ground. They use static entries only.
  - *Places.* No near tree crosses a fall, and none shows above or inside the pool's opening, at any sideways position of the camera at 3440 × 1440 and 1920 × 1080. This leaves the columns 0–813, 1265–1411 and 1773–2047 of the picture for trees. A first version had trees there, and the producer had them moved before the boss's judgement. Views of another width were not checked.
  - *Contract.* The contract gets the layer as a core asset with two new marks: `optional`, so a theme may leave it out, and `still`, so its pixels may not cycle. A theme that supplies the picture must also place it, and the other way round. Every other core asset stays required.
  - *Later themes.* Copper Coast, Toymaker's Bench and Glow Deep need no third layer. Each decides in its own change. The level and the simulation never depend on it.
  - *Order.* `check` requires that no layer moves slower than the one behind it, and that none moves faster than the level.
  - *Cost.* Each layer is copied for the whole view when the camera moves. Drawing a scrolled picture took 0.47 ms before the round and 0.52 ms after it at 3440 × 1440, and 0.45 and 0.48 ms for a view of 1280 × 720 (medians on the development machine under load, three runs each). `frame_times --hidden` showed no difference above its noise. The TrimUI Smart Pro is weak and was not measured. If the layer costs too much there, it can be left out on that device, because no rule needs it.
  - *Rejected.* A required layer would make every later theme draw it. Cutting trees out of `distant` would leave holes behind them.

### Round 3: tool strip

- **Icons.** Remove becomes a block of earth with a round bite. Crate gets planks and iron bands. Fire shows the raised arm with its bucket. Start again becomes a nearly closed circle with a large arrowhead. The others are touched only where the grey picture shows a need. Size, pivot and the reserved colours stay, and nothing cycles.
- **States.** The ring of an idle button becomes dull. Gold is left for the button under the pointer and the selected one, which also gets a filled face. Shape still tells the four states apart without colour.
- **Groups.** A thin line stands in each gap between groups. It costs no width.
- **Room.** Where one row is too narrow, the first row holds counts and message, 569 px together, and the second holds all buttons:

| Width in art pixels | Screen | Rows today | Rows then | More buttons that fit |
|---:|---|---:|---:|---:|
| 1720 | 3440 × 1440 | 1 | 1 | 11 |
| 960 | 1920 × 1080 | 2 | 2 | 7 |
| 860 | 1720 × 1440 | 3 | 2 | 4 |

  The table counts from the 14 buttons of today. `add-game-menu` is built before this round: it takes the 2 buttons for replays off the strip and adds 1 for the menu (decision 64). So the round starts with 13 buttons in four groups: skills, tools, time, menu. One more fits in each row of the table: 12, 8 and 5. The 21 controls planned with `add-skills-and-supply` fit in two rows at 1920 × 1080.

  The numbers follow from the layout in `strip.rs`: 42 px for a button, 18 px between groups, and no new group.
- **Supply.** `docs/tools.md` proposes a number on each skill button. The lower right corner of a button stays free of the icon for it, where the sign for a limit stands today. The number itself is not built here.
- **Smaller or scrolling buttons** were rejected: smaller icons are harder to read, and hidden buttons are harder to find.

## Architecture guidance

The gateway of the framework could not be reached on 23 December 2026, so no ADR was checked. The change adds no dependency, format or part. Whoever carries it checks the ADRs before round 1.

## Risks / Trade-offs

- **The calmer earth can look flat.** The sample shows this early.
- **A dark wall in the hollow could look diggable.** It is the wall that dug holes already have, so its meaning stays the same. The game designer checks it.
- **Contrast of walkers can fall** although every entry passes the check, when a background gets busier. The grey pictures with a crowd of 100 guard this.
- **Two approved surfaces change again.** The old PNG files stay in the history, so each round can be undone alone.
- **The catalogue of skills may bring more than 7 tools.** A main level is proposed to offer only some, but nothing is decided. Beyond 7, a third row appears at 1920 × 1080, and nothing breaks.
- **At 1920 × 1080 the first view ends at the feet of the cottage,** so the ground is out of sight at the start. That is the camera's start, not art, and is only noted here.
