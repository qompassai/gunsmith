---
name: local-vfx-lightning
description: >-
  Lightning and energy as one visual language for 3D skill effects, and the family head for the estate elemental VFX languages: channel trees (trunk, forks of forks, hair branchlets) that reach out as stepped leaders, flare on connect, hold, and fade through afterglow; a plasma orb with internal arcs; ground strikes crawling along the floor's own cracks; and the shared discipline — one effect clock, one composite, one distortion buffer, ink impact frames with hit-stop and a capped flash rate. Trigger when authoring lightning skills, energy orbs, chain lightning, ground strikes or air bursts for an estate title.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# VFX — Lightning Language (family head)

Lightning is a tree that reaches, connects, and remembers its shape
while it fades. This skill is also the canonical statement of the
discipline the whole elemental family shares — `local-vfx-fire`,
`local-vfx-ice` and `local-vfx-water-crystal` reuse its clock,
composite, impact frames and flash limiter; when the siblings
disagree with this file, this file governs the shared parts.

## The mechanism (estate formulation)

- **One clock.** Lightning re-rolls on the effect clock; a hit-stop
  hold freezes it; a time ramp slows it. A 0.1 s hold therefore stops
  sparks, smoke, rings and lightning in the same frame. Every layer
  of every elemental effect in a scene reads this one clock — never
  wall time.
- **One composite.** Every layer that bends the air (haze, pressure
  fronts, refraction rings) writes a signed screen offset into one
  shared half-resolution distortion buffer. The composite reads
  colour through that offset, adds bloom and tone maps **once**, and
  only then draws the impact frame on top — so a negative flash
  inverts the finished image rather than one layer.
- **Lightning is a tree of strips in one point ring.** A bolt is a
  trunk, its forks, their forks and hair branchlets. All points live
  in one ring buffer sized by a point budget, so thousands of twigs
  fit. Points of bolts anchored to a moving source are stored
  relative to that source, with the anchor as a uniform — buffers
  change only when the lightning re-rolls (30 Hz on the effect
  clock), not every frame the source moves.
- **Lightning has a life, drawn in the shader.** Every vertex
  carries the time its leader reaches it, so a channel grows out
  from its origin (forks from their junctions) in 30–90 ms on the
  lightning's own clock, flares as the return stroke connects, holds
  its shape for a few ticks, and fades through an afterglow. The
  ground flashes when the leader *arrives*, not when it starts.
- **Ground strikes crawl along the floor's own cracks.** A strike
  that lands follows the ground's crack network rather than drawing
  a free decal — the path comes from the surface's own data.
- **The orb carries its own shadow.** A dark teardrop is drawn
  behind the plasma orb, and ribbons and billows leave from the
  orb's back. Wherever the source goes, the shadow follows; nothing
  is emitted from a body you cannot see. Internal arcs re-roll
  inside the orb on the same tree mechanism, at orb scale.
- **Impact frames are ink, capped.** An impact draws a jagged ink
  inversion (dark ink on warm paper) with speed lines, an axial
  shake and a small lens bend — after tone mapping, per the
  composite rule. **OE-1b fence:** inversions are capped at 3 per
  second, then a dim; any rapid luminance flashing must pass the
  OE-1b gate of record and the Owner's eye (see
  `local-game-feel-juice` rule 5). The cap is a ceiling, not a
  target.

## Starting numbers

| Item | Value |
|---|---|
| Leader growth | 30–90 ms per channel, on the lightning clock |
| Re-roll rate | 30 Hz, effect clock only |
| Hold | 0.08–0.1 s freezes all layers |
| Flash cap | ≤3 inversions/s, then dim to 0.32 |
| Distortion buffer | half resolution, shared by all bending layers |

## Workflow

1. Name the beats (charge/orb → cast → strike → aftermath) and the
   anchors (orb, hand, ground point) before any geometry.
2. Build the tree generator with a seeded re-roll; verify growth,
   flare, hold and afterglow as separate phases in a test scene.
3. Wire the shared clock/composite if the scene does not have them
   yet; sibling languages plug into the same pair.
4. Add ground-crack crawling and impact frames last; check the
   flash rate against the cap with a worst-case cast loop.

## Validation

A future lane proves this procedure by: (a) twin-rendering a
fixed-step strike sequence twice from one seed and diffing —
identical frames required; (b) asserting the leader-arrival
invariant from the vertex data: no vertex renders before its
arrival time, and the ground flash frame equals the arrival frame;
(c) running a 0.1 s hold mid-strike and confirming every layer
freezes in the same frame; (d) counting inversions over a 10 s
worst-case cast loop and confirming the ≤3/s cap with the dim
after. A failure names the shared discipline (clock, composite,
tree, cap) that under-specifies the mechanism.

## Provenance

Adapted clean-room from the technique `lightning-energy-skill-vfx`
in MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills). The mechanism and the family
discipline were re-derived in estate terms (frozen-spec
determinism, native render surface, OE-1b fence); no source code,
shader text or prose was carried over.
