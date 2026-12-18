---
name: local-vfx-fire
description: >-
  Fire and smoke as one visual language for 3D skill effects: ray-marched flame volumes whose turbulence rises with buoyancy instead of scrolling, a temperature field that drives colour, occlusion and soot, smoke lit only by the fire that made it, embers cooling on a curl field, and a world-space heat map the ground remembers. Trigger when authoring fireballs, flame walls, fire whirls, burning ground, wildfire fronts, smoke columns or smouldering aftermath for an estate title.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# VFX — Fire Language

Fire is a field that rises, cools and lights the world; smoke is what
the fire lights. Every fire effect in an estate title is built from
this one language, never as a one-off shader. Sibling languages:
`local-vfx-lightning` (the family head — it owns the shared clock,
composite and impact-frame discipline), `local-vfx-ice`,
`local-vfx-water-crystal`. Readability/telegraph rules still come
from `local-game-feel-juice` and the title's VFX budget.

## The mechanism (estate formulation)

- **One flame field, three shapes.** Every flame is a ray march
  through a signed field: a profile (plume from a source disc, wall
  along an arc, teardrop ball) minus distance from its axis, displaced
  by noise. Density is a narrow band of the field, so tongues get
  crisp edges and islands above the tips read as detached licks that
  go out.
- **Buoyancy, not scrolling.** The noise height coordinate is
  `y0·ln(1 + h/y0)` minus time: features leave the root slowly and
  accelerate and stretch as they climb. A scrolled texture sliding
  over a flame is the named failure mode — keep a failure switch for
  it in every test scene.
- **Temperature drives everything.** One temperature per sample picks
  the colour from the ramp, decides what hides the background (only
  hot gas does) and where soot absorbs (only a burst's cooling gas).
  The hottest gas along a ray shows through the cooler skin. Blue
  stays well under red in the ramp so highlights roll to warm
  yellow-white, never cream. A blue root band, when wanted, is
  *replaced* at the skin, never added (added blue + orange reads
  pink).
- **Detail is band-limited to the buffer.** Flames march into their
  own reduced-resolution target; every noise octave fades out before
  it gets finer than a few pixels of that target at the sample's
  distance. Detail the buffer cannot hold aliases into a mosaic.
- **One light set for everything.** A small fixed pool of firelights
  (flashes take slot 0; flames and stage lights claim the rest)
  lights ground, smoke and haze. Energy swells fast (τ ≈ 0.09 s) and
  settles slowly (τ ≈ 0.38 s), so firelight breathes and never
  strobes.
- **Smoke is premultiplied "over", lit only by the fire.** Instanced
  camera-facing sprites, sorted far to near, lit per corner by the
  firelight pool. Three kinds: billow (cauliflower lobes for bursts),
  curtain (thin streaked sheet off a fire front), wisp (fibrous
  strands off small fires). A burst's cooling smoke carries ragged
  hot cracks that fade over its life. The additive-smoke look is the
  named grey-haze failure.
- **The ground remembers.** A world-space heat map accumulates
  lasting patches that cool as e^(−t/τ) and leave a burn mark;
  burning fronts re-assert their band each frame, ragged and
  interrupted — never a clean fuse line. Ground detail (needles,
  cracks, pockets) smoulders and breathes where heat passes.
- **Embers cool on a curl field.** Sparks drift on an analytic curl
  field, cool white → orange → red along a fixed ramp, and a cooled
  spark may fall as an ash flake. Pools are fixed-size and
  pre-allocated (sparks, smoke sprites, flames, glints).

## Shapes and starting numbers

| Shape | Notes |
|---|---|
| Plume | Splits into ~6 tongues round the source, each 0.45–1.2 × height |
| Arc / wall | Sectors with partition-of-unity shoulders applied to each sector's *light*, not its density; clumps leave ~⅓ of the front as gaps; tongue cells 6–30 cm, tips pointed, licks detach on a 1.2–2 Hz cycle |
| Ball | Teardrop held flame; grows in over ~1.6 s with a slow breathe |
| Whirl | Helical sheets, funnel waist at ~¼ height, S-bend, blue root; temperature falls with height so it burns hot most of the way up |

March discipline: cheap bounds first (cylinder clip, skip-ahead,
top cut), and **every bound fades the gas before it cuts it**.
Bloom threshold stays high (≈2.2 linear) — a low threshold softens
every flame into glow.

## Family discipline (shared with the sibling languages)

- One effect clock per scene: a hit-stop hold freezes flames, smoke,
  embers, haze and lights together; a time ramp slows them together.
- One composite: heat haze and pressure fronts write signed offsets
  into one half-resolution distortion buffer; bloom and tone mapping
  happen once; the ink impact frame draws *after* tone mapping.
- **OE-1b fence applies:** impact-frame inversions are capped (the
  source discipline is ≤3 flashes/s, then a dim) and any rapid
  luminance flashing must pass the OE-1b gate of record and the
  Owner's eye, exactly as in `local-game-feel-juice` rule 5. When in
  doubt, carry the beat in a non-flash channel.
- Failure-mode switches are part of the deliverable: every test scene
  ships toggles for the named failures (scrolled noise, additive
  smoke, low bloom threshold) so a reviewer can see the difference.

## Workflow

1. Cut the brief into beats (held flame → thrown front → whirl →
   burst → smoulder). Each beat names its shapes, lights claimed,
   heat left behind.
2. Build shapes from the one flame field; never write a second
   flame shader for a new shape.
3. Wire smoke kinds and ember pools per beat; ease every size and
   intensity through its own curve — nothing pops on a beat change.
4. Verify with the failure switches on and off, at playing distance
   and at phone scale.

## Validation

A future lane proves this procedure by: (a) building the five-beat
test scene (held ball, rolling arc front, whirl, burst with ring,
smoulder) in the estate 3D render surface from this skill alone;
(b) twin-rendering a fixed-step capture twice and diffing — the
frozen-spec pipeline must produce identical frames; (c) flipping
each failure-mode switch and confirming the named failure appears
(scrolled texture visibly slides, additive smoke reads as grey
haze), then restoring; (d) confirming a 0.1 s hold freezes every
layer in the same frame. Any step failing names the section above
that under-specifies the mechanism.

## Provenance

Adapted clean-room from the technique `fire-smoke-skill-vfx` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills). The mechanism was re-derived in
estate terms (frozen-spec determinism, native render surface,
OE-1b fence); no source code, shader text or prose was carried
over. Shipped parameter values are cited as starting numbers, to
be re-measured on estate scenes.
