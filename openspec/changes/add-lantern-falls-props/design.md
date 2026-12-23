# Design

## Context

The source of the conditions is "Conditions for drawing and placing the new props" in `docs/story/lantern-falls.md`. Names and sizes here were compared with branch `asset-library` at `f896acb`. A walker is 6 × 10 cells, and 1 cell is 2 art pixels.

Scenery is listed in the theme's `theme.toml` and placed by a dressing file. It has no collision, and no rule depends on it.

## Goals / Non-Goals

**Goals:**

- Each prop is recognised at real size and is not mistaken for something that the player can use.
- The rules for placing them exist before the first story level does.

**Non-Goals:**

- Choosing the positions in a level. The change that adds story levels does this.

## Decisions

### Five pieces of scenery

| Prop | Asset | Size of what is new, in cells |
|---|---|---|
| Mug | `scenery.mug`, with its stump and steam | Mug about 5 × 5, stump at most 4 high, steam up to about 18 above the ground |
| Shadow | `scenery.cottage-shadow`, the whole cottage | Head and shoulders at least 8 high |
| Ribbon on a post | `scenery.lantern-post-ribbon`, the whole post | About 4 × 3 |
| Ribbon on the catapult | `scenery.ribbon`, the ribbon alone | About 5 × 4 |
| Work bag | `scenery.work-bag` | At most 7 × 5 |

- **The shadow and the ribboned post are whole pieces.** A loose shadow or ribbon would stay behind when the ground under its cottage or post is dug away and that piece disappears. Making them variants of the existing pieces was rejected, because a card in `add-story-presentation` names the scenery that it needs, and it cannot name a variant.
- **The two copies must stay the same.** Whoever repaints `scenery.cottage` or `scenery.lantern-post` also repaints the copy. A check compares them outside the changed area.
- **The catapult's ribbon is loose.** The catapult is contract art and stands in every level, while the ribbon belongs to one theme and to some levels. It is drawn behind the catapult, as other scenery is, so it covers no walker. The bow hangs beside the pole, and only the outer edge of its left loop is behind it. With the pole across the middle the knot was hidden, and the game designer saw two flags instead of a bow.

### The ribbon has the collar's hue, not its palette number

The collars use walker numbers, and those change with the walker set. The ribbon needs one static entry of the theme. An existing teal is used if one fits. Otherwise the palette gets one new entry at its end. It has 47 free, and 40 must stay free.

### The boat stays on land

The boss decided on 22 December 2026 that the boat has no ribbon and lies on the bank, and that the jetty stands on solid ground. A boat at the water looks usable, and it cannot carry walkers. The existing pictures serve: the hull is drawn down to its keel, and the posts of the jetty reach down to the ground. The rule includes the sandbox, where the boat had been afloat.

### A proof scene of its own

The sandbox scene stays as it is. A second scene shows the props, so that the boss can judge them before a story level exists.

## Risks / Trade-offs

- [Coat, bag, spectacles and mug may not be recognisable in the round window] → This happened with the first window, about 9 cells wide inside. The boss kept the shadow, so both cottages get a window 15 cells wide inside. The producer read this on 22 December 2026 from the answer "The shadow is nice touch". If the shadow still fails, the cottage stays as it was.
- [The empty round window looks like the round exit] → On 23 December 2026 the boss decided to dim it. The glass shows a dark room with one small lamp away from the middle, in still entries of `gold`. A plain dim disc was rejected, because at dusk its orange is close to the light of the exit.
- [The bow beside the pole looks as if it does not hold] → The boss judges it in the proof scene. Drawing it in front of the pole would also cover walkers that fly past.
- [A prop looks useful, and the player clicks it] → The designer judges the proof scene, and the boss sees it in play later.
