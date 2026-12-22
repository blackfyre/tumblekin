# The wind-up Shibas

Status: 22 December 2026. **Confirmed** by the boss: the Shiba is the walker in every world for now. Also **confirmed**, by "Yes to all" on the same day: who they are, the gentler loss, the longer landing picture, the new picture for a loss in the water in every walker set, and a softer symbol for the counter. Still a **Proposal**: the word for the counter.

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
- **Timing.** The contract gives each of the five frames 5 ticks. That is 25 in all, less than half a second. That suits a flattening, but is too quick for sitting and lying down to be read. The boss approved a longer time. It needs a change to the contract, and applies to every walker set. The simulation has already removed the walker, so only the picture gets longer.

### In the water

Two moments, which must look different:

- **Still in time** (`walker.drown`, four frames in a loop): it paddles upwards with all four paws, cheeks full, eyes on the surface, and bubbles rise. Busy and stubborn, not in panic. It says: this one can still be saved.
- **Lost:** the paddling stops. It curls up, nose under tail, as a dog sleeps. The key stands still, one last bubble rises and it fades out.

**There is no picture for the second moment.** The contract has none, and `walker.impact` stands on ground, so it would look wrong in the middle of a lake. The boss approved one new walker picture, in every set. It needs a change to the asset contract.

### Afterwards

- The Shiba fades and does not stay in the level. A resting Shiba left behind could be mistaken for one that blocks.
- The ending shows that it was fetched. The ones from the lake come home wrapped in towels.

## The counter

The rule and the count do not change: the walker dies under the rules, and is counted as lost.

| Proposal | For | Against |
|---|---|---|
| **Stopped** (recommended) | True for a spring, clear, gentle, easy to translate | Could be read as "standing still", as a blocking Shiba does |
| Waiting | The warmest, and it points to the ending | Could be read as "not yet in the level" |
| Lost | The clearest | Could mean that it lost its way. The story says that nobody is lost |

- The strip shows symbols, not words, and the symbol for this count is a red cross. A cross says "dead". The boss approved a softer one. A resting shape would fit the story, but the symbol is shared by all walker sets and later ones have no key. The artist decides its form.
- Labels in the interface belong to the gameplay programmer, so the word is only a suggestion.
