---
name: local-polar-landscape
description: >-
  Environment craft for 3D scene authoring: a landscape that stays quiet behind a subject — a noise heightfield on a polar grid so resolution follows the lens, ground coloured by slope and moisture rather than texture, instanced grass whose wind costs nothing on the CPU, scattered stones from the same height function, a six-stop sky, a star field confined to the reachable band, and time of day as interpolation between full states. Trigger when a scene needs terrain that makes a subject look like it is somewhere.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Polar Landscape

A backdrop has one job: make the subject look like it is somewhere.
Everything here is chosen so the landscape reads at a glance and
then gets out of the way. This is environment craft for the estate's
3D scene authoring surface (`local-3d-scene-authoring`); weather on
top of it is `local-weather-system`; seasonal re-parameterisation
of environments is the environment lock's season vector (Cluster A/B
territory — do not duplicate it here).

## Ring the camera with a polar grid

Do not build a square heightfield. A long lens sees a narrow wedge,
so a square grid spends most of its triangles behind the camera and
still runs out of resolution at the horizon. Sample on a polar grid
centred under the camera, radial rings spreading as they recede
(`rad ∝ t^2.4`): every ring covers roughly the same number of screen
pixels, so two thousand triangles near the subject beat two hundred
thousand spread evenly. **Watch the winding** — on a polar grid it
is easy to wind every quad the wrong way and end up looking at the
sky through the ground; orbit under the horizon once, deliberately,
before building anything on top.

## One height function, warped domain

Keep the analytic height function separate from the mesh; grass,
stones, fog and anything scattered sample the same function or they
float and sink. Warp the sample position with another noise field
before layering octaves — plain fBm reads as crumpled paper, and
domain warping is the single biggest step toward terrain that looks
eroded. Broad landforms plus a ridged layer; **ridge amplitude
scales with distance**, or the horizon goes flat.

## Colour by what the ground is doing

A tiled ground texture always announces itself. Compute vertex
colour from the terrain's own properties instead: slope (steep =
rock), moisture from height (low = wet, green), sand where dry and
low. Cliffs go stony, hollows go green, ridges go pale — for free,
with no UVs and no seams. Keep a very low-frequency noise on top so
the colour does not band.

## Grass: one ribbon, shaped in the vertex stage

A large blade count is a single instanced draw of a short ribbon;
every bend, lean, taper and gust happens in the vertex stage, so the
wind costs nothing on the CPU. Anchor the field to the camera: keep
a fixed grid of blades around the viewer and move the *grid*,
snapping to cell size, rather than growing the field outward — the
viewer never reaches the edge and you never pay for grass behind
them. If anything (settled snow, a season, a night palette) must
recolour the grass, the base/tip mix needs its own uniform: a colour
hard-coded in the fragment stage silently ignores the material
colour, and every debug print will say the material is white.

## Stones from the same height function

Scatter with rejection sampling against slope, instance them, and
sink them (flattened, translated down) so they read as embedded
rather than dropped. A few thousand at three or four sizes; they
matter most near the subject, where they give the eye something to
measure scale against.

## Sky and stars

- **Sky: six stops.** Paint a vertical gradient with six stops into
  a tiny texture on a back-side dome; repainting is cheap enough to
  do every frame of a transition. Three stops gives a flat gradient;
  ten cannot be tuned. Put the horizon stop slightly *below* the
  geometric horizon so fog and sky meet without a visible line.
- **Stars: confine them to the band the camera can reach.** The
  mistake is scattering over the whole sphere — a narrow lens sees
  a fraction of a percent of it, so a thousand stars puts a handful
  on screen and reads as a bug. Confine to the elevation band the
  camera clamp allows, use three size classes, scale point size by
  pixel ratio, additive, no fog, no depth write.

## Time of day is interpolation, not a switch

Store each time of day as a **full state** — sun position and
colour, hemisphere, ambient, fill, rim, fog colour and range,
ground, grass, six sky stops, shadow strength, star opacity — and
interpolate between two of them. When the viewer switches
mid-transition, freeze the *current interpolated* state as the new
source rather than snapping to the last preset, or every impatient
switch jumps. Keep weather as a multiplier layered on top, never as
more presets: four times of day × four weathers is four states and
four modifiers, not sixteen.

## Checks before calling it done

Orbit below the horizon (winding); look at the far ring (ridge
scaling); switch time of day mid-transition twice (no jumps); check
on a high-density display (stars and thin geometry show pixel-ratio
bugs first); watch the **draw call count, not the triangle count**.

## Validation

A future lane proves this procedure by: (a) building one backdrop
from this skill alone and twin-rendering a fixed camera path twice
(identical required); (b) sampling the height function at scattered
prop positions and asserting they sit on the drawn surface (no
float, no sink); (c) switching time of day mid-transition twice and
diffing against the no-jump requirement (continuous state, sampled);
(d) counting on-screen stars inside the camera's reachable band
against the authored density. A failure names the section that
under-specifies the craft.

## Provenance

Adapted clean-room from the technique `threejs-landscape` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills), re-derived for the estate's
native 3D scene authoring surface; no source code or prose was
carried over.
