# Design

## Context

Read on 23 December 2026: `main.rs`, `shell.rs`, `play.rs`, `strip.rs`, `camera.rs` and `replay_file.rs` in `crates/game/src/`, and the five open changes named below. Nothing of this change is built or tried. Sizes were worked out by hand from the code.

What exists today:

- The game starts in the practice level, in full screen. `--window` and `--still` change the start, and a file name opens a replay.
- Escape closes the help, or else stops a replay, or else puts the tool away.
- The help page already halts the simulation, draws over the level and leaves the player's own pause alone. The menu follows the same pattern.
- Nothing is saved except replays.

## Goals / Non-Goals

**Goals:** one place for everything that is not play; full use by mouse alone and by keyboard alone; settings that stay; a strip with fewer buttons; tests and examples that start as before.

**Non-Goals:** everything that the proposal lists as out of scope.

## Decisions

### One menu

| Way | For | Against |
|---|---|---|
| **One menu over the level (chosen)** | One thing to learn and to build. The level is the title picture. Its music plays, so a volume can be heard while it is set | No grand entrance |
| A title screen and a separate pause menu | A stronger first impression | Two sets of pages with nearly the same entries, and a new picture |
| Only an options page | Smallest | No way to choose a level, and the boss asked for a menu |

```
At the start                        During a level
TUMBLEKIN: BACK BY MORNING          Practice level
  Play                                Back to the level
  Levels                              Start again
  Saved games                         Levels
  Options                             Saved games
  Controls                            Options
  Play the newest replay              Controls
  Quit                                Save a replay
                                      Play the newest replay
                                      Quit
```

The first start of the game shows exactly the same menu, with Play chosen. There are no questions before play.

"Back to the level" is used and not "Go on", because "Go on" is the strip's word for ending a pause. A pause of the player's own stays when the menu closes, as with the help page.

### Levels without a campaign

The page lists what the build has: "Practice level", then "Trial: Swim" and so on for each trial level that is built. The name is that of the skill, because trial levels have no names of their own. Nothing is locked, ticked or counted. Until the first trial level exists, the page has one entry, which is honest and costs nothing.

Choosing a level starts it at tick 0, also when it is the one that is open. As with Start again today, the running session is dropped without a question. Whoever wants to keep it can save it first, and the game keeps no progress. When a later change adds progress, that change has to look at this again.

The necromancer mode adds one entry when it is built. The story's texts avoid the word "necromancer", so the label is proposed as "Practice level: Lamp and Moon", from the approved words.

### Escape

Escape does the first of these that applies:

1. on a page of the menu, go back one page, and from the first page back to the level;
2. close the help;
3. stop a replay;
4. put the tool or the chosen walker away;
5. **new:** open the menu.

Steps 2 to 4 are as today. With a tool in hand the menu needs two presses. Opening the menu at once was rejected, because it would take away the only key for putting a tool away.

At the start, Escape on the first page does nothing, so nobody starts the level by accident.

### Keys in the menu

Up, Down, Left, Right, Enter and Escape are enough. The keys that change a setting (V, B, M, C, F11) and Ctrl+Q work as well, because they show their result on the page. F1 opens the controls. All others do nothing, so nobody spawns a walker unseen.

The input that closes the menu does not act in the level until it is released. Without this rule, Enter on "Back to the level" would pour water at once when that tool is selected.

### Options

| Setting | Values | Default | Exists today | Key | Takes effect |
|---|---|---|---|---|---|
| Sound | On, off | On | No, comes with `add-sound` | V | From the next frame |
| Music | 0 to 10 | 10 | No, comes with `add-sound` | B: off, and back | From the next frame |
| Effects | 0 to 10 | 10 | No, comes with `add-sound` | none | From the next frame |
| Screen | Full screen, window | Full screen | Yes, not remembered | F11 | At once |
| Moving colours | On, off | On, but off when the system asks for reduced motion | Yes, not remembered | M | From the next frame |
| Colours | Dusk, moonlight | Dusk | Yes, not remembered | C | From the next frame |

