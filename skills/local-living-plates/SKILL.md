---
name: local-living-plates
description: >-
  Make a painted or pixel background plate live as environments Route E data: an alive table written from the plate before any effect, depth bands with parallax and a breathing camera, rain in three depths, sway-from-anchor strips lifted out of the painting, breathing light shafts, flicker sources, and a light post pass — all consumed by the plate compositor under a fixed-step deterministic update. Trigger when a Route E environment plate needs to feel alive instead of static.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Living Plates (Route E ambient layer)

A background feels alive when many small motions run at once, each
with its own clock, at its own depth, and **fixed to something in
the picture**. Never animate the plate as a whole. Cut things out of
it, draw things behind it through masks, and lay things in front of
it in depth. This skill is the data form of that recipe for the
environments Route E plate/band route (`local-environments`); the
general ambience craft remains in `local-ambient-life` — this skill
is the plate-specific, parameterised layer.

## The alive table comes first

Before any effect is written, read the plate and write its **alive
table** as data, in plate pixels (the painting's own coordinates,
never the screen's): for every region — what would move here, what
is it fixed to, where does the light come from, which surfaces catch
rain and light? Anchors are taken from the plate (scan a column for
the last solid pixel to hang a frond from a canopy's real edge),
never guessed. An anchor-check pass runs at build time and refuses
a pour or leak with nothing painted above it: guessed coordinates
gave hanging fronds floating under a canopy and a waterfall hanging
in front of the sky beside its cliff — both fine in the table, wrong
in the picture. An effect not tied to something in the picture reads
as a sticker on the glass.

## The ambient-layer parameter record

The plate's ambient layer is one record the compositor consumes:

- **Depth bands** — usually three (backdrop ≈0.4, stage 1.0,
  foreground ≈2.2). Each band drawn at `round(X0 − cam · z)`; plates
  painted wider than the view by at least `camRange · z` per side so
  no edge ever shows.
- **A breathing camera** — even with no input the camera drifts on a
  sum of slow sines; a held camera that breathes is the cheapest way
  to make parallax visible.
- **One shared wind signal** — a single gust function (sum of two
  incommensurate sines) feeds rain slant, sway gain, cloud scud
  speed, pour surge, mist drift and reed bend. When everything leans
  together on one slow signal, the motions read as weather, not as
  separate animations.
- **Rain in depths** — weather is drawn in (at least) two passes
  split by depth band, so the stage hides the far rain: far rain,
  pours and leaks behind the stage; near rain, splashes, rings and
  puffs in front.
- **Sway-from-anchor strips** — ivy, chains, grass, vines lifted out
  of the plate by colour/material key, with their holes filled, and
  re-drawn swinging **from their fixed rows** (top-fixed hangs,
  bottom-fixed stands, ending exactly at the roots). Sprites never
  rotate: a lantern swings by translating along the pendulum arc;
  chain links stay upright along the swinging curve. Rotation smears
  pixels into blur.
- **Light that breathes** — moon/sun shafts whose strength follows
  cloud coverage at the light's row (clouds must cross the light;
  budget the longest bare run), window twinkles and lamp flicker as
  emissive-layer entries, lightning that lights the scene via a cool
  copy and a rim map of the plate.
- **Wet floors** — broken reflections of everything above, drawn
  after the stage and before the near weather.

## Frame order (back to front)

Backdrop plate → sky (cloud decks, bolt, glow, masked to sky) →
backdrop sway strips → backdrop lights → lightning-lit backdrop →
shafts → far water reflections → far weather pass → far mist →
stage plate + its strips → stage lights → wet-floor reflections →
near weather pass → near mist, motes (only where light falls),
foreground strips, front mist → vignette → post.

## Pixel discipline

- Plates are drawn at plate resolution and scaled by an **integer**
  factor with smoothing off. Marks meant to be pixel art snap to the
  grid; mixed pixel sizes are the quickest way to look amateur.
- Rain streaks, rings and mist are drawn at screen resolution on
  purpose: they stand for motion and light, not objects.
- Dither only inside falloffs, in a narrow handover band, from a
  fixed 5–10 colour ramp per material with ordered (Bayer) dither.
  Never dither thin metal; narrow the dither on big smooth areas.
- Every clock is a sum of two or three sines with unrelated periods,
  never one. A single sine reads as a machine.
- Masks and strips are built **once, at load** (sky mask, sway
  strips with holes filled, rim maps, cool copies, cloud strips);
  per frame the compositor only blits and offsets them.

## Post (minimal)

Bloom from a bright pass plus the emissive layer, a little
aberration, cool desaturation, an s-curve, vignette, grain. For
anything more (shockwaves, haze, light-map multiply, dithered fog),
the chain is `local-pixel-post-chain`.

## Validation

A future lane proves this procedure by: (a) building one plate's
ambient layer from this skill alone, driven by the deterministic
step function — capture stills at declared steps twice and diff
(identical required), including a lightning still a few frames after
a strike; (b) running the anchor check against a deliberately
mis-anchored table and confirming it refuses by name; (c) cropping
the busiest areas at 1:1 and at full frame and checking the named
defects (1-cell bright hairlines in the sky, floating fronds,
edge exposure at maximum camera drift); (d) rendering a short
stepped clip, because stills do not show what moves. A failure
names the record field or rule that under-specifies the layer.

## Provenance

Adapted clean-room from the technique `animated-pixel-backgrounds`
in MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills), re-derived as environments
Route E data under frozen-spec determinism (D-1397); no source
code or prose was carried over. Parameter values are starting
numbers, to be re-measured per plate.
