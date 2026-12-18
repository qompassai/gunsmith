# Sprite Acting — Techniques

Mechanism-level detail for each inventory item. All angles in radians
unless noted; time in seconds; "frames" assume 60 fps.

## 1. Idle breathe

The heartbeat everything else hangs off. Two detuned sines so it never
looks looped:

```
bob_y   = 2.0 * sin(2π * 1.1 * t) + 0.7 * sin(2π * 1.73 * t + 1.3)
scale   = 1.0 + 0.012 * sin(2π * 1.1 * t + 0.6)
tilt    = 0.02 * sin(2π * 0.53 * t + 2.1)   // radians, ~±1.1°
```

Position bob in pixels, scale multiplicative, tilt tiny. Apply bob to a
parent "body" node so feet slide slightly — or counter-translate the feet
if planted. Amplitude ranges: bob 1.5–3 px at 96 px sprite height; scale
to sprite size linearly.

## 2. Squash & stretch run

Parameterize the stride by phase `p` in [0, 1). Footfall at p = 0,
mid-stride (airborne) at p = 0.5.

```
stretch = 1 + 0.15 * sin(2π * p)          // >1 mid-stride, <1 at footfall
scale_y = stretch
scale_x = 1 / stretch                      // area preserved
hop_y   = hop_height * |sin(π * p)|        // ballistic-ish arc per stride
```

`hop_height` ~6–10 px for a jaunty run at 96 px tall. Stride frequency
~2.2–3 Hz for a run, ~1.6 Hz for a jog. Lean the whole sprite forward
5–10° proportional to speed. Limbs (if separate sprites) swing as
pendulums: `limb_angle = swing_amp * sin(2π * p + phase)` with arms
antiphase to legs (phase offset π).

## 3. Anticipation crouch

Before any launch (jump, dash, throw): 6–10 frames (100–170 ms) of
squash *opposite* the action — crouch down before jumping up, pull back
before throwing. Curve: ease-in (accelerating) into the crouch, then the
launch uses ease-out. The crouch depth is 10–20% of sprite height; deeper
= heavier launch. Skipping this is the #1 cause of "teleport" feel.

## 4. Spring-damper trailers

Each trailing part (antenna, hair tuft, scarf tip, held item) is a point
chasing an anchor on the primary body:

```
// per frame, dt = frame time
accel = k * (anchor - pos) - c * vel
vel  += accel * dt
pos  += vel * dt
```

- `k` (stiffness): 60–140 for snappy (antenna), 20–50 for floppy (scarf).
- `c` (damping): underdamped for wobble — `c ≈ 0.6 * 2√k`. Critically
  damped (`c = 2√k`) for a professional, no-overshoot trail.
- Clamp `|pos - anchor|` to a max radius (the part's length) to avoid
  explosions on teleports: if the anchor jumps, snap the trailer.

Render the trailer as a rotated sprite aimed from anchor to pos, or a
2-bone chain for longer parts. Settle time ≈ `4 / (c/2)` seconds.

## 5. Blink & look

- Blink: scale eyelid (or swap to lid frame) for 2 frames, every
  2.5–5 s randomized. Always blink on attention shifts — it sells the
  shift.
- Look: pupils (separate small sprites) ease toward the target at
  ~8/s exponential (`p += (t - p) * min(1, 8*dt)`), leading head turns
  by ~120 ms. Saccades: for far targets, jump in 1 frame then micro-
  settle — eyes don't glide long distances.

## 6. Weight shift

Standing idle > 2 s: shift hips ±2 px / tilt ±3° with a 4–7 s period
(triangle-ish wave, eased). Feet stay planted — move the body node, not
the feet. Add a tiny counter-bob of the head (antiphase, 30% amplitude)
so it doesn't look like the whole sprite is on a stick.

## 7. Gesture overshoot

Hand/head/point moves: `easeOutBack` with overshoot `s = 1.4–1.8`:

```
easeOutBack(x) = 1 + (s+1)*(x-1)^3 + s*(x-1)^2
```

Move duration 180–300 ms. Overshoot past the target 5–10%, then settle.
Use for pointing, nodding, excited tilts, UI-adjacent character pops.

## 8. Landing settle

On footfall/landing frame: 1 frame of squash (scale_y 0.82–0.88), then
two decaying oscillations:

```
scale_y = 1 - A * e^(-6τ) * cos(2π * 9 * τ)   // τ = time since impact
```

`A ≈ 0.18`. The bounce frequency ~9 Hz, decayed by ~350 ms. Pair with a
dust puff (see game-feel-juice) and it reads as weight.

## Timing cheat sheet

| Feel | Move duration | Easing |
|------|--------------|--------|
| Snappy UI-adjacent pop | 120–200 ms | easeOutBack |
| Natural limb move | 200–350 ms | easeInOut |
| Heavy/weighty action | 350–600 ms | easeIn then easeOut |
| Anticipation wind-up | 100–170 ms | easeIn (accelerating) |
| Ambient (breathe, sway) | 0.8–2 s period | sines, detuned pairs |

Easing definitions: `easeIn(x)=x²`, `easeOut(x)=1-(1-x)²`,
`easeInOut(x)=x<.5 ? 2x² : 1-(-2x+2)²/2`. Never lerp at constant rate
for anything the eye tracks — linear motion reads robotic.