- **10 is the default for both volumes**, because the boss accepted the music and the effects as the files sound. A step sets the loudness factor to (step ÷ 10)². Step 5 is then a quarter, about 12 dB quieter, which the ear takes for roughly half. The curve is a **guess** to be judged by ear.
- A new effects volume is heard at once through one sample, the accepted effect for a skill. The music plays anyway.
- **Reduced motion has no setting of its own.** Moving colours is the only motion that the game can leave out. The menu itself has no movement. When the system asks for reduced motion, that wins at the start over a saved "On", so a wish made in the system is never undone by an old choice. The player can still switch the colours on for the session.
- **Dusk or moonlight** is a free choice today. In the necromancer mode the colours show the side, so the row is unavailable there and says why.
- The help page is an entry of the menu, "Controls", and not a setting.

### Changing the keys: left out

- Help page, strip and messages name each key in fixed texts, and all of them would have to follow.
- About ten keys are still to come (`add-skills-and-supply`, `add-sound`, `add-necromancer-mode`), and the gamepad layout is fixed on purpose.
- Keys count by their place on the keyboard, so other keyboard layouts work already.
- Every command works by keyboard alone, and nearly all by mouse alone.

The cost: a player who cannot reach a certain key has no remedy but the mouse or, later, the gamepad. If the boss or a player asks for it, it becomes a change of its own after the last new key is in.

### The tool strip

Before decision 64, `add-skills-and-supply` planned 24 controls, and its first row at 1920 × 1080 had 1 art pixel left of 960. A button for the menu did not fit there. Four controls are not needed in the middle of play and belong in the menu:

| Stays | Goes into the menu |
|---|---|
| Pause, Go on, One tick, Start again | Save a replay, Play the newest replay (F5 and F9 stay) |
| New: Menu | Sound, Music (V and B stay) |

That leaves 21 controls. The first row then needs 569 for counts and message, 5 × 42 for buttons and at most 54 for gaps: 833 of 960. The loss: with the mouse, silence takes three clicks instead of one.

### Size on the screen

An entry is 24 art pixels high, so also at a zoom of 1 it is a target of at least 24 screen pixels, as WCAG 2.2 asks for. The longest page planned has 10 entries: 240, and at most 80 for heading, message and frame. So 320 art pixels are enough, and the page may cover the strip, which cannot be used meanwhile.

| Window | Zoom | Picture in art pixels |
|---|---:|---|
| 1280 × 400 | 1 | 1280 × 400 |
| 1920 × 1080 | 2 | 960 × 540 |
| 3440 × 1440 | 2 | 1720 × 720 |

Only a window that is both wide and very low, such as 3440 × 400, has less. There the list moves.

The page has its own line for messages, because it can cover the strip's.

### No flash

The page has no fade, no slide and nothing that blinks, and it uses colours that do not cycle. Pressing Escape very quickly could still switch between the bright level and the dark page. So the menu opens at most once in 0.4 seconds, which allows at most three openings in any second.

### The settings file

- Linux: `$XDG_CONFIG_HOME/tumblekin/settings.json`, or `~/.config/tumblekin/settings.json`. Windows: `%LOCALAPPDATA%\tumblekin\settings.json`. Replays stay in the data folder. Settings are configuration, and the desktop has a folder for that.
- JSON, because the game already reads it through `serde_json`. TOML would be nicer to edit by hand but needs a new dependency.
- It holds a version and only the settings that the player has changed. So a later change of a default reaches everybody who never touched that setting.
- It is written beside the target and then renamed, by the function that saves replays.
- A file that cannot be used is renamed to `settings-old.json` before a new one is written. So trying an older build does not destroy the settings of a newer one.
- `add-story-presentation` keeps what was seen in a file of its own in the state folder. That stays separate: deleting the settings must not bring back the opening.

### Starting past the menu

A level or a replay named at the start opens at once: `--level <name>` or a file. `--level sandbox` is new and means the practice level. Tests and examples build `Game` directly and never see the menu, because only `main.rs` opens it.

### Pictures

