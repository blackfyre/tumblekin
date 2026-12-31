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

Later on the same day the boss approved the gamepad proposal, and thought about other modes:

> Approved, and I'm thinking of an alternative dungeons and dragons inspired game mode as well

> I was thinking of an alternative, necromancy oriented toolset, but all those are solid ideas

> I was thinking of a dr jekyll and mr hyde vibe

> By default the player is the one with 2 sides, but the gremlin mode opens up another avenue for later. Let's open a concept board for these ideas

> The necromancer mode gets implemented, the shiba's gremlin mode goes onto the concept board, next to the named heroes party mission mode

About the speed test on the TrimUI Smart Pro, and after playing the practice level, still on 23 December 2026, the boss said:

> anything up from 26 FPS should be good

> gameplay was good

The boss's other notes from that session are quoted in `docs/sandbox-results.md`.

Asked about the necromancer mode, whose first proposal kept it outside the story because a kind toymaker could not have a dark side, still on 23 December 2026, the boss answered:

> One can turn to necromancy due to kindness and a necromancer is never careless. We're keeping the work title. Necromancer mode is to be harmonized with the new tools

Asked to approve the revised rules of the necromancer mode as a first version, its story as the toymaker's second walk, and its place in the order of the work, later on 23 December 2026, the boss answered:

> Approved, we'll tweak when necessary

On 26 December 2026 the boss asked for a look at the graphics:

> Graphics feel too generic tbh, let's look for improvement options. By generic, I mean: - typical Claude style (look that up) - needs refinement - last release of lemmings is on android look for screenshots as inspiration material

This is a request, not a decision on a direction. Decision 86 approved one trial scene, and decision 91 accepts its direction. Nothing in the game is repainted yet. References are for study only: nothing is copied, and the rule under "Originality" stands.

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
18. The title is "Tumblekin: Back by Morning". It needs a proper name check before anything is published. The repository, folders and crates are not renamed. *Decision 32 published the repository before a full check: see `docs/story/names.md`. Decision 121 makes "Tumblekin" the final title.*
19. Lantern Falls uses catapult A, the lantern tower. *Replaced by decision 84.*
20. Names, texts and pictures appear as the OpenSpec change `add-story-presentation` plans it.
21. The boat of Lantern Falls lies on the bank, at least 12 cells from the water, without a ribbon. The jetty stands on solid ground.
22. A player who lost nobody sees two pictures of their own in the ending, 2b and 3b, in place of 2 and 3.
23. In ending picture 3 the waiting Shiba lies with its chin on its paws, as in play.
24. The word for lost Shibas is "Stopped", beside the moon. The count and its rule do not change.

Given on 23 December 2026:

