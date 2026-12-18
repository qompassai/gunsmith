---
name: local-vfx-ice
description: >-
  Ice and frost as one visual language for 3D skill effects: frost grown as a real dendritic tree from a seed and baked into a distance field the shader reveals by arrival time, faceted ice spikes ray-traced against their own half-space planes, shattering into convex pieces that tumble and rest, freezing mist marched in banks, and diamond dust. Trigger when authoring frost novas, ice spikes or walls, glacial eruptions, shattering ice, blizzards or frozen ground for an estate title.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# VFX — Ice Language

Frost is grown once and drawn by its arrival time; ice is traced
against its own planes; the air is marched where the cold pools.
Sibling languages: `local-vfx-lightning` (family head — shared
clock, composite, impact frames), `local-vfx-fire`,
`local-vfx-water-crystal`.

## The mechanism (estate formulation)

- **Grow the frost, then let the shader reveal it.** A small
  diffusion-limited growth runs once on the CPU from a seed point:
  stems, barbs and sub-barbs advance as events in one time-ordered
  queue, so whichever tip reaches a patch first claims it and later
  tips stop against it — competition is what makes it read as frost
  rather than a painted fern. Every segment carries the time the
  front reached it. The tree is baked once into a distance field;
  the ground shader draws hairline feathers by comparing that
  arrival time with the frost clock, with a bright tip, rime,
  crystal glints and a contact shadow. Nothing is re-rolled or
  scrolled: the pattern *grows*. This growth-to-distance-field step
  is the most algorithmically distinctive mechanism in the family —
  keep it a named, separately testable stage.
- **Ice is a convex hull you can trace exactly.** Each spike is a
  set of half-space planes (sides, tip facets, chips, base) clipped
  from a cube. The fragment shader refracts into the hull, finds the
  exit plane in closed form (Snell), reflects internally while total
  internal reflection holds, absorbs by path length (Beer–Lambert
  blue), and samples a mip-mapped copy of the world pass for what is
  seen through it. Trapped bubbles and a fracture network live
  inside the same plane set.
- **Cracks and shatter use the same planes.** A spike cracks along
  visible planes and shatters along exactly the planes the viewer
  watched crack. Pieces are rigid bodies that keep their hull
  vertices, so the lowest corner is known each substep; an impulse
  with friction lands each piece, and when it slows it tips onto the
  face nearest the ground — nothing ends balanced on a point,
  floating, or sunk.
- **Mist is a ray march in banks, not cards.** Each bank is a
  wind-stretched ellipsoid marched over its own span at reduced
  resolution, with domain-warped fibres advected in two crossfaded
  phases so it churns in place and parts around the ice. Keep a
  mist-only debug view; it is how the banks get calibrated.
- **One wind field moves everything.** A column vortex (foot
  inflow, core lift, top outflow, S-shaped axis) drives the blizzard
  powder on helical strands, the flakes, the streamers and the
  mist's rotation.
- **Spikes erupt along the frost line.** Spike placement reads the
  grown tree's spine (position, arrival time, direction), so the
  eruption front and the frost front agree; each spike rises when
  the eruption clock passes its scheduled time.

## Family discipline

Shared with the sibling languages (see `local-vfx-lightning` for
the canonical statement): one effect clock (holds and ramps move
every layer together), one composite with a shared half-resolution
distortion buffer, impact frame after tone mapping, OE-1b fence on
all flashing. Ice-specific: anti-aliasing runs only on pixels the
ice pass marks — a general MSAA resolve on a half-float target is
a named garbage failure.

## Workflow

1. Grow the frost field for the scene's ground area from the
   brief's seed point, direction and reach; bake and inspect the
   distance field alone before any ice exists.
2. Place spikes on the spine; build the obstacle map the mist and
   snow read.
3. Add mist banks, the column, diamond dust; calibrate in the
   mist-only view.
4. Shatter test: every spike's pieces must come to rest on faces.
5. Verify growth reads at playing distance: freeze the frost clock
   at several arrival times and confirm the front is legible in
   stills.

## Validation

A future lane proves this procedure by: (a) growing a frost field
from a fixed seed twice and diffing the baked distance fields —
growth is deterministic, so they must be byte-identical; (b)
checking the competition invariant directly: no two segments claim
the same patch, and arrival times are monotone along every stem;
(c) shattering a spike and asserting every piece terminates resting
on a face (no point-balanced, floating or sunk pieces over N
trials); (d) confirming spikes erupt in spine order as the eruption
clock advances. A failure names the stage (growth, bake, tracing,
rest) that under-specifies the mechanism.

## Provenance

Adapted clean-room from the technique `ice-frost-skill-vfx` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills). The mechanism was re-derived in
estate terms (deterministic seeded growth, native render surface);
no source code, shader text or prose was carried over.
