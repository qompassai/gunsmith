# Ambient Life — Techniques

Mechanism-level detail. Time in seconds, "frames" at 60 fps. All of
these are always-on, low-amplitude, and independent — that independence
is what reads as "detailed."

## 1. Twinkle field

N stars (N = 40–120 for a night sky). Each star: base alpha `a0`
(0.3–0.7), amplitude `a1` (0.3–0.5), angular rate ω (2π·0.5–2π·3),
random phase φ. A few (5–10%) are "sparkle" stars drawn as 4-point
flares whose scale also pulses.

```
tw = 0.5 + 0.5 * sin(ωt + φ)
alpha = a0 + a1 * tw^2.5        // exponent sharpens: mostly dim, brief bright
scale = 1 + 0.6 * tw^3          // sparkles only
```

The exponent is the trick: plain sine twinkle looks like blinking
lights; `^2.5` gives long dim periods with sharp flashes — starlight.
Color: slightly blue-white for far stars, warm for near ones. Size 1–3 px
at 1080p; at phone scale, never below 2 px or they shimmer into noise.

## 2. Dust motes

M motes (30–80) drifting in a volume (e.g. a light shaft or room).
Each mote: position wanders on summed sines, wraps at volume bounds.

```
x = x0 + Ax * sin(2π t/Tx + φx) + Bx * sin(2π t/Tx2 + φx2)
```

Periods Tx 6–20 s, amplitudes 10–40 px. Alpha 0.05–0.15, additive,
2–4 px soft dots. Motes inside light beams get 2–3× alpha — this sells
the beam's volume. Respawn/wrap: when a mote exits the volume, wrap to
the opposite face (continuous) rather than popping.

## 3. Light flicker

Lamp/candle/glow intensity: `I = 1 + 0.06 * noise1d(t * 3)`, where
`noise1d` is smooth value noise in [-1, 1] (interpolated random walk,
new target every ~0.3 s). Apply to the light sprite's alpha/scale AND
to a fullscreen warm tint's alpha at 10% strength so the room breathes
with the lamp. Never square-wave flicker (that's a power fault, not
ambience); never exceed ±10% (that's a strobe).

Cheap value noise without a noise lib: precompute a 64-entry random
table, index with fract math, smoothstep-interpolate. Two octaves is
plenty.

## 4. Floating debris

Papers, leaves, petals: each item floats on a sine (period 3–7 s,
amplitude 6–14 px vertical, half that horizontal) plus slow rotation
(±15°, period 5–9 s) and slight scale breathing. Phase-offset per item.
Spawn: fade in at top/side, drift across, fade out — or loop in place
for interior scenes. Count: 6–15 visible. Rotation pivot at the item's
center; tumbling (full spins) only for "thrown" debris, not ambient.

## 5. Parallax drift

Far background layers creep horizontally at 1–4 px/s (direction = wind
or camera drift), mid layers 4–10 px/s, near layers static or
counter-drift. Tile the layer texture and wrap — or use a layer 2× the
screen width and ping-pong (ease at the turnarounds so the reversal
doesn't pop). Rate scales with layer depth: `rate = base * (1 - depth)`.
Sub-pixel positions are fine — drift is slow enough that shimmer isn't
visible, but round final sprite positions to whole pixels if the art is
crisp pixel art (Light Show's pixel sprites: keep drift on non-pixel
background layers only).

## 6. Light beams

Vertical shafts: a tall gradient sprite (bright core → transparent
edges horizontally, fading top/bottom), additive blend. Animate:

```
alpha = base * (0.75 + 0.25 * noise1d(t * 1.5 + φ))   // slow breathing
width = w0 * (1 + 0.08 * sin(2π * 0.4 * t + φ))        // gentle swell
```

2–5 beams per ritual scene, phases spread. Core color near-white,
edges tinted (warm gold / cool violet). Where a beam hits the floor,
add an ellipse "pool" sprite with the same flicker phase — grounding
the light is what makes it read as volumetric rather than a sticker.

## 7. Rune rings

2–3 concentric ring sprites (runes/glyphs drawn on the ring texture),
rotating at different angular velocities — e.g. +12°/s, −20°/s, +7°/s.
Opposite directions are key: counter-rotation reads as "mechanism."
Alpha pulse: `0.55 + 0.25 * sin(2π * 0.8 * t + ring_phase)`. Slight
elliptical squash (scale_y 0.55–0.7) if viewed at an angle, with the
rotation applied in the ring's local plane first. Add a soft glow disc
underneath at low alpha.

## 8. Glow pulse

Any emissive sprite (aura, portal, robot eye-glow): scale and alpha
breathe together, scale leading alpha by ~0.3 rad:

```
s = 1 + 0.05 * sin(2π * 1.4 * t + φ)
a = a0 * (1 + 0.18 * sin(2π * 1.4 * t + φ - 0.3))
```

Period 0.5–1.2 s. Layer two glows: a tight bright core (fast, small
amp) + a wide soft halo (slow, larger amp). This "double heartbeat" is
what makes the install-scene robot feel powered rather than painted.

## 9. Day/night grade

Across a scene (or game time), lerp a global grade: multiply tint from
warm white (1.0, 0.98, 0.94) to dusk purple (0.62, 0.55, 0.85), and
light sprites from warm to cool. Duration: 20–60 s for a visible
transition, or tied to gameplay clock. Implement as a fullscreen tint
rect (multiply blend, or alpha-blended color at low alpha over
everything below UI) + lerped light colors. Ease the lerp (smoothstep)
— linear grading looks like a dimmer switch. The video's room darkening
(~0:35) takes ~15 s and sells the passage of time without a single
cut.