| Needed | Source |
|---|---|
| Backdrop | The level itself |
| Page, frame, text | As the help page, with the shared typeface |
| Title | The same typeface with each pixel doubled |
| Marks for the chosen entry and the volumes | Characters and plain bars |
| Icon of the menu button | **New:** `icon.game-menu`, three bars. It replaces five planned pictures of `add-sound` |

The story writer may later style the title and the pixel artist may draw it. The labels stay plain.

### The game shows its state

Approved by the boss on 24 December 2026 (decision 78). Texts and numbers are a **proposal**. Read on that day: `main.rs`, `start.rs`, `menu.rs`, `shell.rs`, `audio.rs` and `library.rs` in `crates/game/src/`, and `crates/sim/src/pacer.rs`.

**What happens today:** `main.rs` reads all art and sound and asks the desktop about reduced motion, for up to 1 second, before Bevy starts. Until then there is no window. A faulty file gives a line in the terminal with the build command, which a player who starts the game from a desktop never sees. The pacer drops ticks beyond 3 per picture and tells nobody.

**Texts**

| Place | Text |
|---|---|
| Loading | "Loading the art" or "Loading the sound" or "Loading the level", below it "1 second", "2 seconds" and so on, and "Quit (Ctrl+Q)" |
| Problem, heading | "The game cannot start" |
| Problem, reason | "Some of its files are missing or damaged." |
| Problem, what to do | "Unpack the whole download again into a new folder, and start the game from there. Your settings and replays are kept." |
| Problem, detail | "Detail: " with the path inside the game's folder and the reason, for example "assets/build/lantern-falls/...: The file is too short." |
| Problem, entry | "Quit" |
| Slip above the strip, at the right | "Running slow" |
| Controls page | "Running slow: this computer cannot keep up, so time in the level passes more slowly. The result stays the same." |

**Why a count of seconds:** it changes although one file hangs, it needs no moving picture, and the player can report it: "Loading the sound, 40 seconds". A bar stands still when a file hangs, and a turning sign is motion. The page is not held longer than loading takes, so on a fast machine it may be seen for only a moment.

**Why Enter does not quit while loading:** impatient players press it.

**How it is built** (24 December 2026):

- `main.rs` reads the options and the settings, and opens the window. Loading starts with the first picture that Bevy prepares: `loading.rs` reads art and sound and builds the level in a thread, and tells the window the step and the result. `shell.rs` puts the game in the place of the page.
- `pages.rs` draws both pages without any packed file. The source of the lettering, `assets/shared/hud/typeface/00.png`, is compiled into the program, and a test compares it with the packed one. The four colours are those of the menu at dusk. The pointer is a plain arrow.
- The question about reduced motion has a thread of its own. The game waits for the answer until 1.5 seconds after loading began, and otherwise starts as on a desktop that does not know the question.
- Later on a thread builds the level or reads the replay. The game waits 0.3 seconds for it, during which the picture stands still, and then shows the page. Every start, also "Start again", goes this way.
- Keys that are down when loading ends do nothing until they are released.
- "Running slow" stands above the text of the message, between the border of the strip and the message panel, at every width. Round 2 of `repaint-quiet-valley` moves it to a slip of its own, at the right end of the line above the strip.
- The loading page shows no number in the first second.

**Before the first picture** (task 6.1, measured on 24 December 2026 on the development machine, in full screen and in a window of a hidden `gamescope`, with the art in the memory of the system). The start is the moment before the program is run. The first picture is the first one that the program hands to the compositor, from the times that `WAYLAND_DEBUG=1` prints.

| | Runs | From the start to the first picture | To the game being ready |
|---|---|---|---|
| Before this change | 1 | 290 ms, already the menu | – |
| Now | 5 | 108 to 119 ms, the loading page | 222 to 239 ms. The menu is in one of the next pictures |
| Now, without the shader cache of the driver | 1 | 114 ms | 238 ms |
| Now, with 12% of one processor core | 1 | 2.5 s | 5.2 s |