25. The toymaker's shadow stays. Both cottages of Lantern Falls therefore have a larger round window. The producer read this from the first answer of that day.
26. The four new props of Lantern Falls are accepted as drawn.
27. The round window of the cottage without the toymaker is dim, so that nobody takes it for the exit.
28. The game is to run on the TrimUI Smart Pro as a NextUI pak. No OpenSpec change covers this yet. *Corrected: the simulation and drawing were measured on the device on 23 December 2026, also with a full load. The game itself cannot run there yet. See `docs/builds.md`.*
29. The game is to be playable with a gamepad as well as with keyboard and mouse. The OpenSpec change `add-gamepad-controls` proposes how.
30. The order of the work: finish `add-sandbox-level`, then gamepads on the desktop, then a feasibility test on the TrimUI Smart Pro. `add-story-presentation` comes after these.
31. The boss has a TrimUI Smart Pro with NextUI to test on.
32. The repository is public on GitHub, with a full README and screenshots. This replaces decision 3.
33. The licence is MIT.
34. The OpenSpec change `add-gamepad-controls` is approved with its button layout. It starts when `add-sandbox-level` is complete.
35. The game gets a necromancer mode, in which the player has two sides. The OpenSpec change `add-necromancer-mode` has its rules, which decision 55 approves.
36. Two other modes are ideas for later and are not planned: gremlin mode, in which each Shiba has a dark twin, and missions with a party of named heroes. They are on a concept board outside the repository.
37. On the TrimUI Smart Pro, 26 pictures per second are the minimum that has to hold at all times. *Measured on the device on 23 December 2026: no measured load with water, from 1,000 particles up, holds 26 pictures per second. The practice level has 905 particles. Decisions 76, 79, 80 and 82 approve an experiment with a cheaper liquid. Its first round, on 24 December 2026, does not reach the minimum either once drawing is added, by calculation. With its third round, 1,000 particles come close, but do not hold it at all times. The rest of the way forward is still open. See `docs/builds.md`.*
38. The practice level is accepted: "yes, continue". The order of the work is now: finish `add-sandbox-level`, then tools, sound and a round of art for the landscape and the tool strip, then gamepads, then the feasibility test on the TrimUI Smart Pro, then `add-story-presentation`. This replaces decision 30. *Decision 57 adds a step before the last one, and decision 96 changes the order again.*
39. Only the impact kills a walker, not the fall.
40. All skills of *Lemmings 2* are catalogued first. Then the boss decides which ones to adopt.
41. Every code change that reaches `main` is built and published as a release, instead of a build every night: "nightly doesn't suit this repo's traffic".
42. Seven skills are adopted from `docs/skill-catalogue.md`, with these working names: Swim, Soft landing, Tunnel, Climb, Jump, Gather and Push. They need an OpenSpec change before they are built.
43. A walker that cannot swim tires after about 10 seconds afloat and is lost.
44. The OpenSpec change `refine-lantern-falls-art` is approved. The earth is repainted in calmer layers. At 1920 × 1080 the counts of the tool strip move beside the message.
45. The OpenSpec change `add-sound` is approved. An agent composes the music. If two rounds of the sketch fail, composing stops.
46. The system package `alsa-lib-devel` may be installed on the boss's machine when the game itself gets sound.
47. The direction of the first sample of the new earth is accepted: calm, bent layers with the stones in groups.
48. The OpenSpec change `add-skills-and-supply` is approved with its rules, the supply of skills and Clear all.
49. At 1920 × 1080 the time, replay and sound controls of the tool strip also move beside the message. *Changed by decision 64: the controls for replays and sound go into the menu. The time controls stay beside the message, with a button for the menu.*
50. The first sketch of the music and the effects for skill, rescue and loss are accepted: "all fine". An agent composes the rest in the same manner.
51. Two rules of Swim change after its trial. A swimming walker turns round only when something solid is directly ahead: a current that merely holds it up does not turn it. From the full practice pool, at least 9 of 10 swimmers get out within 30 seconds, instead of all of them.
52. The necromancer is kind and never careless: "One can turn to necromancy due to kindness and a necromancer is never careless." This rejects the reason for which the first proposal kept the mode outside the story. Decision 56 settles how the mode enters the story.
53. "Tumblekin" stays as the working title: "We're keeping the work title." *Replaced by decision 121.*
54. The necromancer mode is fitted to the new tools: "Necromancer mode is to be harmonized with the new tools". The OpenSpec change `add-necromancer-mode` is revised for this and now depends on `add-skills-and-supply`. Decisions 55 and 57 approve its rules and its place in the order of the work.
55. The revised rules of `add-necromancer-mode` are approved as a first version: "Approved, we'll tweak when necessary". Its numbers are tuned by playing.
56. The story in `docs/story/necromancer.md` is approved: the mode is the toymaker's second walk. Its words are Lamp, Moon, Owed, Key, Echo, Wake, Crumble and Stay. An attentive player may work out on that walk that they are the toymaker. The pictures, such as the key of light, still wait for the boss's judgement. Levels for the second walk are not approved scope.
57. `add-necromancer-mode` is built after the feasibility test on the TrimUI Smart Pro and before `add-story-presentation`. This adds a step to the order in decision 38. *Replaced by decision 96.*
58. The whole piece of music for Lantern Falls and all eleven effects are accepted as a version that may still be tuned: "Sounds fine for now" (23 December 2026). *Decision 61 puts improved versions in their place.*
59. The game gets a menu with an options screen: "A game menu with an options screen is in order as well" (23 December 2026). The OpenSpec change `add-game-menu` proposes how. *Approved by decisions 63 to 67.*
60. Saving and loading belong in the game menu: "Save/load could easily go into the game menu" (23 December 2026). `add-game-menu` proposes saved games as a section that can be accepted alone. *Decision 67 settles when.*
61. The improved versions of the music and the effects from the audio pass are used, in place of those accepted in decision 58.
62. Rescues, losses and refusals are always heard first when many effects play.
63. One menu serves for the start and for Escape.
64. The buttons for replays and sound move from the tool strip into the menu. Their keys stay. This changes decision 49.
65. The menu is built right after the sound, before the new tool strip and the gamepads. This refines the order in decision 38.
66. Changing the keys is left out for now.
67. Saved games are added only if a trial proves that loading is fast and exact. The menu and the options come first. *The trial proved it on 29 December 2026. Decision 117 settles when they are built.*
68. Before the first beta, a saved game may work only in the exact version that made it. From the beta on, saved games must load in later versions: "Save games: acceptable for now, but from the beta it's unacceptable" (23 December 2026).
69. Round 1 of `refine-lantern-falls-art` is judged. The boss answered "1, 2, 3: yes" (23 December 2026) to three questions: (1) accept the new earth; (2) the bottomless gap gets its own look, with no grass along its far edge and faint, still mist at the bottom, only where a fall is deadly; (3) wooden crates get slightly lighter edges, so that their outline holds by moonlight. The packed queue stays as it is. *The gap of the practice level has a floor, but its fall is deadly, so it has the look of (2). The pictures of this round are to be replaced (decision 95). Its rules stay.*
70. The TrimUI Smart Pro version and the necromancer mode belong to the beta: "Trimui smart pro and necromancer mode is in the beta scope" (23 December 2026). The boss said this about the producer's draft below, which had put both after the beta. *Measured on the device on 23 December 2026: no measured load with water, from 1,000 particles up, holds 26 pictures per second. The practice level has 905 particles. Decisions 76, 79, 80 and 82 approve an experiment with a cheaper liquid. Its first round, on 24 December 2026, does not reach the minimum either once drawing is added, by calculation. With its third round, 1,000 particles come close, but do not hold it at all times. The rest of the way forward is still open. See `docs/builds.md`.*
71. Every agent is responsible for documentation: "Let's add a responsibility for each agent! They should always make sure that documentation happens!" (23 December 2026). The rule is in `docs/studio.md`, and each file in `.claude/agents/` names the documents of its role.
72. Round 2 of `refine-lantern-falls-art` is judged. Asked whether the calmer cliff and waterfalls and the discreet third layer are right, the boss answered "Yes" (23 December 2026). The third layer is a few near trees that move at 70% of the level's speed sideways when the player scrolls. The boss had asked for it: "A very discrete parallax effect on the background could be interesting". *The pictures of this round are to be replaced (decision 95). Its rules stay.*
73. Swimmers do not push water aside. The specification `liquid-dynamics` gets an exception for them, in `add-skills-and-supply`.
74. The studio gets a level designer, who starts with the trial level for Swim, `trial-swim`.
75. The work of 23 December 2026 is committed and pushed, which also publishes a release. This covers that day's work only.
76. An experiment may make the liquid cheaper for the TrimUI Smart Pro, with a simpler calculation of its pressure and with special instructions of ARM processors: "Yes for the simpler pressure and special ARM instructions" (24 December 2026). The boss had been told why the liquid is the bottleneck there: many passes over the neighbours in each tick, and finding the liquid's pixels on the processor. The boss had also been told that no existing Rust crate can replace it as it is. The experiment runs in a separate copy. Nothing in the game changes yet. *Measured on the device on 24 December 2026: see `docs/builds.md`. Decision 79 adds a second round, with cheaper drawing of the liquid, and lists what is not decided.*
77. Whatever a person starts shows its state: "Also, let's make this a rule: feedback for the user on the current state of things is mandatory. If I only see a black screen I'm limited on what I can report back as well as I'm unsure if the process hanged or not." (24 December 2026). It came from a test on the TrimUI Smart Pro that showed a blank screen for less than a second and then the menu. The test had never started, because one of its files was damaged. The rule is in `docs/studio.md`.
78. The game itself follows decision 77: "Yes" (24 December 2026). It shows that it loads. Missing or damaged files give a page that says what to do. It shows discreetly when play runs slower than it should. It says when there is no sound device. The first three are in `add-game-menu`, the last in `add-sound`. *Wording and numbers there are proposals.*
79. The experiment of decision 76 gets a second round: "Yes" (24 December 2026). The boss had been shown the results of the first round on the TrimUI Smart Pro and this recommendation: "a second round in the separate copy: 1. Find out what makes the slowest steps slow. 2. Draw the water more cheaply, which you haven't decided on yet. If that still isn't enough, the remaining choices are fewer drops or fewer small steps for the water." This approves finding and reducing the slowest ticks, and cheaper drawing of the liquid, both in the separate copy only. Nothing in the game changes yet. *Not decided: fewer or larger drops, fewer small steps for the liquid, a liquid on a grid, separate levels for the Smart Pro, and bringing any part of the experiment into the game.*
80. The experiment of decisions 76 and 79 also gets a trial in which calm liquid sleeps until something touches it: "Build it" (25 December 2026). The boss had said before: "Well, it would definitely lower the resting baseline meaning we would be able to more easily profile the spikes caused by increased demands... Also, water that's not on screen can be treated as non-existent". The boss was told that the second part holds for drawing, where only the visible part is drawn already, but not for the calculation, because the view would then change play and replays. Calm liquid can sleep instead, on or off the screen, also in parts of a pool. So the view never influences the simulation: liquid outside the view is not drawn, but still belongs to the calculation under the same rules as liquid in view. The trial runs in the separate copy only. Nothing in the game changes yet. *Not decided: bringing it into the game, fewer drops, and moving drawing to the graphics chip.*
81. The letters on the pages of the TrimUI Smart Pro tests may come from the font Liberation Mono: "Liberation mono is fine." (25 December 2026). The boss had been told that it is a free font whose licence is now included, and that the project's own rule asks for original art only. This is an exception for the letters on those pages only. The font's licence ships with them. The game's own art stays original.
82. The water experiment gets a third round, on one condition: "yes, start it once the route is proven" (25 December 2026). The boss had been asked: "If this route works, the next speed round could be tested on the real device at every step. It draws each picture while the next steps are already running, and redraws only the ground that was dug. May I start it once the route is proven?" The route is a Smart Pro connected over USB. It is proven when tests started over USB give the same numbers as tests started from the card. The round runs in a separate copy only. Nothing in the game changes yet. *Built and measured on 25 and 26 December 2026: see `docs/builds.md`. The condition is met only in part: medians agree with those from the card, but with 4 threads the slowest three ticks in a row are 12 to 15% longer over USB. Not decided: bringing the new water into the game.*
83. The project gets a simulated Smart Pro as a development tool, in `tools/trimui-sim/`: "build the simulated Smart Pro too" (25 December 2026). The boss had asked: "can we setup a simulation environment for the Trimui locally?", and had read a description of it. It shows on a computer how a pak starts, which files it reads and writes, its picture and its buttons. It gives no numbers for speed, heat or battery: those come only from the device.
84. The catapult becomes simpler: "I'd much prefer a simpler trebuchet like catapult, the stone face can remain" (26 December 2026). The producer had just listed the lantern-tower catapult with its stone face as worth keeping. This replaces that view and the boss's approval of the lantern tower of 22 December 2026 (decision 19). *Decision 89 accepts another look and motion. Decision 88 replaces the part about the stone face. Decision 93 approves the OpenSpec change. `main` keeps the lantern tower until the final pictures are in.*
85. The new catapult follows sketch C2: "C2, yes" (26 December 2026). The boss had been asked: "1. Does C1 look right to you? 2. Shall I have the trial scene painted in the quiet-valley direction, with the workshop tool strip?" This is the first half of the answer. C2 is a true trebuchet with a sling-like tray on ropes, and the stone face is its weight. It follows a reference picture. The simulation is being tried in a separate copy. *Nothing changes in the game until an OpenSpec change is approved. That change would alter throws, stored replays and the recorded solution of the practice level.* *Replaced by decision 87.*
86. One trial scene is painted in the direction "quiet valley", with a tool strip made of the materials of the toymaker's workshop. This is the second half of the answer in decision 85. The direction keeps the same world, with a dark, plain background, pale edges where walkers can walk, calm ground and one low light. *It is a trial outside the game, not yet an approval of the direction. It would touch rounds 1 and 2 of `refine-lantern-falls-art`, which the boss accepted (decisions 69 and 72). Round 3, the tool strip, should not start before the boss has judged the trial.* *Judged on 27 December 2026: see decision 91.*
87. Sketch C2 is dropped: "I don't like the physics of the new catapult..." (27 December 2026). The boss had seen the animation of a simulated C2 throw, and sent a reference picture of another machine with this answer. It shows a low torsion catapult (a mangonel or onager): a heavy frame on four wheels, one arm hinged low in a bundle of twisted rope with a cup at its end, a padded crossbar on struts that stops the arm, and a winch with ropes at the back. It has no counterweight and no sling. This replaces decision 85. *The producer's reading, not the boss's words: the catapult should move like the machine in the reference picture. Sketches and a trial in a separate copy followed, and decision 93 approves the OpenSpec change. Decision 88 settles the stone face, and decision 89 the look and the motion. The reference picture is not traced and not part of the project.*
88. The new catapult loses its stone figurehead: "Drop the stone figurehead" (27 December 2026). The boss had seen two sketches: D-a, with a stone figurehead at the front, and D-b, with today's stone face on the frame. *The producer's reading, not the boss's words: the new catapult has no stone face or head at all. This replaces "the stone face can remain" in decision 84. Decision 93 approves the OpenSpec change.*
89. The low catapult without a stone, sketch D-c, and its motion, throw D1, are accepted as the direction for the catapult: "Yes to all" (27 December 2026). The boss had seen D-c in the trial scene and written: "Much better, but what are these?" The question was about four empty hooks at the right of the trial tool strip. The boss was then asked three things: (1) the motion in an animation that shows the new throw D1; (2) Shibas stay in the basket once they are in; (3) the quiet valley as the direction for the pictures, with some warmth back at dusk. This is the first answer. *The OpenSpec change `rebuild-catapult` was not approved with this answer. Decision 93 approves it. The look D-c is open again since decision 98. The motion D1 stays.*
90. Shibas stay in the basket of the new catapult once they are in. This is the second answer in decision 89. *The exact rule is in `rebuild-catapult`, which decision 93 approves.*
91. The quiet valley is the direction for the pictures, with some warmth back at dusk. This is the third answer in decision 89. The producer had said that the trial scene is improved and that the four empty hooks are removed. *Not approved yet: any change in the game, and a plan for bringing the direction in, which would touch the accepted rounds 1 and 2 of `refine-lantern-falls-art` (decisions 69 and 72). Its round 3, the tool strip, waits until such a plan is approved. Decision 94 lets the plan be written. The workshop tool strip was part of the trial scene, but the boss did not name it in this answer. Decision 92 accepts it. Decision 99 keeps the old, vibrant colours, so darker or quieter colours are no longer part of this direction.*
92. The cliff becomes lower and broader, and the workshop tool strip is the direction for the look of the strip: "Yes" (27 December 2026). The boss had seen the improved trial scene (v5) and been asked: "1. Shall the cliff become lower and broader? I recommend yes. 2. Do you like the wooden tool strip with its paper tags?" The strip has paper tags, wooden blocks and brass plates. *The producer's reading, not the boss's words: the one "Yes" answers both questions. Not approved yet: bringing the strip or the scene into the game, which needs an approved OpenSpec change. For that later plan, the pixel artist found a contradiction: the trial strip has free space beside its four tags, but `openspec/changes/add-skills-and-supply/specs/level-view/spec.md` plans the skills "without empty places". The rule is not changed.*
93. The OpenSpec change `rebuild-catapult` is approved with its four recommendations: "Yes" (27 December 2026). They are: (1) the basket may collect every Shiba that walks onto it; (2) there is no way out without firing until the boss has played; (3) the rules are built now, before the supply of `add-skills-and-supply`, and the final pictures once the colours of the quiet valley are settled; (4) the teal ribbon goes on the rear strut. The boss had been asked to approve two things, this plan and the one in decision 94, and told that "Yes to both" is enough. *The producer's reading, not the boss's words: the one "Yes" answers both. The change is being built on a separate branch and stays off `main` until its final pictures are in. Decisions 124 and 125 answer (2): the basket opens with a click.*
94. A plan is written for bringing the quiet valley and the wooden tool strip into the game. This is the second half of the answer in decision 93. The plan would replace the ground and the background that the boss accepted earlier (decisions 69 and 72). *The producer's reading, not the boss's words: the back row of the crowd takes the middle of three choices, raised by one cell instead of three and a little darker, because the boss named neither the raised nor the level row. The pixel artist is writing the plan as the OpenSpec change `repaint-quiet-valley`. Decision 95 approves it. The boss has since seen the middle version of the crowd and raised no objection. Decision 135 drops the raise.*
95. The OpenSpec change `repaint-quiet-valley` is approved with its five recommendations, and its round 1 starts: "Yes" (27 December 2026). They are: (1) the new pictures replace those of rounds 1 and 2 of `refine-lantern-falls-art` (decisions 69 and 72), and the tool strip, its round 3, moves here; (2) the glow at dusk becomes darker and smaller but stays orange; (3) there is no gap beside the skill tags, which settles the contradiction named in decision 92; (4) the strip comes before the ground; (5) whether to look for a person who draws pixel art is decided after round 3. The producer had said that yes to all approves the plan and starts round 1. *Everything is built on a separate branch and stays off `main` until round 5 is accepted. The boss judges each round. Decision 97 is the first answer to round 1. Decision 99 keeps the old, vibrant colours, so what (2) says about a darker glow no longer holds as a change of colour. Decision 120 answers (5).*
96. The necromancer mode moves up: "move the necromancer mode up, right after the skills" (27 December 2026). The order of the work is now: `add-skills-and-supply`, then `add-necromancer-mode`, then `add-gamepad-controls`, then the feasibility test on the TrimUI Smart Pro, then `add-story-presentation`. What comes before the skills stays as it was. This replaces decision 57 and changes the order in decision 38. The gamepad layout is designed for both modes at once.
97. The new colours are too muted: "new colors are too muted, wou should the middleground between the old and the new color sets" (27 December 2026). A set between the old and the new colours is being made. *Round 1 of `repaint-quiet-valley` is not accepted yet. The direction, the quiet valley, stays. The colours are not settled, so the final pictures of the catapult still wait.* *Decision 99 settles the colours: the middle set is rejected too.*
98. The look of the catapult is open again. On 27 December 2026 the boss sent a reference picture of a light, wheeled catapult with large disc wheels. Two new sketches in that direction are being drawn. *This opens the look D-c of decision 89 again. Its motion is not affected. No new look is decided yet.* *Decision 105 settles the look.*
99. The colours of Lantern Falls stay the old, vibrant set, at dusk and in moonlight: "Let's keep the most vibrant one the muted versions don't look as good" (27 December 2026). The boss had compared the old colours, the middle set and round 1 of `repaint-quiet-valley`. The old set is the one in the repository at commit `aa09c5c`. Both muted sets are rejected. This settles the colours that decision 97 left open. *The new drawings and the wooden tool strip were accepted in muted colours (decisions 91 and 92). They are not dropped. They are now being shown in the vibrant colours, and the boss has not judged that yet. Open: the limits of the brightness check in `repaint-quiet-valley`, which were set for darker colours. The final pictures of the catapult no longer wait for the colours, but for its look (decision 98).* *Decisions 103 and 104 settle both open points.*
100. Toymaker replaces Asha as the producer: "Yes, take over" (29 December 2026). The boss had been asked: "Should I replace Asha as producer of Tumblekin and start work?" *Toymaker is a coordinating bot and works through Orca workers. `docs/studio.md` describes the role.*
101. Pixel art stays the style, in the direction of picture A: "A" (29 December 2026). The boss had been shown one scene of Lantern Falls in three styles, A pixel art, B toy diorama and C picture book, and asked: "Which direction should I continue with: A, B or C?" *The pictures were made with an image generator. They are concepts, not assets, and are kept outside the repository.*
102. A set of concept pictures is the look that the game is planned around: "Yes, plan the game around it" (29 December 2026). The boss had been asked: "Should this set become the look that Tumblekin is planned around?" The set shows Copper Coast, Toymaker's Bench, Glow Deep, the necromancer mode by moonlight, the tool strip and the catapult. The boss had been told that a list of fixes is written into the plan, and that nothing is built before the boss approves it. *The plan is `repaint-quiet-valley`, with the changes of 29 December 2026, for Lantern Falls, the strip and the Shibas, and `add-copper-coast`, `add-glow-deep` and `add-toymakers-bench` for the other worlds. The fixes are listed there. Decisions 107 to 111 approve the plans and answer their questions.*
103. The new drawings and the wooden tool strip are used in the vibrant colours: "Yes to all four" (29 December 2026). The boss had been asked: "Now that you have the new pictures, do you accept all four waiting answers for the scene, sky, catapult and crates?" This is the first of the four. It settles what decision 99 left open about the drawings and the strip.
104. The sky may be brighter than the Shibas, so the limits of the brightness check are rewritten to allow that. This is the second answer in decision 103. *The new limits are in `repaint-quiet-valley`. Decision 107 approves them.*
105. The catapult gets look A, with the red wheels. This is the third answer in decision 103. It settles what decision 98 left open. *The plan is `rebuild-catapult`, which is on a branch of its own.*
106. When a crate lands in the basket of the catapult, everyone is up within 10 seconds in at least 99% of the drops, with rare cases of about 20 seconds. Elsewhere some Shibas may stay trapped, in narrow pits or under several crates. This is the fourth answer in decision 103. *The rule belongs to `rebuild-catapult`.*
107. The changed plan `repaint-quiet-valley` is approved and starts, for Lantern Falls, the tool strip and the redrawn Shibas: "Yes, start" (29 December 2026). It is the plan with the changes of 29 December 2026. *It includes the new limits for brightness that decision 104 left as a proposal. The boss still judges each round.*
108. Generated pictures are used "As a guide only: every picture is drawn again for the game" (29 December 2026). This settles what decision 102 left open, for all worlds.
109. The Shibas come out in Lantern Falls "From the small hanging house, as in the story and the level now" (29 December 2026). The door in the great tree of the chosen picture is only decoration.
110. The wooden tool strip is the same in all four worlds: "Yes, one strip everywhere" (29 December 2026).
111. The other three worlds are approved and get their place in the order of the work, after the feasibility test on the TrimUI Smart Pro and before `add-story-presentation`: "Yes: Copper Coast, then Glow Deep, then the Toymaker's Bench" (29 December 2026). *They are `add-copper-coast`, `add-glow-deep` and `add-toymakers-bench`, and have not started. The reading, not the boss's words: this answers both questions in each proposal, so it also approves the props named there.*
112. The new tool strip is accepted in the game: "Yes" (30 December 2026). The boss had been asked: "Do you accept the new strip in the game?" *Three of its icons are drawn again first, because the boss could not name them or read them wrongly: see "Names of the icons" below. Decision 114 chooses the new ones.*
113. The icons of the tool strip stay dark ink: "Dark ink only, as built" (30 December 2026). The boss had been asked: "Should the icons be dark ink only, or have a few colours as in the concept picture?"
114. The new icons for Crate, Remove and Spawn are "1A: a crate seen from the corner", "2A: the pickaxe breaks the ground" and "3B: a Shiba steps out of a round door, with a plus" (30 December 2026). The boss had been shown two versions of each. *The other three versions are not kept in the repository. The boss gave no name for the icon of one tick, so it stays as it is.*
115. The redrawn Shibas for walking, digging and blocking are accepted, and the other states follow them: "Yes, draw the other 13 states like this" (30 December 2026). *This includes the more orange coat, which these pictures show.*
116. A blocking Shiba holds nothing: "No boards: arms spread wide, as drawn now" (30 December 2026). The two yellow boards of the first drawing are gone.
117. Saved games are built after the rules of the new skills. Asked "When should saved games be built?", the boss answered: "After the rules of the new skills are built, so their saved data is written once" (30 December 2026). This follows the trial that decision 67 asked for: see "Trial for saved games" in `docs/sandbox-results.md`. *The new skills are those of `add-skills-and-supply`. Saved games store the whole state, which is way B in the design of `add-game-menu`. Playing the actions again, way A, is not built.*
118. The new ground of Lantern Falls is accepted: "Yes" (30 December 2026). The boss had been asked: "Do you accept the new ground?"
119. The ground stays calm, without most of its small roots and some of its buried finds: "Yes, keep it calm" (30 December 2026). The boss had been asked: "Most small roots and some buried finds are gone, to keep the ground calm. Is that right?"
120. No person who draws pixel art is looked for: "No" (30 December 2026). The boss had been asked: "Should we look for a person who draws pixel art? It would cost money." The boss finds generated pictures good enough as guides. This settles what decision 95 left open. *The producer's reading: the boss did not withdraw decision 108, so generated pictures stay a guide only, and every picture is drawn again for the game.*
121. "Tumblekin" is the final title. The boss confirmed this on 30 December 2026, and the producer has it through a colleague. This replaces decision 53, and what decision 18 and the list "Still open" left open about keeping the title. *No full name check has been done, and trade mark databases were not searched. The other uses of the name that were found are in `docs/story/names.md`.*
122. The throw of the new catapult is accepted: "Good, keep it" (30 December 2026). The boss had played the practice level with plain shapes and been asked: "How does the throw feel: the snap, the bounce, the arc and the landing?"
123. Shibas go on staying in the basket until the throw: "Yes, it helps" (30 December 2026). The boss had been asked: "Does it help that Shibas stay in the basket until the throw?"
124. A way to let Shibas out without firing is missed: "Yes" (30 December 2026). The boss had been asked: "Did you miss a way to let Shibas out without firing?" *This replaces recommendation 2 of `rebuild-catapult`, which had left it out for now.*
125. The basket opens with a click: "Click the basket: its side folds down and all walk out; click again to close it" (30 December 2026). The boss had been asked: "How should the player let Shibas out of the basket without firing?" The other choices were a new button and key, and no extra control. *The words are fixed. Which side folds, what a click means with a tool, and firing while it is open are proposals in `rebuild-catapult`.*
126. The boss named the 16 states of the Shibas from still pictures at real size, without words (30 December 2026). The table below has the exact answers.
127. The new Shibas are accepted: "Yes, but soften the face of number 11 and round the underside of number 13" (30 December 2026). Number 11 is `walker.tired`, number 13 is `walker.lost-in-water`.
128. Walking, digging and blocking get the flat key of the other 13 states: "Yes, one key for all" (30 December 2026).
129. The new background of Lantern Falls is accepted, also in motion: "Yes" (30 December 2026). The boss had been asked: "Do you accept the new background, also while it scrolls?"
130. The sun and the moon stand beside the island, not beside the cliff as in the chosen picture: "Yes, keep it beside the island" (30 December 2026). The boss had been told that at the right end the cliff would hide the sun.
131. Three small details of the story stay in the background: "The tower clock says seven", "One chimney on the cliff smokes, because supper is on the table" and "Three lamps in the water show rowers the way home" (30 December 2026). The boss had been asked which of the three may stay, and chose all of them.
132. Whether the player ever learns who is awake in the tower stays open: "Decide when the story is written" (30 December 2026).
133. The tree, the props, the water and the crates of round 5 are accepted: "Yes" (30 December 2026). The boss had been asked: "Do you accept the tree, the props, the water and the crates? Look at the small tufts of leaves too: could they be taken for platforms?" *The choices were "Yes", "Yes, with the changes I name" and "No", so the answer names no change.*
134. The crowd walks in two rows: "Yes, two rows" (30 December 2026).
135. The back row is not raised: "No, it hovers: put it on the grass and keep only the darker coat" (30 December 2026). The boss had been asked: "A Shiba of the back row stands slightly above the grass. Does that look right when it walks alone?" *This replaces the raise by one cell in decision 94.*
136. The way that the basket opens and closes is accepted: "Yes" (30 December 2026). The boss had played it with plain shapes and been asked: "Do you accept how the basket opens and closes? The side where the Shibas came in folds down, so all walk back the way they came."
137. Fire on an open basket closes it and shoots: "No, Fire should close the basket and shoot" (30 December 2026). The boss had been asked: "While the basket is open, Fire does nothing and a note says why. Is that right?" *How exactly it closes and shoots is a proposal in `rebuild-catapult`.*
138. A chosen skill or tool keeps its click, and Esc comes before a click that opens the basket: "Yes" (30 December 2026). The boss had been asked: "With a skill or tool selected, a click on the basket uses that skill or tool. You press Esc first to open the basket. Is that right?"
139. Calling the Shibas back makes the level too easy: "Yes" (30 December 2026). The boss had been asked: "Does calling the Shibas back make the level too easy?" *Decision 140 says what follows.*
140. Calling the Shibas back stays free for now and is judged again in the first real levels: "Keep it free for now, and judge it again in the first real levels, which have a goal and limited skills" (30 December 2026). The boss had been asked: "What should we do about calling the Shibas back being too easy?" *Nothing is built for it. No plan for these levels exists yet, so the check is in the list of what is still open below.*
141. The boss named 12 states of the Shibas from clips of the game, without words (30 December 2026). The boss had been asked: "What is the Shiba doing in each of the animations 1 to 12?" The second table below has the exact answers.
142. The picture of `walker.drown` waits until a Shiba has been under water for 0.7 seconds: "Yes, wait 0.7 seconds" (30 December 2026). The boss had been asked: "May the drowning picture wait until a Shiba has been under water for 0.7 seconds?" *This changes only the picture. The rule stays that a Shiba is lost after 5 seconds under water. The game waits 40 ticks, which is 0.67 seconds.*
143. The look and the motion of the Shibas are accepted, with work left: "Yes, but some animations need tweaking" (30 December 2026). The boss had been asked: "Do you like how these Shibas look and move?" *Which ones is in the answers of decision 141.*
144. The boss named the nine states that were drawn again, from new clips of the game without words (30 December 2026). The third table below has the exact answers.
145. A Shiba that could not be saved from the water stops paddling and sinks: "A: stops paddling, closes its eyes, sinks slowly" (30 December 2026). The boss had been shown three versions in motion. *Decision 17 stays: it asks for a gentle loss and does not say how the Shiba lies. The other two versions, one of them the curled-up Shiba from before, are not kept.*
146. The new Shibas are accepted, with these proportions: "Yes" (30 December 2026). The boss had been asked: "Do you accept the new Shibas, with these proportions?" *Before the answer the boss had been told that their look in a large crowd and by moonlight was not checked. So the crowd in play is not judged with these Shibas. It is something to watch in the first real levels.*
147. The new look may go to GitHub although it draws more slowly than its limit allows: "Yes, accept it and push" (30 December 2026). The boss had been asked: "May the new look go to GitHub although drawing takes 13 to 14% longer, over our limit of 10%?" *It went to `main` on the same day, with commit `d382d31`.*
148. The public documents may say that the producer is a bot working through Orca: "Yes, as written" (30 December 2026). The boss had been asked: "May the public documents say that the producer is a bot working through Orca?" *The sentences are in decision 100 and in `docs/studio.md`.*
149. The rules of the new catapult are finished: "Yes, the rules of the catapult are finished" (31 December 2026). The boss had played Fire on an open basket and been asked: "After playing: does Fire on an open basket feel right?" *This closes task 3.17 of `rebuild-catapult`. Its final pictures start now, and the boss judges them in the game.*
150. The final pictures of the new catapult are accepted: "Yes, accept them and push when all checks pass" (31 December 2026). The boss had been asked: "Do you accept the final pictures of the catapult?" *This closes task 4.5 of `rebuild-catapult`. It went to `main` on the same day, with commit `1399a5d`.*
151. The reflection of the island in the lake is repaired before that push: "Yes, repair it before the push" (31 December 2026). The boss had been asked: "The dark reflection of the clock tower island ends in a straight vertical edge on its right side. Should we repair it?" *The picture belongs to `repaint-quiet-valley`, which records the repair. Nothing else of the background changes.*
152. The reflection of the cliff is repaired too: "Yes, repair it with the next change to the pictures" (31 December 2026). The boss had been asked: "Should we repair the reflection of the cliff in the same way?" *This closes task 7.6 of `repaint-quiet-valley`.*
153. On the tool strip the number left is larger than the key: "Make them different: the number left larger, the key small" (31 December 2026). The boss had played `trial-swim` and been asked: "Each tag shows its key at the left and the number left at the right, both in the same small digits. How should they look?"
154. Clear all stays as built: "Yes" (31 December 2026). The boss had been asked: "Does Clear all feel right: one press explains, a second starts 3 seconds of countdown, a third stops it?"
155. A Shiba that cannot swim tires after 10 seconds: "Yes, 10 seconds" (31 December 2026). The boss had been asked: "A Shiba without the swimming skill tires in deep water after 10 seconds. Does that feel right?" *Decision 43 had said about 10 seconds. The number is settled now.*
156. While a Shiba with Soft landing sinks, "The scarf that it wears" holds it up (31 December 2026). The boss had played `trial-soft-landing` with three candidates for it. *The three other sets of walkers get something of their own: a beach cloth, a bell-flower and a cloak. This settles the picture of task 3.2 of `add-skills-and-supply`.*
157. Soft landing can be given to a Shiba that is already falling: "Clever, keep it" (31 December 2026). The question had been whether that feels clever or cheap.
158. A Shiba sinks at 60 cells per second below its open scarf: "Yes" (31 December 2026). The question had been whether that speed is right.
159. A heavy crate that falls onto a sinking Shiba can press it down and kill it: "Yes, a heavy crate stays dangerous" (31 December 2026).
160. A Shiba tunnels with its paws and digs down with a spade: "Yes, with the paws" (31 December 2026). The boss had played `trial-tunnel`. *The three other sets tunnel with their bare hands too. This settles the picture of task 4.2 of `add-skills-and-supply`.*
161. The icon of Tunnel, a small Shiba in a hole with many small dots, was hard to read at real size: "Draw it again, simpler" (31 December 2026).
162. A tunnelling Shiba moves at half of the walking speed: "Yes" (31 December 2026).
163. Shibas that follow closely turn round at the end of the unfinished passage and come back later: "Yes, as at any wall" (31 December 2026).
164. The new icon of Tunnel is a Shiba that scrapes at a hollowed wall: "The Shiba at a wall" (31 December 2026). The boss chose it from two new icons, shown beside the old one in the strip. *The other one was an arrow through a wall, which is not used.*

