---
name: local-paper-cinder-transition
description: >-
  A burn transition class for the dream-transitions catalogue: one composite pass over a frozen old frame and a live new scene, where a ragged ember front — bright beading thread, luminous ember gradient, torn porous charcoal — sweeps the frame on the timeline clock and the new scene is revealed live behind it. Trigger when a scene or chapter change should be eaten by a line of fire rather than faded, slid or dissolved.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Paper Cinder Transition

A page does not fade into the next one; it is eaten by a line of
fire. This is the burn class the dream-transitions catalogue lacked
(it has bloom, dissolve, iris, match-cut — no burn). It extends
`local-dream-transitions`; the catalogue's other classes and the
one-clock discipline (D-1397) still govern. For a burn that is a
loading ornament rather than a scene change, this is the wrong
tool.

## The mechanism

**One composite pass decides, per pixel, whether it belongs to the
frozen old frame (ahead of the line), to the burning zone (the
line), or to the live new scene (behind it), from a single signed
distance to a noisy front.** Remove any of the three layers and it
stops reading as fire: no frozen frame and the old scene keeps
moving under the flame; no live scene and the reveal is a still; no
pixel-true distance and the edge is a soft blotch.

```
xc     = signed distance to the front, in pixels (+ ahead, − burnt)
reveal = clamp(0.5 − xc/aa, 0, 1)        // new scene from the front back, cut to the pixel
col    = mix(frozen, live, reveal)
col    = mix(col, charcoal, bed × pores) // torn, porous char band, alpha-masked
col   += flame(xc) + charGlow(xc)        // additive thread, ember zone, tight glow
```

## Rules, each tied to the failure it prevents

- **Frozen old frame, live new scene — never a cross-fade.**
  Snapshot the outgoing scene once (clock frozen) at transition
  start; keep rendering the incoming scene live behind the line.
- **Measure the front in pixels, not field units.** Convert the
  level set by its own gradient, or the flame's width varies with
  the noise's lean for no reason. Take the slope by finite
  differences a few px apart, never by screen-space derivatives of
  the baked noise (per-texel constant slopes stripe the band).
- **The ember zone is a continuous luminous gradient,** graded by a
  heat variable: deep red at the torn lip, orange, gold, hot gold at
  the front. Keep hot colours gold, never cream — a pale yellow
  reads cream at full heat and khaki dimmed; a dim stretch goes
  *down the ramp*, it is not just darker.
- **The front is a bright thread that beads and pinches**
  (≈0.7–5 px, width modulated by noise along the edge), with a
  tight glow only. An even stroke reads as neon; a wide halo reads
  as fog.
- **It must visibly move, even mid-sweep.** Heat pulses run along
  the edge in both directions, with flicker, drifting beads and
  small licking tongues on the front. Judge the burn in a real-time
  held clip — stills hide all of this.
- **Alpha-mask the char; it is not a flat slab.** A band (~26 px
  plus front slack) that crumbles off the live scene along a torn
  far edge, pores opening as it ages. Never ring the pores with a
  glowing rim (rims join into one drawn contour). Take the char's
  edge from the **broad** front field — a fine-noise edge cuts loose
  islands of char floating on the new frame.
- **Scorch ahead of the flame in one continuous darkening**
  (20–40 px reach, tan → dark brown, reach varied by noise).
  Separate scorch steps draw outlines that copy the flame.
- **Bake the noise; do not stack fbm per pixel.** One tileable baked
  texture carries the broad/ridged/gradient fields; per-pixel fbm
  is the whole cost of the pass. Skip the noise entirely outside
  the band's reach (frozen frame ahead, live scene behind).
- **Scissor and shrink the live scene in transit.** Render it only
  behind the line plus a margin, at ~0.75 scale while the front
  moves (the composite stays full size — the edge is what the eye
  reads); after a short rest, cross-fade to the full-size scene so
  the sharpness step is never seen. Text on the live side is drawn
  at full size in the composite.
- **Sweep from the side the incoming words sit.** A chapter whose
  text is on the right is burned in from the right; going backward
  uses the target's side too.
- **Seed every burn.** The seed picks the broad bays up the frame,
  their depth and lean, so two burns are never the same silhouette —
  and, under the frozen spec, the same seed always gives the same
  burn.

## Constants (starting values)

| Item | Value |
|---|---|
| Duration | 3.0 s default; 1.5–5 s all read |
| Band half width | ≈0.215 screen heights |
| Char bed | ≈26 px, crust 3–6 px |
| Ember zone | 12–66 px, widening with heat and age |
| Heat shimmer | ≈1.8 px, only within ~18 px of the front |
| Live scene in transit | 0.75 scale, ~150 ms rest, 0.3 s cross-fade to full |

## Reduced motion

No burn. Render the designed still of each scene at a fixed time
and cross-fade the frozen and live frames. Controls stay live.

## Validation

A future lane proves this procedure by: (a) running one seeded burn
through the deterministic stepper twice and diffing (identical
required), and a second seed confirming a different silhouette;
(b) planting each named failure (cross-faded old scene, derivative
slope, fine-noise char edge, rimmed pores) and confirming the named
defect appears, then restoring; (c) judging a real-time held clip —
not stills — for the moving-heat requirement; (d) confirming the
reduced-motion path cross-fades stills with no burn. A failure
names the rule that under-specifies the pass.

## Provenance

Adapted clean-room from the technique `paper-cinder-transition` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills), re-derived as one composite pass
in the estate transition stack under the timeline clock; no GLSL
or prose was carried over. Ramp constants are starting values in
linear HDR, to be re-measured on estate scenes.