- **What is seen meanwhile:** nothing. On Wayland a window appears with its first picture. Bevy 0.20.1 would show an empty picture first, because it prepares the shader beside the window. `screen.rs` holds that picture back until the shader is ready, for 10 seconds at most. A picture that Bevy itself took at that moment showed the content complete.
- On Windows the window is kept invisible until then. **Nobody has tried this on Windows.**
- Bevy opens the sound device before the window, on the same thread. The table was measured with a silent device. A sound server that hangs would therefore delay the window. How long real devices need was not measured.
- Real disks, a cold start after switching on, and a real desktop were not measured.

**When no window can be opened,** no page can be shown. Tried on Linux: without a desktop the program ends with exit code 101 and "Failed to build event loop" with the reason. Without a graphics driver it ends with 101 and "Unable to find a GPU! Make sure you have installed required drivers!". Both texts come from Bevy and go only to the terminal. Windows was not tried. The program opens a console there when it is started from the desktop, so the same texts should appear in it, but the console closes with the program. A message box of the system would need code for each system, or a dependency. Nobody has asked for it.

**Numbers of "Running slow":** all are **guesses** except the first row.

| Number | Reason |
|---|---|
| 3 ticks per picture, as built | At 20 pictures per second and more, play keeps its full speed. So the minimum of 26 for the TrimUI Smart Pro does not bring up the words by itself |
| Below 54 of 60 ticks, for 2 seconds | 10% slower is meant to be about where it can be felt. One hitch does not count |
| At least 57 of 60, for 3 seconds | A gap between the two limits, so that the words do not come and go. They change at most once in 2 seconds |
| 0.5 seconds before a loading page | Shorter waits would only make a page flash up. On the development machine a level needs 0.02 to 0.13 seconds: see `docs/sandbox-results.md` |

The words show no percentage, because a number that changes each second draws the eye.

A replay runs in real time, so opening one only reads a file and builds its level. A saved game follows "Loading later on" as well when it is built.

### Saved games

A section of its own, because it has the only real technical risk of this change. "Saved games" is in the menu only when it is built.

**What the player sees.** One page with 8 slots. An empty slot saves at once. A used one offers Load, Replace, Delete and Back. Replace and Delete ask first, with "No" chosen, because they destroy a file. Load does not ask: choosing a slot and then Load is already two steps.

A used slot reads, for example: `1  Practice level  12:34  14 rescued  3 days ago`. The second mode is named when it exists. The time is played time, so pauses do not count. The age stands in place of a date, because Rust's standard library does not know the local time zone, and a date in world time would be wrong around midnight. A real date needs a new dependency.

8 slots fit on one page with "Back" and need no scrolling. An endless list needs sorting, scrolling and names.

**How it differs from F5:**

| | Saved game | Replay (F5, F9) |
|---|---|---|
| For | Going on with a level later | Watching what happened, and testing |
| Opens | At the moment of saving, paused | At the start, and runs at normal speed |
| Place | 8 slots that the player manages | A new file each time, newest first |

**What the boss decided.** Saved games are added only if loading is fast and exact (decision 67). Until the first beta a saved game may end with its version, but from the beta on it must load in later ones (decision 68). What the beta contains is a draft in `docs/game-brief.md`, which the boss amended and did not object to: it includes the TrimUI Smart Pro and the necromancer mode (decision 70). So a lasting saved game also has to hold what that mode adds, and to load on that device. **Open point:** the boss has not confirmed the draft in words, and no date is set.

**Two ways:**

| | A. Play the actions again | B. Store the whole state |
|---|---|---|
| Loading 5 minutes of play (18,000 ticks) | Practice level with 25 walkers, at most about 1.0 ms per tick: **about 18 s**. Reference scene, 5.55 ms: **about 100 s** | Does not grow with playing time. Expected within 2 s, not measured |
| File | One line for each action, at most 4 MiB | Ground 1,024 × 512 at one byte for each cell: 0.52 MB. 5,000 particles: 0.1 MB. The physics on top is not known |
| Same build | Exact, proven for 3,600 ticks with 1, 4 and 16 threads | Has to be proven |
| Later version | **Impossible.** Any change of a rule, a level or the physics makes the same actions lead somewhere else | Possible, if the file is made for it |
| Dependencies | None | Probably `serde-serialize` of `rapier2d`, `serde` in `crates/sim`, and a format that keeps every number bit for bit |