**Names of the icons.** On 30 December 2026 the boss named the icons of the new strip from a grey picture without labels, from left to right, upper row first: "a leaky bucket, dig, restart, catapult, swim, play, stop, stairs, hamburger menu, dunno, stop, home, pause". These are 13 names for 14 icons. *The producer's reading, not the boss's words: the 12th icon, one tick, was passed over, so "home" is Spawn and "pause" is Pause. Then:*

| Result | Icons |
|---|---|
| Recognised | Dig, start again, catapult, Swim, go on ("play"), menu, Block ("stop"), pause |
| The picture is understood and close to the meaning, so it stays | Pour ("a leaky bucket"), Bridge ("stairs") |
| Not recognised, drawn again (decision 114) | Crate ("stop"), Remove ("dunno") |
| Misleading, drawn again (decision 114) | Spawn ("home"): home is where the Shibas go, not where they come from |
| No name given, stays as it is | One tick |

**The answers of decision 126:**

| Number | State | The boss's words | The producer's reading, not the boss's words |
|---:|---|---|---|
| 1 | `walker.rescued` | "no idea" | Not recognised |
| 2 | `walker.drown` | "no idea" | Not recognised |
| 3 | `walker.bridge` | "building stairs" | Recognised |
| 4 | `walker.stand` | "standing" | Recognised |
| 5 | `walker.impact` | "sleeping" | Fits: a stopped Shiba settles down and waits |
| 6 | `walker.swim` | "swimming like a headless horseman" | Recognised, with a fault: the head does not belong to the body |
| 7 | `walker.walk` | "no idea" | Not recognised |
| 8 | `walker.block` | "guess it's blocking, but arms are weird" | Recognised, with a fault: the arms |
| 9 | `walker.fall` | "flying?" | Doubtful |
| 10 | `walker.recover` | "no idea" | Not recognised |
| 11 | `walker.tired` | "no idea" | Not recognised |
| 12 | `walker.dig` | "digging" | Recognised |
| 13 | `walker.lost-in-water` | "sleeping" | Fits, as number 5 |
| 14 | `walker.climb` | "climbing, but arms are weird" | Recognised, with a fault: the arms |
| 15 | `walker.thrown` | "no idea" | Not recognised |
| 16 | `walker.float` | "no idea" | Not recognised |

