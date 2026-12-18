---
name: local-particle-dissolve
description: >-
  A surface breaks into grains around a brush point and reassembles
  when the brush leaves: area-weighted surface sampling (cumulative
  area table, barycentric placement, stable per-grain seeds) and ONE
  erosion function evaluated at rest positions, shared by the solid
  pass and the point pass, so the solid clips and the grains fade over
  the same threshold; picking always against the intact mesh. Estate
  form replaces the pointer with the engine's picking (cursor, gaze,
  timeline driver) and the live loop with a frozen exposure parameter.
  Use for inspect/specimen surfaces in 3D scene authoring, reveal and
  examination interactions, or any surface that should shed and regrow
  material. Trigger keywords: particle dissolve, surface sampling,
  erosion function, grains, specimen inspect, brush dissolve.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  origin_lane: mengto-adapt-cluster-a-20261215
  content_label: sfw
---

# Particle Dissolve — one erosion function, two passes

## Provenance

Adapted clean-room from MengTo's `hover-particle-dissolve` (MengTo/
Skills, MIT, © 2026 Meng To; census of record
`~/workspace/mengto-census-lane-20261215/CENSUS.md`, 3d category,
ADAPT-CANDIDATE top-5 #3). The mechanism is renderer-agnostic math;
the estate formulation replaces the web pointer with engine picking
and the per-frame easing with a spec parameter, so a dissolve can be
authored, frozen and replayed like any other estate motion
(D-1397). No JavaScript carried over.

## The mechanism

Two ideas carry the whole effect:

1. **Area-weighted surface sampling.** Samples are distributed by
   triangle area — cumulative area table, triangle picked by weight,
   barycentric placement `[1−u, u(1−v), u·v]` with `u = sqrt(rand())`
   — so grain density is uniform per unit of surface, not per
   triangle. Each grain keeps its rest position, interpolated normal,
   sampled UV/colour where the asset is textured, and a **stable
   seed**. The buffer is rebuilt only when the model changes.
2. **One erosion function, shared.** The solid material and the point
   material evaluate the *same* erosion function at the *rest
   position*: exposure = a threshold on (distance to brush ÷ brush
   radius + a small continuous spatial noise). The solid clips where
   exposure passes the threshold; grains fade in over a narrow
   overlapping band around the same threshold. Because both passes
   read one function at one position set, the grains are exactly
   where the solid vanished — the silhouette survives inside the
   grain cloud, which is what makes the effect read as *this object*
   dissolving rather than a particle burst near it. Apply the same
   clipping to shadow/depth passes or the dissolved region keeps
   casting a whole shadow.

## Estate form

- The brush is an engine input, not a pointer: a picking ray (cursor,
  gaze, controller), a scripted point, or a timeline-driven position
  in the frozen spec. Convert the hit from world space into the
  coordinate system of the grain homes — mesh-local for a rigid
  model; for several meshes, transform all samples into one pivot
  space including each instance transform.
- Exposure is a parameter with an easing law, not a frame loop:
  ease brush movement at ≈16/s, exposure up at 7–8/s and down at
  3–4/s, all as `1 − exp(−rate·dt)` — asymmetric by design (grains
  leave eagerly, return reluctantly). In a frozen scene the exposure
  value at frame *n* is a pure function of the spec.
- **Picking is always against the intact mesh**, including where the
  solid has dissolved away. Picking against the eroded surface makes
  the brush target flicker and shrink as it works. Re-pick while the
  camera or model moves under a stationary brush.
- Grain travel, seeded: roughly 65% stay close, 26% drift a little,
  9% travel farther; a small outward normal offset plus a slow
  correlated flow; **all offsets multiplied by exposure**, so at
  exposure 0 every grain is exactly home and the surface is whole.
- Grain rendering: depth-tested point pass, soft point edges, a few
  warm highlights. Sample counts bounded per surface (source
  reference build: 36,000 reusable samples on a hero sculpture;
  start lower for small surfaces).
- Skinned or morphing models: apply the current pose to both the
  solid and the samples before evaluating the brush, or the grains
  dissolve a pose the solid is not in.
- Release conditions are part of the spec: brush leave, cancel, or
  model change releases the brush and exposure eases home. Reduced
  motion displays the intact model. Where the effect demonstrates a
  feature, an authored (non-pointer) preview path must exist.

## Rules, each with the failure it prevents

- One erosion function, evaluated at rest positions, in both passes
  — two functions, or world-position evaluation in one pass, and the
  grains drift off the silhouette as the model moves.
- Uniform-per-area sampling — per-triangle sampling starves large
  triangles and clumps grains on dense mesh regions.
- Stable seeds, buffer rebuilt only on model change — reseeding per
  frame makes grains teleport; the cloud boils instead of eroding.
- Offsets × exposure — unscaled offsets leave a permanent halo of
  displaced grains around a "restored" surface.
- Pick the intact mesh — else the target flickers at full exposure.

## Validation note (the gate a future lane runs)

No estate implementation exists yet. The proving lane implements the
sampler + shared erosion on one scene-authoring surface and passes:
(a) sampling uniformity — grain density per unit area equal within
tolerance across a mesh of deliberately uneven tessellation
(measured, not eyeballed); (b) silhouette conservation — at full
exposure the grain cloud's outline matches the intact mesh's outline
from the verdict camera within a named pixel tolerance; (c) the
source's interaction tests as spec cases: a real hit, an empty hole
(brush over a genuine gap erodes nothing), a long stationary brush,
a fast exit, re-entry from the opposite side; (d) exposure 0 ⇒ the
render is the intact surface, byte-identical to the no-dissolve
render (D-1397 twin-run). Verdict pack frames captioned by class.

## Borders

The sampling half (area-weighted, seeded) is reusable far beyond
this effect — scattering, stipple, specimen coverage — but those are
their own commissions; this skill owns the dissolve. Whole-surface
scan/reveal effects are the scan family (see the emissive-3D notes),
not erosion. Timer-based particle trails belong to game-feel juice;
this skill's emission is spatial, not temporal.
