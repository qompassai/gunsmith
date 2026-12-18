# Game-Feel Juice — Technique Mechanisms

How each technique works, why it reads as "detail," and the parameter
ranges that reliably read well. Engine-agnostic; Bevy sketches are in
[bevy-notes.md](bevy-notes.md).

## 1. Squash & stretch

**Mechanism.** On any impulsive motion (jump, land, blink, hit), scale the
sprite non-uniformly while keeping area constant: `scale_x * scale_y ≈ 1`.
Stretch *along* the velocity vector while moving fast
(e.g. `(1.25, 0.8)` falling), squash *against* the impact surface on
contact (e.g. `(1.3, 0.7)` for 3–5 frames), then spring back.

**Why it works.** Real soft bodies conserve volume; the visual system
reads constant-area deformation as "physical," and rigid translation
without it as "sliding cardboard."

**Parameters.** Impact squash: 3–6 frames at 60 fps. Spring-back:
damped harmonic, `stiffness ≈ 180`, `damping ≈ 12` (underdamped, one
visible overshoot). Never squash below `(1.35, 0.65)` — past that it
reads as a bug, not a bounce.

## 2. Anticipation → action → overshoot → settle

**Mechanism.** Every discrete motion gets four phases:
1. *Anticipation* (15–25% of total time): move slightly *opposite* the
   intended direction (crouch before jump, pull back before punch).
2. *Action* (10–20%): the fast move, `easeOutCubic` or linear — this is
   the "snap."
3. *Overshoot* (20–30%): pass the target by 5–12% with `easeOutBack`.
4. *Settle* (remainder): damped return to rest pose.

`easeOutBack(t) = 1 + c3*(t-1)^3 + c1*(t-1)^2`, `c1 = 1.70158`,
`c3 = c1 + 1`. The `c1` constant *is* the overshoot amount — raise it
for cartoonier, lower it for subtler.

**Why it works.** The visual system predicts motion ballistically; the
wind-up gives it a launch vector to predict *from*, and the overshoot
confirms the prediction was "physical." Skip anticipation and the brain
files the motion under "teleport."

## 3. Particle bursts

**Mechanism.** One burst = N particles (24–80 for a fanfare) spawned in a
cone or ring around the event point. Each particle integrates:
`vel *= (1 - drag*dt)`, `vel.y -= gravity*dt`, `pos += vel*dt`.
Lifetime `T` (0.4–1.2 s); alpha and size follow curves over `t/T` —
typically alpha `1 → 0` with `easeInQuad` (lingers, then dies fast) and
size `1 → 0.3`.

**Why it works.** Detail = independent sub-motions. Twenty particles on
different ballistic arcs give the eye twenty things to track, which the
brain sums as "rich." Additive blending (`src alpha, one`) makes
overlaps bloom instead of muddying.

**Parameters.** Fanfare: 40–60 sparkles, speed 120–320 px/s, gravity
300 px/s², drag 1.5/s, T 0.6–1.0 s. Ambient dust (see sprite-acting):
6–12 motes, speed 4–10 px/s, *no* gravity, T 4–8 s, alpha ≤ 0.25.
Palette rule: sample burst colors from the scene's own palette —
the video's confetti uses the room's warm lamp tones, which is why it
feels "in" the scene rather than pasted on.

## 4. Screen flash

> **OE-1b fence (D-785, added 2026-12-01, U-MEDIA).** The
> fullscreen rapid flash specified below is a rapid
> luminance flash: under the OE-1b safety hold it is an
> automatic Block under `local-review-ui-motion`'s OE-1b
> override (the gate of record), in any surface — not an
> opt-in accessibility concern. Held until a slower,
> flicker-free form passes that gate and the Owner's eye.
> Retained below as the record of the technique.

