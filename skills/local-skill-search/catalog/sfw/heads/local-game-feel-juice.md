---
name: local-game-feel-juice
description: >-
  Add game-feel juice that makes 2D animation feel detailed and alive: the eight cheap techniques — anticipation, overshoot, particles, flash, shake, tumbling debris, hit-stop, warp streaks — layered over existing sprites in the 200 milliseconds around an event. None of them needs new art; they are motion, timing, and particles.
content_label: sfw
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
---



# Game-Feel Juice

The eight cheap techniques that make animation read as "detailed."
The reference is *Claude Dreaming* (Dream in Code, "Claude 5.5 Opus creates
a small 2D/3D video with code"): its LEVEL UP fanfare (~1:05), the
tumbling hate-comment cards (~0:30), and the warp tunnel (~3:26) are all
built from the list below. None of them needs new art — they are motion,
timing, and particles layered over existing sprites.

Plain-English version: detail is not more drawings. It is what happens in
the 200 milliseconds around an event — the anticipation before, the
overshoot after, the particles, the flash, the shake. Add those and a
static sprite feels alive.

## Workflow

1. **Pick the event, not the effect.** Name the game moment first
   (level complete, splice fused, outage starts, button pressed). Juice
   without an event is noise.
2. **Choose 2–4 techniques from the inventory** that fit the event's
   emotional weight. A small UI tap gets a scale pop; a level win gets
   the full fanfare stack (flash + burst + hop + shake).
3. **Set the timing skeleton first:** anticipation (wind up) →
   action (fast, 80–150 ms) → overshoot → settle. Most "floaty" or
   "cheap" feeling comes from missing anticipation, not from bad art.
4. **Layer particles last**, tuned to the palette of the scene
   (see references/techniques.md for spawn math and parameter ranges).
5. **Verify on the real target** (phone screen for Light Show): juice
   that reads at 27" can vanish at 6". Record a capture and watch it
   at phone scale before calling it done.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-game-feel-juice/SKILL.md (~1461 est. tokens)
- references/bevy-notes.md — 6072 bytes
- references/techniques.md — 7414 bytes
- skill.yaml — 626 bytes