*Also the producer's reading: the style is accepted. A still picture hides motion and place, so the states that were not recognised are shown again in motion, in their real place, before any of them is redrawn.*

**The answers of decision 141:**

| Number | State | The boss's words | The producer's reading, not the boss's words |
|---:|---|---|---|
| 1 | `walker.thrown` | "flying" | Recognised |
| 2 | `walker.block` | "blocking the path" | Recognised, stays as it is |
| 3 | `walker.drown` | "trying to swim up, but proportions are weird" | Recognised, with a fault: the proportions |
| 4 | `walker.walk` | "walking" | Recognised, stays as it is |
| 5 | `walker.tired` | "dunno" | Not recognised |
| 6 | `walker.climb` | "climbing out of water, but again proportions are weird" | Recognised, with a fault: the proportions |
| 7 | `walker.fall` | "free falling, but again proportions are weird" | Recognised, with a fault: the proportions |
| 8 | `walker.float` | "dunno" | Not recognised |
| 9 | `walker.rescued` | "happy about being rescued, but again, proportions are weird" | Recognised, with a fault: the proportions |
| 10 | `walker.lost-in-water` | "drowning I guess, but curling up water is not how one drowns..." | Recognised, but the pose is wrong |
| 11 | `walker.recover` | "no idea" | Not recognised |
| 12 | `walker.swim` | "swimming, but proportions need a little tweak" | Recognised, with a small fault: the proportions |

