---
name: local-ambient-life
description: >-
  Make every scene breathe: twinkling star/sparkle fields, drifting dust
  motes, flickering lights, floating debris, parallax drift, animated light
  beams, rotating rune rings, and day/night lighting grades. Trigger when
  the Owner says a scene feels dead, static, or empty — or wants that dense,
  lived-in 'Claude Dreaming' look.
content_label: sfw
---



# Ambient Life

The core lesson of *Claude Dreaming* (Dream in Code, "Claude 5.5 Opus
creates a small 2D/3D video with code"): **no pixel is ever perfectly
still.** The attic scene (~0:12) has bobbing dust, a flickering lamp,
floating papers, and twinkling window light all at once; the install
ritual (~1:02) layers pulsing beams, counter-rotating rune rings, and a
star field; the room visibly grades from day to night (~0:35). Detail is
density of *independent slow motion*, not density of art.

Plain-English version: players read "alive" from five or six things
drifting, flickering, and twinkling at different rates. Add the ambient
layer before adding more props — motion is cheaper than art and reads
richer.

## Workflow

1. **Audit the stillness.** Screenshot the scene, list everything that
   never moves. Every entry is a candidate — lights, background,
   particles, UI chrome.
2. **Assign each candidate a rate class:** twinkle (0.5–3 Hz),
   drift (5–30 s period), flicker (noise, no fixed period), grade
   (scene-length). No two same-class items share a phase or rate.
3. **Layer far → near:** background drift slowest and dimmest,
   foreground sparkles fastest and brightest. Depth comes from rate
   and brightness gradients, not just parallax offsets.
4. **Budget it:** cap counts (stars, motes, debris) and use one
   shared system per class. Ambient must be near-free or it isn't
   ambient.
5. **Verify with the squint test at phone scale.** Mute the game
   audio, watch 10 seconds: if your eye never rests on one moving
   thing, the balance is right. If one element dominates, halve its
   amplitude.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-ambient-life/SKILL.md (~1073 est. tokens)
- references/background-procedures.md — 3504 bytes
- references/bevy-notes.md — 5818 bytes
- references/techniques.md — 5148 bytes
- skill.yaml — 535 bytes
