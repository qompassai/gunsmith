---
name: local-ambient-life
description: >-
  Make every scene breathe: twinkling star/sparkle fields, drifting dust
  motes, flickering lights, floating debris, parallax drift, animated light
  beams, rotating rune rings, and day/night lighting grades. Trigger when
  the Owner says a scene feels dead, static, or empty — or wants that dense,
  lived-in 'Claude Dreaming' look.
metadata:
  category: animation-motion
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

## Technique inventory

| # | Technique | One-line mechanism | Video moment |
|---|-----------|--------------------|--------------|
| 1 | Twinkle field | Per-star random phase; alpha follows a sharpened sine (`^2.5`), some as 4-point sparkles | Night install scene |
| 2 | Dust motes | Slow wander (summed sines), wrap in a volume, additive faint | Attic light shafts |
| 3 | Light flicker | Value-noise modulation ±6% on lamp intensity; never a hard cut | Desk lamp, robot glow |
| 4 | Floating debris | Papers/leaves: sine float + slow tumble, phase-offset per item | Tumbling notes ~0:30 |
| 5 | Parallax drift | Far layers creep at 1–4 px/s; rates scale with depth | Dream landscapes |
| 6 | Light beams | Vertical additive shafts, noise-flickered, soft edges | Install ritual beams |
| 7 | Rune rings | 2–3 concentric rings rotating at different ω (some negative), alpha pulse | Magic circle floor |
| 8 | Glow pulse | Emissive sprites breathe scale 1.0↔1.08 + alpha | Robot aura, portal |
| 9 | Day/night grade | Global tint + light color lerped across scene time | Room darkening ~0:35 |

Mechanism detail and parameter ranges:
[references/techniques.md](references/techniques.md).
Concrete Bevy/Rust sketches: [references/bevy-notes.md](references/bevy-notes.md).

## Operating Rules

1. **Ambient never carries information.** If the player must notice
   it, it's UI or juice, not ambient — keep amplitudes below the
   attention threshold.
2. **Detune everything.** Same rate + same phase = marching ants.
   Randomize phase always; jitter rates ±20%.
3. **Additive for light, alpha for matter.** Glows, beams, sparkles
   use additive blending; dust and debris use normal alpha. Mixing
   them up makes light look like dirt.
4. **One system per class.** A single `twinkle_system` over N entities
   beats N timers. Ambient scales by count, not by code paths.
5. **Respect reduced motion.** Provide a global ambient-scale factor
   (0 = off); gameplay must survive at 0.
6. **Never write to a game repo as part of this skill.** Deliver
   technique guidance and sketches; integration is a separate
   authorized task.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