*What "proportions are weird" means is the producer's reading too: the Shiba that walks and stands is a compact toy with a big head, a small round body and very short legs. In drowning, climbing, falling, being rescued and flying, its arms and legs are long tubes, longer than the body. The swimming body is stretched to about twice its length. The heads of the floating and the tired Shiba have become a box without a body.*

*How a Shiba is lost in the water was open after these answers: answer 10 contradicted the story, which said that it curls up as a dog sleeps. Decision 145 settles it.*

**The answers of decision 144:**

| Number | State | The boss's words | The producer's reading, not the boss's words |
|---:|---|---|---|
| 1 | `walker.climb` | "climbing out of the water" | Recognised |
| 2 | `walker.tired` | "drowning i guess" | Read as the next stage of the same danger. Accepted with decision 146, so it stays |
| 3 | `walker.rescued` | "happy about being saved" | Recognised |
| 4 | `walker.float` | "floating on water" | Recognised |
| 5 | `walker.drown` | "trying to swim up but blocked" | Recognised |
| 6 | `walker.fall` | "falling" | Recognised |
| 7 | `walker.recover` | "hit the ground, then standing up" | Recognised |
| 8 | `walker.swim` | "swimming" | Recognised |
| 9 | `walker.thrown` | "getting shot from the catapult" | Recognised |

