---
name: local-dream-transitions
description: >-
  Move between scenes like a dream: particle-bloom opens, cross-dissolves through light or particle wash, iris wipes, match-cuts on motion peaks, and 2D-to-3D (or art-shift) dream transitions. Trigger when the Owner wants scene changes — level transitions, dream sequences, menu-to-game — that feel crafted instead of a hard cut.
metadata:
  category: animation-motion
  content_label: sfw
---

# Dream Transitions

*Claude Dreaming* (Dream in Code, "Claude 5.5 Opus creates a small
2D/3D video with code") changes scenes the way dreams change: the film
opens from black on a single particle bloom (~0:02), pixel-art rooms
dissolve into painterly 3D dream-worlds (~1:32), and cuts land on motion
peaks so the eye never catches the edit. The rule: **a transition is a
tiny story — departure, passage, arrival — told in 0.5–1.5 seconds.**

Plain-English version: hard cuts are fine for information, but "detailed"
comes from transitions with a middle. Give the cut a breath — a bloom, a
wash of particles, a flash — and two unrelated scenes feel like one
continuous dream.

## Workflow

1. **Name the emotional direction.** Into a dream (soften, bloom,
   slow down) or out of one (sharpen, snap, speed up)? The direction
   picks the technique.
2. **Pick the passage (the middle 300–600 ms).** This is the whole
   skill — departure and arrival are just fades. Choose from the
   inventory by direction and budget.
3. **Match the cut.** If either scene has strong motion, cut at its
   peak (jump apex, impact frame, camera whip). Matched motion hides
   edits better than any effect.
4. **Bridge the audio.** The transition reads 50% through sound —
   a swell under the bloom, a cut of ambience at the snap. (Coordinate
   with whoever owns audio; don't ship silent transitions.)
5. **Verify the round trip.** Watch A→B→A. A transition that only
   works in one direction will betray you the first time the player
   goes back.

## Technique inventory

| # | Technique | One-line mechanism | Video moment |
|---|-----------|--------------------|--------------|
| 1 | Particle-bloom open | Single bright mote → expanding spark burst → scene fades up through it | Opening ~0:02 |
| 2 | Wash dissolve | Outgoing scene blurs/darkens into a particle wash; incoming resolves out of it | Into the 3D dream ~1:32 |
| 3 | Light-flash cut | 2–4 frame near-white flash masks a hard cut; flash decays exponentially — **HELD under OE-1b (see Operating Rule 7); not a standing technique** | 2D↔3D shifts |
| 4 | Iris wipe | Circular mask contracts to a point (out) / expands from a point (in) | Scene punctuation |
| 5 | Match cut on motion | Cut at matched velocity/position across the edit | Dream-sequence edits |
| 6 | Push/slide with parallax | Scenes slide past at different layer rates, incoming decelerates in | Menu → game |
| 7 | Scale-punch through | Brief 1.0→1.06 camera punch under the flash sells the "passage" | Heavy transitions |
| 8 | Particle handoff | A distinctive particle stream (petals, sparks) exits scene A and the same stream opens scene B | Continuous-dream feel |

Mechanism detail and timing numbers:
[references/techniques.md](references/techniques.md).
Concrete Bevy/Rust sketches: [references/bevy-notes.md](references/bevy-notes.md).

## Operating Rules

1. **Total transition budget: 0.5–1.5 s.** Shorter is a cut with
   delusions; longer is a loading screen. Menus get the short end,
   dream sequences the long end.
2. **One passage at a time.** Bloom + wash + flash + punch = mud.
   Pick the passage, support it with at most one accent.
3. **Never transition on a still frame.** If nothing moves, add a
   200 ms anticipation (camera nudge, subject hop) before the cut —
   stillness makes every edit visible.
4. **The flash is a mask, not an effect.** Its job is hiding the
   seam; if viewers remember the flash, it was too long or too hot.
5. **Keep gameplay state frozen mid-transition.** No timers, no
   input, no physics stepping while the passage plays — or the
   arrival lies about where things are.
6. **Never write to a game repo as part of this skill.** Deliver
   technique guidance and sketches; integration is a separate
   authorized task.
7. **OE-1b fence — the flash forms are held (D-785).** OE-1b
   SAFETY HOLD (the Owner, 2026-11-03, D-785): dynamic-stage
   transitions must be slower (epilepsy/seizure risk);
   persona-batch and dynamic-stage landings are held until
   slower, flicker-free clips pass the Owner's eye. The
   light-flash cut (inventory #3) and its double-flash variant
   are rapid near-white fullscreen luminance flashes — exactly
   the shape `local-review-ui-motion`'s OE-1b override Blocks
   automatically ("any rapid luminance flashing or strobing
   pattern is an automatic Block, in any surface"), and that
   gate cannot Approve a dynamic-stage transition. Status:
   **held** — do not prescribe, build, or ship a flash-form
   transition unless it first passes that gate and the
   Owner's eye under OE-1b. The compliant passage for the
   same job is a slower, flicker-free form already in this
   inventory: the wash dissolve (#2) or the particle handoff
   (#8), which mask the cut without a luminance flash.
   (Fence added 2026-12-01, U-MEDIA, per A-MEDIA D-C1.)
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
