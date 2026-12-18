---
name: local-ocean-water
description: >-
  Open-ocean water for estate 3D scenes: a deep-water Gerstner spectrum
  (ocean-spec/1) shaded per pixel from its analytic derivatives, each wave
  faded at its own pixel footprint, Jacobian crest foam, Fresnel sky
  reflection plus a half-resolution planar pass, HDR sun glitter,
  subsurface crest light, Kelvin wakes and buoyancy queries that invert
  the same spectrum the renderer draws — plus the sheltered-water
  (harbour) variant: depth-aware planar reflections, rain rings,
  four-probe hull flotation and turn-following wake trails. Use when a
  torogao/lumen scene, WebGL/WebGPU output, or verdict still needs a sea,
  a horizon, a harbour, boats that float, or water that stays sharp from
  2 m above the waves to the horizon. Trigger keywords: ocean, Gerstner,
  sea state, foam, wake, buoyancy, harbour water, planar reflection.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  origin_lane: mengto-adapt-cluster-a-20261215
  content_label: sfw
---

# Ocean Water — one spectrum, shaded per pixel, queried by hulls

## Provenance

Adapted clean-room from MengTo's `3d-ultra-realistic-water` and
`3d-harbour-water` skills (MengTo/Skills, MIT, © 2026 Meng To;
census of record `~/workspace/mengto-census-lane-20261215/CENSUS.md`,
3d category, verdicts ADAPT-CANDIDATE top-5 #1 and STUDY-fold). The
mechanisms and their measured constants are restated here as estate
procedure for the native render surfaces (torogao-render3d, the
WebGL/WebGPU output lane); no JavaScript is carried over. Where the
source is a live web scene, the estate form is a frozen spec: the
spectrum, sea state and wake field are data; time enters through the
scene clock only.

## The mechanism

**Shade the sea per pixel from the analytic derivatives of a deep-water
Gerstner sum, and fade each wave out once its wavelength falls below
the pixel footprint.** Per-pixel derivatives keep glitter and foam
sharp on a mesh whose triangles are tens of metres wide at the
horizon; the footprint fade stops the far sea boiling into moiré.
One spectrum serves three consumers — the vertex displacement, the
fragment normal/foam, and the CPU buoyancy query — so what floats is
what is drawn.

## The spec — `ocean-spec/1`

A scene that carries water declares:

- `spectrum`: 4–16 Gerstner components, each `{ wavelength, amplitude,
  heading_offset_deg, steepness_q }`, derived from a wind heading and a
  sea-state scalar. Reference spectrum that shipped in the source:
  8 waves, wavelengths 78 → 3.1 m (×0.63 per step), amplitudes
  0.8 → 0.02 m, headings 0, +23, −17, +38, −31, +12, −49, +64° off the
  wind, Q 0.17 → 0.03. Deep-water dispersion `ω = √(g·k)` — never a
  free per-wave speed.
- `steepness_cap`: ΣQ over the spectrum **must stay below 1** (the
  source caps at 0.95). Raising sea state raises amplitude; steepness
  is capped separately. Past ΣQ ≈ 1 the Jacobian goes negative, the
  surface folds through itself, and foam saturates into flat slabs.
- `body`: deep colour and scatter colour, linear HDR (reference deep
  (0.006, 0.03, 0.048), scatter (0.035, 0.3, 0.27)).
- `foam`: crest threshold on the Jacobian plus a thresholded lattice
  pattern (see Rules).
- `wake` (optional): per-vessel trail field parameters.
- `haze`: the sky's own horizon-haze function, shared by reference —
  the water fogs into the same function the sky draws, never a flat
  fog colour (a flat colour matches the sky only on the sun side and
  leaves a hard line everywhere else).

Grid: exponential rings centred under the camera,
`r = 11.92·(e^(0.033·i) − 1)`, ~210 rings × 400 segments reaching
~12 km; ring spacing `0.033·(r + 12)`. A static estate scene may bake
the ring grid into the scene document; a moving camera rebases the
floating origin (source: every 1200 m, shifting ship, wake, particles,
camera and spectrum origin together).

## Workflow

1. **Author the spectrum as data.** Wind heading + sea state in the
   scene document; components derived deterministically. Wrap wave
   phases to [0, 2π) on the CPU in float64, *including* the
   floating-origin term — a shader fed raw time degrades its `sin()`
   argument within the hour (ω·t passes 16,000 rad for a 3 m wave).
2. **Displace in the vertex stage, shade in the fragment stage.**
   Normal per pixel: `normalize(cross(dP/dz, dP/dx))` from the analytic
   derivatives. Jacobian `J = dPdx.x·dPdz.z − dPdx.z·dPdz.x` drives
   crest foam. Interpolated vertex normals are a defect: past the near
   field the far sea turns into smooth streaks that follow the mesh
   rings and the glitter smears.
3. **Fade every wave at its own footprint, in both stages.**
   `fade = 1 − smoothstep(0.18·L, 0.5·L, footprint)`; vertex footprint
   ≈ 1.2 × ring spacing, pixel footprint ≈ 2 × (fwidth(x) + fwidth(z)).
   Source measurement with the fade off: far-band inter-frame flicker
   rose from 2.3 to 5.8 grey levels mean (95th percentile 5 → 23).
4. **Micro detail is a baked tile, not more waves.** A 512² tile of
   ~48 sines with integer wave vectors, amplitude ∝ |k|^−1.35, two
   octaves (≈19 m and ≈7.3 m, second rotated 90°), strength
   `0.4·e^(−d/500) + 0.08`. Scroll detail and foam textures with the
   floating-origin offset using the *same divisor as the sampling
   scale* — the source's own bug (sampling at /9 and /3.3, offsetting
   at /11 and /4.1) jumped the foam ~24 tiles at every rebase.
