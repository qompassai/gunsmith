---
name: local-interactive-topography
description: >-
  Dressed data surfaces from one reproducible height field: thin
  elevation contours (marching-triangles line extraction or the GPU
  fract-level stroke) and a raised relief view shaded from the SAME
  heights, so plan and relief can never disagree; localised highlight
  within a soft radius; and a press-triggered seismic wave — a
  distance-timed impulse front over seeded grains that advance, crest,
  recoil and settle back to their exact rest positions. Use for
  map-like surfaces, timeline atlases, topographic backdrops, museum /
  briefing surfaces in 3D scene authoring, or any scene that shows
  terrain as data. Trigger keywords: topography, contours, isolines,
  relief map, height field, seismic wave, dressed data surface.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  origin_lane: mengto-adapt-cluster-a-20261215
  content_label: sfw
---

# Interactive Topography — draw the land once, use it three ways

## Provenance

Adapted clean-room from MengTo's `interactive-topography` (MengTo/
Skills, MIT, © 2026 Meng To; census of record
`~/workspace/mengto-census-lane-20261215/CENSUS.md`, 3d category,
ADAPT-CANDIDATE). Estate formulation: the height field is a frozen
data record; the web hover/press bindings become engine inputs or
timeline events; the seismic wave is a deterministic function of
(origin, frame) so it freezes and replays exactly (D-1397).

## The mechanism

**One height field, three readings.** Define a height function over
map coordinates — a few broad ridges, inlets and valleys before fine
displacement — sample a regular grid once and cache it. Contours,
relief shading and the wave all read that one grid. The plan view and
the relief view are the same land; a surface whose contours and
relief come from different data is a defect by construction. When
working from measured elevations, preserve the units and state the
actual contour interval; generated terrain is labelled illustrative.

## Contours

Two equivalent constructions; pick per surface:

- **Line extraction (vector/canvas):** intersect each grid triangle
  with the equal-elevation levels, linearly interpolating each
  crossing along its edge. Triangulate every cell consistently —
  inconsistent diagonals create ambiguous four-edge saddle cases and
  the lines break. Batch segments by elevation; lines must stay
  continuous across adjacent faces.
- **GPU stroke:** `level = elevation / interval`,
  `d = abs(fract(level + 0.5) − 0.5)`, antialias with
  `fwidth(level)`. Start near 0.5–0.7 px for minor contours and
  0.9–1.1 px for every fifth (index) contour; calibrate at both 1×
  and 2× pixel density.

## The two views

- **Plan (history/atlas view).** Routes, stations and labels stay
  distinguishable from the minor contours. Selection state (a year,
  a station) is driven from one index — the selected station, label
  emphasis and descriptive copy all read it, so they cannot disagree.
  Within a soft pointer/brush radius, brighten existing lines or
  raise the field slightly, easing back on exit. Selection must be
  operable without a pointer (keyboard in the source; any engine
  input in estate form). Labels stay aligned when camera, aspect or
  selection changes.
- **Relief (field view).** Project the same grid into a raised
  relief; shade slopes with a low raking light; draw isolines from
  the same heights the mesh uses. A quieter contour field continues
  across the surrounding section so the relief sits in a landscape,
  not on a card. Callouts over the map keep their own input; the map
  never swallows it.

## The seismic wave

On a trigger (press in the source; an authored event in estate
form): capture the origin in normalised surface coordinates; set the
maximum radius to the distance to the farthest corner; advance a
wavefront past that corner over ~1.5 s. Each seeded background grain
derives its arrival time from its distance to the origin, takes a
short outward impulse at the crest and a smaller recoil immediately
behind it, then fades and **settles at its original position** — the
wave is a pure displacement field over rest positions, so the end
state is the start state exactly. A new trigger restarts the wave at
its own origin. Cache the static map; a pulse redraws only the
moving layer.

Reduced motion: the map and selection stay fully available with the
pulse disabled.

## Rules, each with the failure it prevents

- One grid for contours, relief and wave — three samplings of one
  function drift apart; one cached grid cannot.
- Consistent cell triangulation — inconsistent diagonals break
  contour continuity at saddles.
- Index contours every fifth, heavier — an unweighted contour field
  is unreadable as data.
- Wave displacements settle to zero net offset — an impulse field
  that does not settle permanently scars the surface it dressed.
- Selection from one index — station, label and copy driven
  separately disagree under exactly the interactions the surface
  exists for.

## Validation note (the gate a future lane runs)

No estate implementation exists yet. The proving lane: build one
height-field record and pass — (a) contour continuity: extracted
lines unbroken across a grid containing deliberate saddle cells;
(b) plan/relief agreement: a named summit's contour nest and relief
peak coincide within one grid cell; (c) wave determinism: at the
final frame the surface is byte-identical to the pre-wave surface
(D-1397), and a mid-wave frame at a fixed index reproduces exactly;
(d) the source's review list as cases: trigger near a corner,
selection without a pointer, an empty hover, a resize, a second
trigger during the wave. Frames captioned by class.

## Borders

This skill dresses *data* surfaces — maps, atlases, relief. Terrain
you stand a subject in is `local-polar-landscape`; terrain as a
game level is scene authoring's level work. The wave is a surface
event, not a transition; scene-change burns and dissolves live in
dream transitions and `local-particle-dissolve` respectively.