The times are medians from `docs/sandbox-results.md` times the number of ticks. The sizes are worked out by hand.

**Recommended: B at once, and A never as a feature.** A cannot meet decision 68 in any form, so its slot files, progress bar and Cancel would be thrown away before the beta. It stays useful inside the trial, because it needs only a few lines there and gives the numbers to compare with. The trial decides.

**How B can last.** The file has two parts and the number of its format:

| Part | Holds | Used |
|---|---|---|
| Lasting | What the game itself means: ground, supply, counts, tick; position, speed and state of each walker, crate and particle; the catapult's phase and angle, the count since the arm hit the crossbar, whether the bucket is open, whether water passes the arm, and the strength of the winch; waiting actions | Always |
| Exact | What only this build understands: the physics library's contacts and inner state, the liquid's list of neighbours, the recording and the state hash | Only by the build that wrote it |

The same build loads both parts and goes on exactly. A later version reads the lasting part and builds the physics anew from it, so an update of the physics library does not matter.

**Plainly: on a later version the level goes on from the saved state, but not necessarily as the old version would have gone on.** A stack may settle a little, a crate in the air may land elsewhere, and new rules apply from then on. Everything stands where it stood, and all counts are kept. The same actions may still lead to another result.

**How a later version reads an older file:**

- *New field:* it gets a stated default that means "as before". A walker from a file without Swim cannot swim.
- *Field with a new meaning:* the number of the format goes up, and one step turns the older form into the newer one.
- *Level changed since:* the ground, hatch, exit and devices of the file are used. Start again starts the present form of the level. A level that no longer exists can still be played from the file, but not started again.
- *Physics library updated:* the exact part is left out.
- *Newer file in an older version:* refused with a message, and the file stays.
- *Replay:* a session loaded on another version cannot be saved with F5, because its first part cannot be played again.

**Checked for B** in the source of `rapier2d` 0.36.1: the feature `serde-serialize` exists, `PhysicsWorld` can be written with it, and its own notes call the skipped parts workspace. Nobody has tried it together with `enhanced-determinism` here. The state hash does not cover everything, for example the liquid's neighbours (`searched_at`, `neighbours` in `liquid.rs`) and the contacts of the physics. So an equal hash right after loading does not prove that the next ticks are equal.

**What the trial measures**, outside the shipped game, on the boss's machine:

| # | Question | A | B |
|---|---|---|---|
| 1 | Size of the file, practice level and reference scene | yes | yes, each part by itself |
| 2 | Time to load after 5 minutes in both scenes | yes | yes, also the time to save |
| 3 | Same build, new process: equal hashes at loading and in the next 3,600 ticks, with 1, 4 and 16 threads | yes | yes, saved at 10 moments, among them a throw, a splash, digging and a stack at rest |
| 4 | New dependencies and features, with licences, and the time of a tick with them | none expected | yes. The limits of `simulation-timestep` must hold |
| 5 | Lasting part only: how far things move in the first 60 ticks, and whether anybody is lost or anything breaks through ground | no | yes, at the same 10 moments |
| 6 | An older file: one with a field missing, one with an older number, one from a level whose ground has changed, and one written with another version of the physics library | no | yes |

**Measured on 29 December 2026:** the values are in `docs/sandbox-results.md`, "Trial for saved games". They replace the estimates in the table of the two ways. The first row below applies. On 30 December 2026 the boss decided when B is built: after the rules of `add-skills-and-supply` (decision 117).

**How the trial decides:**

| Result | Next step |
|---|---|
| B loads within 2 s, its file is at most 8 MB, and 3 to 6 hold | Build B at once. A is not built |
| B lasts, but is not exact on the same build | Ask the boss: give up "exact", or build nothing yet |
| B is exact, but the lasting part fails | It cannot meet decision 68. Report what fails and ask the boss before anything is built |
| B fails in both | A is the only way before the beta, and would be thrown away for it. Recommended then: no saved games for now |

2 s, 8 MB and the 10 moments are first values for the boss's machine. The TrimUI Smart Pro needs its own measurement before the beta.

