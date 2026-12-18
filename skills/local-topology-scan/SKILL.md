---
name: local-topology-scan
description: >-
  Reveal geometry with a scan sampled from the mesh's actual topology: dots and wireframe travel across the surface, driven by one signed distance field, before the solid resolves — for city survey pulses, staged construction reveals and character handoffs. Trigger when a scene, district or character should be disclosed by a scan rather than a fade or a screen-space effect.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Topology Scan Reveal

A scan reads as a measurement of the thing itself because it is
one: the dots and edges come from the mesh's own topology, and a
single signed distance drives every pass, its sign telling each
pass which side has been scanned. Screen-space sweeps are the named
failure — they slide over the silhouette instead of travelling the
surface. Serves 3D scene authoring reveals and emissive-3D scenes
(`local-3d-scene-authoring`, `local-emissive-3d`).

## Choose the scanner's space first

- **World-latched** (district pulse, construction site): the scan
  stays where it was triggered even as the camera moves.
- **Body-attached** (character handoff): the scan stays attached to
  the turning body, drawn with the same skinning/idle deformation as
  the body, so a turning sleeve and its dots agree.

## The cage

Build one coarse cage per part or separate island: cluster packed
vertices into cells, average their positions, and connect cells
**only along source triangle edges**. Draw the representative
positions as points and the returned pairs as lines. Start around
48 cells per character height (or per district block) and refine
where features need it (fingers, faces). Cache the cage per asset.
For a quantized source, cluster in the original integer units and
convert afterwards.

## The front

- **Character handoff:** a bottom-to-top front over ~1.2 s, eased
  from below the soles to above the crown in a shared stage space
  (soles at 0, crowns at 1 for both parties). A useful field is
  `field(p) = p.y + 0.05·p.x + 0.01·sin(18·p.z)`; let
  `d = front − field`. Show the incoming opaque material where
  `d > gap`, the outgoing where `d < −gap` (start: gap ≈ 0.02 body
  heights), and the cage inside the gap, dots carried slightly ahead
  of the edges. Keep the current body fully visible until the next
  mesh and its maps are drawable; a selection token discards stale
  loads; under reduced motion, commit the ready mesh directly.
- **District survey:** latch the trigger position. Use
  `behind = radius − distance(worldPos, origin)` — XZ distance for a
  cylindrical street survey, so rooftops light at the same time as
  the pavement. The same distance drives building edges, road
  markings and construction materials, under an envelope with a
  short lead and a longer trail. Keep the occupied city solid and
  add the survey light *over* its existing material. Long
  unsegmented faces get a procedural grid in local surface
  coordinates.
- **Construction:** show the planned cage first, then bring in
  physical parts in build order, each with a stored final transform,
  so triggering twice yields the same final structure. Collision and
  route availability stay in sync with the intended game state.

## Render discipline

Write opaque surfaces to depth first; draw overlays depth-tested
with depth writes off and a small bias for coplanar edges; feather
point sprites; cull or attenuate back-facing samples; restore
renderer state afterwards. Verify the ring stays fixed in the scene
while the camera turns and moves.

## Validation

A future lane proves this procedure by: (a) running a handoff and a
district pulse from a fixed seed twice and diffing stepped captures
(identical required); (b) asserting the cage invariant directly —
every cage edge corresponds to a source triangle edge, and cage
vertices are cell averages; (c) orbiting behind the subject at
front-midpoint and confirming the band wraps the silhouette with
restrained density around the eyes; (d) retriggering after
completion and confirming resource counts return to baseline (no
leak across repeated triggers), plus the reduced-motion direct
commit. A failure names the stage (cage, field, staging) that
under-specifies the reveal.

## Provenance

Adapted clean-room from the technique `build-point-cloud-scan` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills), re-derived for the estate's
native scene surfaces under frozen-spec determinism; no source
code or prose was carried over. The wireframe-scan, survey-scan,
dot-grid and project-scan siblings in the same collection were
censused as STUDY and fold into this skill's family notes (see the
adaptation record).