**What the beta contains.** Draft of the producer, amended by decision 70 and otherwise **not objected to**. These points are not the boss's words:

- a first set of levels with a beginning, an end and a win screen;
- all ten skills, with limited numbers in the main levels;
- sound, menu, options and gamepads work;
- saved games survive updates (this one is also decision 68);
- it runs on Linux and on real Windows, at a speed that the boss accepts;
- three newcomers finish the first levels without help;
- a crash leaves a file that a player can send.

The full story stays after the beta in this draft.

Decisions 144 to 146 answer the last three questions of task 6.6 of `repaint-quiet-valley` on 30 December 2026. The quoted words of decision 145 are the option that the boss chose.

Decisions 141 to 143 answer three questions of task 6.6 of `repaint-quiet-valley` on 30 December 2026. The quoted words of decision 142 are the option that the boss chose. Decisions 136 to 140 are recorded with other work.

Decisions 133 to 135 answer the three questions of task 5.5 of `repaint-quiet-valley` on 30 December 2026. The quoted words of decisions 134 and 135 are the options that the boss chose.

Decisions 129 to 132 answer four questions about the background of the new look on 30 December 2026. The quoted words of decisions 130 to 132 are the options that the boss chose.

Decisions 126 to 128 answer the three questions of task 6.6 of `repaint-quiet-valley` on 30 December 2026.

