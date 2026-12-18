---
name: local-vfx-water-crystal
description: >-
  Water and crystal as one visual language for 3D skill effects: a ray-marched water orb that refracts the frame with an inverted horizon, beaded stream ropes, a whipping lash ending in a torn splash crown, crystals traced against their own half-space planes with dispersion and a climbing resonance band, shattering into Voronoi shards that fall and rest on a heightfield, caustics, and moon-glitter on tidal flats. Trigger when authoring water skills, crystal skills, splash/lash effects or shattering crystals for an estate title.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# VFX — Water & Crystal Language

Water is what it bends and what it mirrors; crystal is light caught
between planes. Sibling languages: `local-vfx-lightning` (family
head — shared clock, composite, impact frames), `local-vfx-fire`,
`local-vfx-ice`.

## The mechanism (estate formulation)

- **Clear water has no colour of its own.** Every water surface
  (orb, streams, splash) refracts a copy of the frame drawn behind
  it, reflects the sky and the lights with Fresnel, and is tinted
  only by its path length (Beer–Lambert). Its look comes from silver
  rims, a dark edge on the unlit side, and sharp highlights of small
  bright sources — never scaled down by the nominal ~2% reflectance.
  A tinted-body shortcut is the named "painted glass" failure; keep
  a failure switch for it.
- **Surfaces evolve in place.** The orb is a sphere-traced field:
  free-drop oscillation modes ride on springs, capillary rings run
  over it, and a warp field drifts *through* its noise. Nothing
  turns rigidly and nothing scrolls (the sliding-texture switch
  shows that failure). Streams are beaded ropes whose ripples move
  with the flow; a lash whips and ends in a torn splash crown.
- **Crystals are their own planes.** Each crystal is a convex hull
  clipped from half-spaces. The fragment shader traces the ray
  inside against those same planes in closed form, so back facets,
  total internal reflection, dispersion and edges show inside the
  stone. A resonance band climbs the crystal as it charges.
- **Shatter is Voronoi, rest is on the heightfield.** Crystals
  shatter into Voronoi shards that fall and come to rest on the
  scene heightfield — the same terrain data the renderer draws, so
  shards and drops land on the surface that is drawn, never through
  it.
- **The ground is a place, not a texture.** A heightfield of wet
  rock banks stands out of one flat water plane. Where the rock is
  below the plane it is the pool floor seen through water. A
  half-resolution mirror pass (oblique-clipped reflected camera)
  puts rock, orb, streams, crystals and drops into the pools; the
  light source arrives as a glitter column of micro-facet glints;
  caustics play where water shallows.

## Family discipline

Shared with the sibling languages (canonical statement in
`local-vfx-lightning`): one effect clock, one composite with a
shared half-resolution distortion buffer (refraction-only pressure
fronts write there), impact frame after tone mapping, OE-1b fence
on all flashing. Water-specific: the vignette sits *before* the
tone curve in this language, so highlights still clip — do not
"fix" this to match the other languages without a verdict capture.

## Workflow

1. Build the terrain/pool ground first; the orb, streams and shards
   all read it.
2. Orb next: sphere-traced field, spring modes, capillary rings;
   verify no rigid rotation and no scrolling with the failure
   switch.
3. Streams and lash; then crystals with their plane sets and the
   resonance band.
4. Shatter test on the real heightfield; glitter and caustics last.

## Validation

A future lane proves this procedure by: (a) twin-rendering a
fixed-step orb + stream sequence twice from one seed and diffing —
identical frames required; (b) flipping the painted-glass failure
switch and confirming the crystal loses its internal facets, then
restoring; (c) shattering N crystals and asserting every shard
terminates resting on the heightfield (none sunk, none floating);
(d) confirming the mirror pass contains the orb and crystals
(reflection census by object id). A failure names the stage (field,
tracing, shatter, mirror) that under-specifies the mechanism.

## Provenance

Adapted clean-room from the technique `water-crystal-skill-vfx` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills). The mechanism was re-derived in
estate terms (frozen-spec determinism, native render surface); no
source code, shader text or prose was carried over.