5. **Reflection in two parts.** Schlick Fresnel with water F0 = 0.02
   against a sky cube rendered from the scene's own sky (re-rendered
   on state change, source cadence 0.25 s), plus a half-resolution
   planar pass holding only the layer of objects that stand in the
   water; planar UV nudged by `N.xz · (0.06, 0.03) · clamp(30/d, 0.2, 1)`.
   **Clamp the reflection vector above the horizon:
   `R.y = abs(R.y) + 0.002`.** Unclamped, wave backs sample the sky
   cube's flat lower half and read as pale grey smears (3–4% of a
   grazing frame changed by up to 154 levels in the source A/B).
6. **Body and glitter.** Subsurface through crests: scatter ×
   toward-sun² × crest height × (0.35 + 4·(1 − N.y)). Glitter stays
   HDR for the bloom to catch: `pow(R·L, 90)·1.2 + pow(R·L, 12)·0.06 +
   pow(R·L, 1400)·40` in sun colour. Render into a HalfFloat target;
   tone-map once (ACES) in the composite. The analytic specular draws
   the sun's path; keep the sun disc out of the sky cube.
7. **Foam stays lacy.** Threshold a Worley-style lattice by a mask:
   crest `smoothstep(0.6, 0.28, J)`; `foam = smoothstep(1 − m, 1.2 − m,
   pattern·0.88 + m·0.22)`; foam gone by ~1600 m. A foam mask without
   the lattice threshold saturates into flat white slabs on crests.
8. **Buoyancy queries invert the rendered spectrum.** Gerstner waves
   displace points sideways (up to ~4.5 m in the reference sea), so
   `height(x, z)` first inverts the horizontal displacement with 4
   fixed-point steps, then reads y. Reading `disp(x, z).y` directly
   was off 0.15 m mean, 1.17 m worst on steep crests (20,000 samples);
   after 4 inversion steps the worst horizontal miss is 0.18 m. Any
   floating body queries this function and no other.
9. **Wakes.** A half-float trail field (~512² over ~380 m) trailing
   the vessel: Kelvin arm offset `1.2 + 0.35·a` (atan 0.35 ≈ 19.3°),
   arm decay ~115 m, stern wash ~170 m, calm slick ~260 m.

## Sheltered water — the harbour variant

For quays, canals and night harbours the open-ocean form is wrong;
the load-bearing differences (folded from the source's harbour skill):

- **Depth-aware planar reflection.** Render the reflected scene once
  with a depth texture; unproject the depth sample through the
  reflected camera's inverse view-projection, measure the true path
  from water to reflected geometry, bend that path around the local
  wave normal, and limit the UV offset by path length. A piling
  touching the water gets almost no offset; a far sign breaks across
  a much longer path. A constant UV offset is the named failure: the
  sign slides across the whole surface.
- **Every glint has an emitter.** Extra specular glints name a real
  light's position, colour, power and approximate radius (source cap:
  8). Compare the slope required to reflect each lamp into the eye
  against the actual water slope; widen the lobe by the emitter's
  angular size and the pixel footprint.
- **One wave set, two paths.** The same low-amplitude swell drives
  mesh displacement and the CPU hull probes; generate the shader
  constants from the CPU coefficients so a wavelength change updates
  both.
- **Rain rings in the normals.** Expanding rings at seeded impact
  locations, each inside its cell, energy faded over its lifetime,
  removed when the ring occupies less than a pixel.
- **Four-probe flotation.** Bow/stern/port/starboard `heightAt`
  probes at the waterline: hull at mean height + authored offset,
  pitch `−atan2(bow − stern, 2·halfLength)`, roll
  `atan2(starboard − port, 2·halfBeam)`, Euler order YXZ.
- **Wake trails follow turns.** Record the stern's world position
  each step (source cadence ~0.22 s) into a fixed bounded buffer;
  shoulders widen as samples age; the trail fades after ~6 s and
  clears on respawn or vessel swap. One bounded trail per vessel.

## Rules, each with the failure it prevents

- Fade per wave per footprint, both stages — else the far sea boils.
- Fragment normals from derivatives — else ring-following streaks.
- ΣQ < 1 always — else self-folding surface, slab foam.
- Reflection vector clamped above horizon — else grey smears.
- Haze shared with the sky — else a hard water/sky line off-sun.
- One spectrum for render and query — else boats ride a sea that is
  not the drawn sea.
- `dt` clamped (source: 1/20 s); reduced motion stops simulation time
  and holds a composed frame, controls still re-render.

## Validation note (the gate a future lane runs)

No estate implementation exists yet; this skill is procedure of
record. The proving lane: implement `ocean-spec/1` on one render
surface and pass — (a) twin-render determinism: same spec + seed +
frame index ⇒ byte-identical still (D-1397); (b) the source's own
verify list as verdict-pack items: fade off ⇒ far band visibly
flickers (control must trip), vertex normals ⇒ far detail visibly
lost (control), sea state 1.6 ⇒ crests stay lacy, grazing view ⇒ no
grey smears, anti-sun horizon ⇒ no line, a floating body rides the
inverted spectrum and wake arms open at ≈19°; (c) harbour variant:
piling reflection attached at the waterline in both quay and
waterline views, wake remains on a steered curve and clears on
respawn. Frames captioned by class; quality language only on
finished-class frames, Owner's eye.

## Borders

Shallow creeks and cascades around rocks are a separate recipe in the
source family and are not covered here. Water as a *skill effect*
(ray-marched orbs, lash splashes, crystal) belongs to the elemental
VFX family, not this surface. Weather that drives sea state lives in
`local-weather-systems`; this skill consumes a sea-state scalar.