Decisions 118 to 120 answer three questions about the ground of the new look on 30 December 2026.

Decisions 115 and 116 answer the two questions of task 6.2 of `repaint-quiet-valley` on 30 December 2026. The quoted words are the options that the boss chose.

Decisions 112 to 114 answer questions about the tool strip on 30 December 2026. The quoted words of decision 114 are the options that the boss chose.

Decisions 107 to 111 answer five questions about the plan for the new look on 29 December 2026. The quoted words are the options that the boss chose.

Decisions 73 to 75 answer three questions of the producer on 23 December 2026: "yes to all".

Decisions 61 to 67 answer seven questions of the producer on 23 December 2026: "Yes to all".

Decisions 55 to 57 answer three questions of the producer on the same day: "Approved, we'll tweak when necessary".

Decision 51 answers a question of the producer on the same day: "Yes". Decisions 47 to 49 answer three questions of the producer on the same day: "yes to all three, go ahead". Decisions 42 to 46 answer six questions of the producer: "yes to all, go with your recommendations".

The boss also expects a supply of tools in main levels and a tool that clears all walkers. `docs/tools.md` has the proposals. The OpenSpec change `add-skills-and-supply` covers both.


For texts while the game loads, the boss named a collection of jokes as inspiration: <https://gist.github.com/blackfyre/277508c376efa85c4a3c669564b64043>. Many of its lines quote films and other games, so the game needs lines of its own.

Still open: whether the player ever learns who is awake in the tower (decision 132), whether calling the Shibas back makes the first real levels too easy, which is judged when these levels exist (decision 140), a full name check, which has not been done (decision 121), and the pictures of the necromancer mode. Also open: whether the boss confirms the seven points of the draft for the beta, and when it comes.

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
4. The level is won when enough walkers reach the exit. Walkers can die by a hard impact (decision 39) or by drowning. Being crushed is an earlier proposal that is not built.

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

The new props of the other three worlds are approved with their changes (decision 111).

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

Names, art, sound and levels are original, except the letters on the pages of the TrimUI Smart Pro tests (decision 81). Nothing is copied from the Lemmings games, and their name does not appear in the title, branding or player-facing text. This is a project rule, not legal advice.
