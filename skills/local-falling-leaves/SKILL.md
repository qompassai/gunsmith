---
name: local-falling-leaves
description: >-
  Falling leaves, petals, blossom or ash that read as leaves rather than confetti: each leaf tumbles on its own axis (face, edge, face again) and its sideways slip is driven by that same tumble, ninety degrees out of phase; both faces are baked and differ; density is set by band area, not count; recycling is ahead of the camera in 3D and across the viewport in 2D. Trigger when an ambient-life scene needs drifting foliage, petals or snowfall shapes with a recognisable silhouette.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Falling Leaves (tumble→slip coupling)

Make the falling thing read as a leaf. Reach for
`local-ambient-life` for generic motes and atmosphere; reach for
this when the shape has to be recognisable — autumn maple, sakura
petals, blossom, ash, shaped snowfall. The mechanism is one
coupling ambient-life did not previously state, plus the budgeting
discipline around it.

## Build the tumble first

Turn each leaf about its own long axis so it shows its face, thins
to nothing edge-on, then opens out on the other side. **That instant
of near-disappearance is what the eye reads as "leaf."** A sprite
that only spins in the picture plane reads as confetti, a coin or a
paper scrap, however good the artwork is.

- Drive two axes, not one: `roll` turns the leaf within the picture
  plane; `spin` turns it through the plane (in 2D, a horizontal
  scale that crosses zero). Each leaf gets its own rate for both.
- In 3D, instance **quads, never point sprites** — a point sprite
  always faces the camera, can never turn away, and can never go
  edge-on. That single constraint decides the whole implementation.

## Couple the slip to the tumble

Drive lateral motion from the same angle as the tumble, ninety
degrees out of phase: `x += sin(spin) · slip · dt`. A leaf slides
sideways when it knifes through the air edge-on and stalls when it
presents its face flat. Do **not** put an independent sine on `x` —
it reads as wind or as an easing bug. The coupling costs one term
and is what makes the path look aerodynamic.

## Bake both faces

Bake two sprites per colour and pick by the sign of the tumble. The
back is duller and paler than the front. Without this the leaf reads
as a flat cut-out spinning; with it, as a solid object with a front
and a back. It is the cheapest realism in the system.

## Vary every parameter per leaf

Fall speed, tumble rate, roll rate, slip amount, phase, scale and
opacity are randomised per leaf at spawn, from the frozen spec's
seed. Share any one of them and the field stops being leaves and
becomes a texture scrolling down the screen — the eye finds a common
rhythm in about two seconds.

## Recycling and density

- **2D:** recycle across the viewport — past the bottom respawns
  above the top at a new random x; wrap x as well, so wind does not
  empty one side.
- **3D:** recycle *ahead of the camera*, not around it. A band
  centred on the camera spends nearly all its volume behind and
  beside the frustum (on a narrow camera, a couple of hundred leaves
  put barely a dozen in frame); drop them into a disc hung down the
  camera's sight line and the same count appears several times over.
  Keep a far wrap as a backstop, well outside the fog, so nothing is
  seen to jump.
- **Density is set by band area, not by count.** On-screen density
  goes as count ÷ band area: halving the recycle radius quadruples
  on-screen density at the same count, while doubling the count
  doubles draw cost for the same gain. Tighten the band before
  raising the count. Scale the authored count by viewport area so a
  drift on desktop does not arrive as a blizzard on a phone.

## Layering and colour

Two or three layers, each with its own scale, speed, opacity and
blur: far (small, slow, faint, drawn first), mid (the body of the
effect), near (few, large, fast — optionally crossing **in front**
of foreground content; that crossing is the depth cue, so use two or
three leaves there, not a curtain). Sample each leaf's colour from a
small ramp and vary saturation per leaf — one red for every leaf is
the giveaway. Alpha-test rather than alpha-blend in 3D so leaves
sort correctly at any angle. If leaves self-illuminate in a dark
scene, drive green and blue to zero on emissive reds, or a
tone-mapped composite brings them back pink.

## Lifecycle

Pause when hidden or off-screen; reset the time base on resume and
clamp dt (≈1/30 s) so a stall does not teleport the field. Under
reduced motion, render one still, well-composed frame — do not
simply hide the leaves; the composition was designed with them in
it.

## Validation

A future lane proves this procedure by: (a) stepping a seeded field
twice and diffing captures (identical required); (b) measuring the
coupling directly from the step log — lateral velocity peaks where
the tumble crosses edge-on, not on an independent period; (c)
counting on-screen leaves before and after halving the recycle
radius at fixed count and confirming density rises ≈4×; (d)
checking the checklist: tumble crosses edge-on once per turn, front
and back faces differ, every parameter varies per leaf, 3D leaves
recycle ahead of the camera, a designed still under reduced motion.
A failure names the rule that under-specifies the field.

## Provenance

Adapted clean-room from the technique `falling-leaves` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills), re-derived as an ambient-life
mechanism for 2D plates and 3D scenes under frozen-spec
determinism; no source code or prose was carried over.
