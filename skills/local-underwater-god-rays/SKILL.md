---
name: local-underwater-god-rays
description: >-
  Volumetric underwater light shafts for estate 3D scenes: one drifting
  swell field sampled across the sun direction and integrated along
  every view ray at half resolution, so shafts are parallel columns in
  the world that converge on the sun, parallax against swimmers, and
  carry caustic streaks — plus the rippled surface underside and the
  same shaft light dappling bodies that cross the beams. Use for
  underwater scenes, oceans seen from below, reefs, wrecks, aquariums,
  schools of fish, or any scene where light must come down through
  water. Trigger keywords: underwater god rays, light shafts, caustics,
  sun through water, volumetric beams, dapple.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  origin_lane: mengto-adapt-cluster-a-20261215
  content_label: sfw
---

# Underwater God Rays — one swell field, marched along the ray

## Provenance

Adapted clean-room from MengTo's `3d-underwater-god-rays` (MengTo/
Skills, MIT, © 2026 Meng To; census of record
`~/workspace/mengto-census-lane-20261215/CENSUS.md`, 3d category,
ADAPT-CANDIDATE). Mechanism and measured constants restated as estate
procedure for the native render surfaces; no JavaScript carried over.
Serves `local-emissive-3d` scenes (moving light as the subject) and
underwater environments under `local-environments`.

## The mechanism

**Sample one drifting swell field across the sun direction, and
integrate it along every view ray.** Each point in the water is lit
by the swell value at its position measured perpendicular to the sun,
so the shafts are parallel columns in the world: they converge on the
sun the way rails converge on a vanishing point, and they slide past
swimmers when the camera moves. Paint the same shafts in screen
space and they stay locked to the lens — that is the failure this
mechanism exists to prevent.

## The field

One swell field, shared by every consumer (shaft march, surface
underside, dapple): 4 sines along directions (.86, .51), (−.42, .91),
(.13, −.99), (−.97, −.24) at scale ×1, 1.23, 0.87, 1.41; drift 0.29,
0.24, 0.19, 0.15 rad/s; domain warp 0.62. Sampled across the sun at
scale 1.3 (main period ≈ 4.8 world units against a ~22-unit frame at
the subject in the source scene).

Shaping law: `focus = smoothstep(−0.05, 1, swell)²`, faded by
`exp(−0.012 · distance to the surface along the sun)`. **Shape the
swell into sparse peaks, not ridges** — `1 − |swell|` makes a web of
thin sheets, and a ray crossing many sheets averages them into flat
haze (source A/B: the ridge web raised mean water brightness 20% and
halved column contrast, 0.247 → 0.118).

## The march

- Half-resolution HalfFloat buffer, single-sampled (the march is
  soft; MSAA buys nothing), upsampled with a 4-tap tent at ½ texel.
- 26 steps, `t = 4 + 50·f²` (f = step fraction), weight
  `exp(−0.06t)·(0.08 + f)`, normalised by the weight sum.
  **Start the march 4 units out**: starting at 1.5 units let a shaft
  passing over the camera fill a quarter of the frame with one bright
  wedge; the exponential weight makes near samples smear least, so
  they hold the beam edges.
- Per-pixel jitter is stable interleaved gradient noise, never
  temporal noise — a held frame must not crawl.
- **Merge into the sun's glow**: `total = mix(total, 0.16, μ^28)`,
  μ = ray·sun. Looking straight up one column, the integral is a
  single swell value; without the merge, a camera between shafts sees
  a dark hole on the sun.
- Phase/Henyey-Greenstein-style terms: `0.7 + 1.1μ^5 + 0.9μ^40`;
  below-horizon rays scaled by `mix(0.45, 1, smoothstep(−0.45, 0.35,
  ray.y))`.
- Gain (0.16, 0.40, 0.47) × 3.6, linear HDR, tone-mapped once at the
  end. **Judge gain on the composed frame, not the raw canvas** —
  source: 2.2 looked right on canvas and showed almost nothing in the
  composed page; 3.6 survived composition.

## The caustic web lives inside the march

The swell again at ×2.6 spatial scale and 1.35× speed, shaped
`(1 − |s|)^5`; light = focus × (0.45 + 0.9·web). Sampled at full
resolution outside the march, the web reads as a pool floor painted
over the water; inside the 26-step march it becomes fine streaks
running along each beam.

## The surface underside

A plane at the surface height: network `(1 − |swell(1.15s, 1.6t)|)^8
·0.75 + (1 − |swell(2.19s, 2.1t)|)^10 ·0.55`; fog `exp(−0.028d)`;
detail faded by `1 − smoothstep(0.35, 1.6, 0.9·|fwidth(s)|)` so it
never aliases; the sun ray bent by 0.018 × the ripple slope before
the sun is drawn, so the sun wobbles through the ripples.

## Dapple: the same light on bodies

Any body lit by the sun underwater multiplies its sun key by
`0.62 + 1.5 · shaftLight(worldPosition, time)` from the same field —
a fish crossing a beam brightens and dims past it. One field, three
consumers (march, underside, dapple); a second field for any of them
is a defect, because the beams and the dappling would disagree.

## Composition discipline

- **Turn down any uniform glow already in the frame.** The source's
  corona and screen-space ray pass lit the top of the frame evenly;
  the shafts read only after the corona was halved and the radial
  pass cut from 0.82 to 0.25, so the shafts carry the light and the
  gaps stay dark.
- **Lift the sun above the top edge for full-frame beams.** At 21°
  the sun sits in frame: the convergence point is a glow and the
  beams are short. Between 30° and 44° it clears the top edge and the
  beams fan down the whole frame.
- Declare each uniform once per shader; a duplicate declaration is a
  compile error and the material silently draws nothing.
- Step the simulation at a fixed rate (source: 30 fps, step capped
  0.1 s); under reduced motion hold t = 0 and re-render only on
  change; reset the frame clock on visibility return so the first
  frame back does not integrate the whole pause.

## Validation note (the gate a future lane runs)

No estate implementation exists yet. The proving lane implements the
pass on one render surface and passes the source's verify list as
verdict-pack items, with controls that must trip: orbit ⇒ shafts
slide against the swimmers and still converge on the sun (screen-
space painting fails this); ridge-web shaping on ⇒ water turns to
haze (control); caustic web sampled outside the march ⇒ pool-floor
artefact (control); look straight at the sun ⇒ no dark hole; sweep
sun 21° → 44° ⇒ convergence leaves the top edge, beams lengthen; a
body crossing a beam brightens then dims. Twin-render determinism at
a frozen frame index (D-1397); frames captioned by class, Owner's
eye on finished-class frames.

## Borders

Sun shafts **in air** cut by roofs and foliage are a different tool —
screen-space radial march over an occlusion mask; that mechanism is
filed as a note for `local-emissive-3d` in
`~/workspace/mengto-adapt-cluster-a-20261215/notes/notes-for-emissive-3d.md`.
The ocean surface seen from above is `local-ocean-water`. Authored
shaft planes through one interior window belong to the scene's
lighting rig (see the wood-lighting note in the scene-authoring
notes), not this volumetric pass.