**Mechanism.** On the impact frame, draw a fullscreen quad (white or the
event's key color) at alpha 0.5–0.8 with additive blending, then decay
alpha exponentially (`alpha *= exp(-12*dt)`) over 100–200 ms.

**Why it works.** It simulates the eye's own saturation response to a
sudden bright event and, crucially, it *masks the first frames of the
next state* — the cut underneath becomes invisible. The video's LEVEL UP
uses this: the flash covers the banner pop-in.

## 5. Trauma-based screenshake

**Mechanism** (Jonas Tyroller's formulation). Keep one scalar
`trauma ∈ [0,1]`. Events *add* trauma (`trauma = min(1, trauma + amount)`).
Each frame: `trauma = max(0, trauma - decay*dt)` with `decay ≈ 1.2/s`,
then `shake = trauma^2`, and offset the camera by
`shake * max_offset * smooth_noise(t)` per axis, plus a tiny roll
`shake * max_roll * noise`.

**Why it works.** Squaring makes small traumas negligible and big ones
dominant — overlapping small shakes don't accumulate into seasickness,
and one big hit still punches. Single scalar = one shake voice.

**Parameters.** `max_offset` 8–16 px at 1080p (scale to your viewport),
`max_roll` 0.5–1.5°. Small hit: +0.2 trauma. Big fanfare: +0.5.
Never shake UI text layers — shake the world, keep dialogue boxes still
(the video keeps its dialogue box rock-steady during the celebration).

## 6. Physics debris (tumbling cards)

**Mechanism.** Each debris piece is a minimal rigid body: position,
velocity, angle, angular velocity. Integrate ballistically; on floor
contact, reflect velocity with restitution 0.3–0.5, damp angular
velocity by 0.7 per bounce, add a small random torque on each bounce so
pieces don't settle uniformly. Sleep when speed < threshold for 0.5 s.

**Why it works.** The video's hate-comment pile (~0:30) reads as detailed
because every card has *independent* rotation and bounce timing — the
alternative (one shared animation) would read as a single sliding slab.
Independence is the whole trick.

**Cheap version.** You don't need a physics engine: 2D ballistic +
floor-plane bounce, as above, is 30 lines and covers 90% of debris gags.

## 7. Hit-stop

**Mechanism.** On a heavy impact frame, set the global time scale to
~0.05 for 60–90 ms of real time, then restore. Everything freezes except
a 1-frame flash/particle spawn. (The flash half of this pair is fenced under OE-1b — see §4; the particle spawn stands.)

**Why it works.** It borrows the perceptual trick of a camera flash
freezing motion — the brain interprets the freeze as "that hit had
mass." Fighting games live on this; puzzle games can use a 40 ms
micro-stop on a perfect-clear.

**Caution.** Never hit-stop during player-controlled motion (it reads as
input lag). Only on resolved outcomes.

## 8. Warp streaks

**Mechanism.** Spawn particles at the screen center (the vanishing
point), give each a radial velocity. Render each particle not as a dot
but as a line segment from `pos` to `pos - vel * k` (k ≈ 0.05–0.12 s) —
length proportional to speed, which is what sells velocity. Additive
blend, and cycle hue over time (`hue = (t * 40 + seed) % 360`) for the
rainbow tunnel. Add an FOV kick (60° → 75° over 0.5 s) on entry.

**Why it works.** A dot moving fast strobes; a streak *integrates* the
motion over the frame, mimicking a camera's motion blur. The brain reads
streak length as speed directly.

## Layering order (the fanfare stack)

For a "level complete" moment, fire in this order — each line is a few
frames after the previous:

1. Hit-stop 60 ms (the punctuation)
2. Flash quad (masks the state change) — **OE-1b-fenced, see §4; substitute a particle burst / banner pop unless the flash form has passed the gate**
3. Character hop: anticipation crouch → jump (overshoot) → squash land
4. Particle burst at the apex of the hop
5. Trauma +0.4 on landing
6. UI banner pops with easeOutBack *after* the flash decays (so it isn't
   washed out)

Total: ~0.9 s. This is the video's LEVEL UP beat, decomposed.
