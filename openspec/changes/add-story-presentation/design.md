# Design

## Context

See proposal.md for the motivation. `docs/story/` holds the content, and `docs/story/pictures.md` describes each picture.

- `add-sandbox-level` gives one level without a win, a paused state, a message plate in the tool strip and replays. It has no menu, no list of levels and no saved results.
- The asset library, in `assets/` and `tools/assets/`, gives indexed art, a dressing file for each level in a theme, records, checks and previews. Its dressing file holds only places for scenery, and its reader refuses unknown fields.
- The game designer checked the story material on 22 December 2026. The rules for cards, repeats and the ending come from that check.

The framework was consulted. ADR 0031 (Accepted) places tests at the smallest useful boundary. ADR 0056 (Proposed) asks for WCAG 2.2 AA in desktop applications. This change follows its points on keyboard use, contrast and reduced motion. It deviates in one: the game draws its own text and offers nothing to a screen reader, as in `add-sandbox-level`. The topic on internationalisation covers locale preferences, which a game in one language does not need yet.

## Goals / Non-Goals

**Goals:**

- Everything here can be built and tested before a story level exists.
- A new text or a changed order needs data only, no code.

**Non-Goals:**

- A general system for dialogue or cutscenes.
- A menu. Two controls on cards replace it.
- Deciding when a level is won. That belongs to the change that adds story levels.

## Decisions

### Names and texts live in the dressing file

A text such as "The tea is still warm" is true only where the theme places a mug. The dressing file is where a theme places it, so the card stands beside it:

```toml
[card]
name = "Tea for Nobody"
text = "The tea is still warm. The toymaker must be close."
needs = ["scenery.mug"]
```

Putting the text in the level was rejected, because a level must work in every theme. One file with all texts was rejected, because removing a prop would then not show that a text depends on it. Texts are data, not code, so a second language can be added later. No mechanism for it is built now.

The checks prove that the prop is placed. Whether the player sees it in the first view or on the way is a question of level design, and the change that adds the level answers it with a picture.

### The order is one small file

`assets/story/story.toml` lists the levels in order, each with its theme, and has `complete = true` or `false`. It is `false` until Toymaker's Bench exists. This keeps the Shibas from arriving home straight after Lantern Falls. Working it out from the number of worlds was rejected, because the code would then know the story.

Until story levels exist, the file lists none. The check accepts an empty list, and the tests use a story of two tiny levels.

### The story asks for results and does not store them

The ending needs two facts for each story level: whether it was completed, and the number of walkers supplied and rescued in the best completed attempt. `crates/game` defines this as a plain input to one function that returns the pictures to show. The later change that adds story levels supplies and saves the results. Saving them here was rejected, because no rule yet says what completing a level means.

That later change has two duties, and its proposal must take them over: it supplies these results, and it gives each story level a stored solution that rescues every walker. Without the second, nobody can reach "everyone home".

### Pictures are single pages with their own palette

A picture covers the whole view, so an atlas gives nothing. Each is packed as one index file and one palette, and drawn by the same rule as the scene: read the number, look up the colour. The reserved numbers keep their roles, so that the shared icons can be drawn over a picture. Full-colour pictures were rejected, because they could not cycle and would not match the game. A palette for each theme was rejected, because Toymaker's Bench has no theme yet and the last picture is a different time of day.

At 1,720 × 720 one picture is 1.2 MB of numbers in memory. Only the picture shown and the next one are loaded.

### The card is a state of the shell

Opening a level creates the simulation at tick 0. The shell does not advance it while a card or picture is shown, and does not turn input into actions. The replay format does not change, because no action exists. A replay goes straight to playback.

The card is drawn in the middle of the view, not in the strip's message plate. A refusal of 36 characters almost fills that plate, and refusals must stay visible.

### What was seen is a file of its own

It is a versioned text file in the user's state directory, with two flags. It is written to a temporary file and renamed, as replays are. It is not part of a replay, which may come from another person.

### Variants are whole pictures

Pictures 2b and 3b are complete pictures with their own palettes, drawn from copies of 2 and 3. Drawing only the changed parts over the first picture was rejected, because it needs a second drawing rule for two pictures. 2 and 3 are therefore drawn first.

## Risks / Trade-offs

- [Nobody can play this until story levels exist] → The start option shows every part. The boss can still decide to build this change together with the first story levels.
- [Drawing a room at Toymaker's Bench before that theme exists sets its look] → Use the approved options page as the reference, and show the first picture to the boss before the others are drawn.
- [A card before each level feels slow] → One key closes it and a reset skips it. Only a playtest can settle this.
- [Players close the card without reading] → The text is shown again while paused, and the story does not depend on it.
- [Nine large pictures make the build slower than 10 seconds] → Measure with the first picture. If the limit is at risk, surface it.
- [Pictures of Shibas do not change with the walker set] → Accepted. The story is about the Shibas.
