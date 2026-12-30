# The wind-up Shibas

Status: 22 December 2026. **Confirmed** by the boss: the Shiba is the walker in every world for now. Also **confirmed**, by "Yes to all" on the same day: who they are, the gentler loss, the longer landing picture, the new picture for a loss in the water in every walker set, and a softer symbol for the counter. The word for the counter, "Stopped", is **confirmed** too, by "yes to all five".

## Who they are

- Wind-up Shiba Inus from Toymaker's Bench, each with a key on its back. The toymaker winds them every evening, and it is the best part of the day.
- They follow because they love the toymaker. No order was given, and none was needed.
- **Why nobody can steer them:** their noses are down on a trail. A nose on a trail does not look for cliffs, and does not take advice.
- **Why they do dig, build and block:** never explained.
- They are brave, cheerful and not very clever about water. A text may smile at their plan, never at their worth.

## When the spring stops

**What the player should feel:** "Oh no, little one", then "I will do better", and later, at the end, relief. Not disgust, not guilt and not a joke at the Shiba's expense.

**What it must say in one glance:** this one is out of the level. It must not look like a rest, a block or a Shiba that is about to get up.

**Never:** flattening, breaking, loose parts, springs flying out, a cry, a look at the player, or limp limbs.

The pixel artist decides how to draw what follows.

### After a hard landing

This replaces the flattened traveller of `walker.impact`, in the same five frames:

1. It lands on its bottom, legs out, in a puff of dust. Surprised, not hurt.
2. It sits up. The key makes one more slow turn.
3. The ears go down and the head sinks.
4. It lies down with its chin on its front paws.
5. Its eyes close and the key stands still. The picture then fades out.

- **Difference from getting up:** `walker.recover` starts lying and ends standing. This starts high and ends low. The two must not share a pose.
- **Difference from blocking:** a blocking Shiba stands wide and faces the player. This one is low, from the side, chin on its paws.
- **Timing.** The contract gives each of the five frames 15 ticks. That is 75 in all, a second and a quarter, so sitting and lying down can be read. Before, it was 5 ticks for each, which suited only a flattening. The boss approved the longer time, and it applies to every walker set. The simulation has already removed the walker, so only the picture takes longer.

### In the water

Two moments, which must look different:

- **Still in time** (`walker.drown`, four frames in a loop): it paddles upwards with all four paws, cheeks full, eyes on the surface, and bubbles rise. Busy and stubborn, not in panic. It says: this one can still be saved.
- **Lost:** the paddling stops. Its eyes close, its paws fold against its chest and it sinks slowly. The key stands still, one last bubble rises and it fades out. The boss chose this on 30 December 2026 (decision 145 in `docs/game-brief.md`).

**The second moment has its own picture,** `walker.lost-in-water`, with three frames of 25 ticks each, in every walker set. `walker.impact` stands on ground, so it would look wrong in the middle of a lake. The boss approved the new picture.

### Afterwards

- The Shiba fades and does not stay in the level. A resting Shiba left behind could be mistaken for one that blocks.
- The ending shows that it was fetched. The ones from the lake come home wrapped in towels.

## The counter

- The word is **Stopped**. It stands beside a crescent moon, the symbol of this count. It is true for a spring, clear, gentle and easy to translate.
- The rule and the count do not change: the walker dies under the rules, and is counted as lost. Names inside the code and the files, such as `lost`, stay.
- `openspec/specs/level-view/` says how the tool strip shows it.