### What must last, and the order

Progress through levels, once a campaign exists, is much easier to keep than a level in play: a few values for each level, by its name, such as completed and the best result. That needs no physics, no exactness and a file of a few kilobytes. Losing it also hurts more, because it is hours of play and not minutes. So:

1. Progress, when it comes, gets a file of its own, with a number and stated defaults from its first day. It never depends on a saved game. The change that adds story levels owns it, as `add-story-presentation` already asks that change for the results.
2. The draft for the beta has a first set of levels, so progress is needed by then. Lasting progress comes before lasting saved games. If time is short, only saved games may wait.
3. The trial comes after the menu and the options, as decided. It is cheap, and its answer tells the simulation programmer what each new skill has to put in the lasting part.
4. **Decided:** B is built after the rules of `add-skills-and-supply`: "After the rules of the new skills are built, so their saved data is written once" (the boss, 30 December 2026, decision 117).

**Kept safe:** on the same build the file's state hash is compared after loading. If it differs, the game refuses to load. The running session is replaced only when loading has succeeded.

**Saved with it:** actions that were given during a pause and wait for the next tick. Without them a player who plans while paused would lose the plan. The view, the selected tool and the settings are not saved.

**Files:** `tumblekin/saves/slot-1.save` to `slot-8.save` in the user's data folder, beside the replays but not among them, so F9 never opens one.

## Effects on other changes

Updated on 23 December 2026, after the boss's approval.

| Change | Effect | State |
|---|---|---|
| `add-sound` | No buttons and no icons. V goes through full, quiet and off until this change replaces "quiet" by the volumes | Done there |
| `add-skills-and-supply`, "Controls stay in view", "Rows of the tool strip" | 5 controls for time and the menu, where 8 were planned for time, replays and sound. 21 together | Done there |
| `add-skills-and-supply`, "Open a trial level" | Without the option the practice level opens under the menu, and `sandbox` names it | Done there |
| `repaint-quiet-valley`, round 2 | The new strip, in place of round 3 of `refine-lantern-falls-art`. One row at 1920 × 1080 with all 21 controls. "Running slow" keeps one place: the slip at the right | **Open**, built there |
| `add-gamepad-controls` | Using the pages with a gamepad, and an exception to the pairs of buttons | A note in its `design.md`. Its specification follows before it is built |
| `add-necromancer-mode` | F2 and `--two-sides` stay. The levels page gets the mode as an entry, `--two-sides` goes past the menu, and the row for colours is unavailable | **Open.** Its design also still counts 25 controls, where 22 are left |
| `add-skills-and-supply` | Swimmers make ticks dearer: 5.60 ms at the median with 20 of them | Loading gets slower with them. Its new actions reach saved games through the recording |
| `add-sound`, "Sound may be missing" | It no longer asks for an exit with the build command. Without a sound device it says so on the options page | Done there |
| `add-gamepad-controls`, `game-status` | Quit on the loading page and the problem page has to work with a gamepad | **Open** |
| `add-story-presentation` | None. It adds its levels to the levels page when they exist | |

## Architecture guidance

The gateway of the framework was not available in this session, so no ADR was checked. The menu and the options add no dependency and one small local file format. Saved games probably add dependencies and a second format, which the trial names. Whoever carries it checks the ADRs before section 1.

## Risks / Trade-offs

- **One more step before play.** Enter at the start is enough. Only a playtest shows whether it annoys.
- **Silence is further away for the mouse.** V stays one press. If the boss misses the button, there is room for it: 42 of the 127 free art pixels.
- **The page hides the middle of the level**, so nobody can study the level under it. The pause is for that.
- **Small text at a zoom of 1**, as everywhere in the game.
- **Lasting saved games cost work for good.** From the beta on, each change of a rule, a skill or a level has to say how older files are read, and files of each released version have to be kept as tests.
- **Before the beta, saved games may end with a new version.** The page says so in words. Every code change on `main` is a release, so for somebody who updates often a saved game may live for days.
- **Two copies of the game at once** overwrite each other's settings. The last one wins, and the file is never half written.
