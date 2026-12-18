---
name: local-distance-trail-emitter
description: >-
  The general form of every estate trail: emit motes per unit of distance travelled rather than on a timer, so spacing along the path is constant at any driver speed — a flick draws the same continuous ribbon as a crawl. Covers sub-segment placement, the ring-buffer ordering trap, emitter lag, coasting, scatter expressed against the hanging plane's extent, camera-anchored 3D trails, and the rare idle breath. Trigger when authoring cursor wisps, pointer sparks, embers, magic trails, comet tails or any mote trail whose density must not follow the clock.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Distance Trail Emitter

Distance-based emission is the correct general form of every trail.
This skill replaces timer-based emission everywhere trails are used
in game-feel juice (`local-game-feel-juice`) and ambient work
(`local-ambient-life`). The driver may be a pointer, a character, a
projectile or a timeline cursor — the mechanism does not care what
moves, only how far it moved.

## Emit by distance, not by time

Accumulate the distance the emitter has moved and spend it in fixed
steps:

```
acc += moved
guard = 0
while acc >= STEP and guard++ < CAP:
    acc -= STEP
    spawn(...)
```

Spacing along the path is then `STEP`, whatever the driver is
doing. Tie emission to a timer instead and spacing becomes
proportional to speed: **a flick breaks the line into scattered
dots, and a resting driver piles every mote on one spot.** Measured
over one fixed path, distance emission's mote count follows the path
(≈1.08× spread between slow and fast sweeps); a timer's count
follows the clock (≈1.64× spread). Cap the loop: a teleporting
driver can hand you one enormous `moved`, and without the guard that
frame spawns thousands of motes and stalls.

## Place each mote where it is owed

Spawning every mote of a frame at the driver's current position
clumps them at one end of the segment — a flick reads as a blob with
a gap behind it. Lay each mote at its own distance along the
segment: `t = min(1, guard·STEP / moved)`, spawn at `lerp(last, now, t)`.

## Take the ring-buffer slot before advancing it

`i = idx; idx = (i + 1) % N` — correct. Advancing first writes the
position into the next slot and the life into this one, so every
mote appears where the previous one started. Dense trails hide it;
sparse ones show it on every spawn. Symptom: motes that look one
step behind the driver and pop rather than fade in.

## Lag, coast, scatter

- **Lag the emitter behind the driver** (damped follow). A rigidly
  pinned emitter makes a fast flick look welded to the driver; the
  lag gives the drift its slack.
- **Let motes coast.** Damping matters more than initial velocity:
  too much and every mote stops within a fraction of its spawn
  point and the trail never opens out. Add a slow curl so the drift
  frays instead of blowing along one line, and a small constant rise
  for buoyant motes.
- **Scatter is expressed against the plane the trail hangs on,**
  never as an absolute. Compute the plane's extent at the trail's
  distance from the camera, then set scatter as a fraction of it
  (≈13% of plane height is a soft cloud on the reference tuning).
  The same absolute number is a thread on one camera and a fog on
  another.
- **Round motes need no angle.** A round sprite has no orientation:
  drop the per-particle angle attribute and the rotated lookup
  entirely rather than leaving them at zero.

## Anchor 3D trails to the screen

For an in-scene 3D trail, parent the points to the **camera** and
work in camera space, mapping the driver through the frustum's own
half-height. Unprojecting to a world plane pins the trail to the
set: the moment the rig drifts or parallaxes, the trail swims
across the screen instead of staying under the driver. Give the
trail its own layer/render order so it never appears in secondary
passes (mirrors, reflection probes), with depth test/write off.

## Keep a breath when the driver is still

Distance emission means a stationary driver emits nothing — the
trail dies under a resting hand. Add a slow idle emission purely
for that case, and keep it **rare** (≈ one mote per 0.4 s). Emit
often from a stationary driver and it grows a permanent column —
the timer failure this mechanism exists to avoid, reintroduced by
hand.

## Starting numbers (scale spatial values by your plane extent)

| Parameter | Value |
|---|---|
| Emission step | 0.030 units |
| Spawns per frame cap | 14 |
| Emitter damping | fast damped follow (≈16/s rate) |
| Scatter | ±0.30 units ≈ 13% of a 2.2-unit plane |
| Life | 1.45–2.75 s (idle motes 2.1–3.4 s) |
| Coast damping | ≈ `1 − 0.5·dt` |
| Idle emission | every ≈0.42 s |
| Count | ~190 desktop, ~90 low tier |

## Lifecycle

The per-mote update is free; the cost is additive fill, so the
levers are sprite size and count, in that order — and any cost or
regression claim comes from a profile, re-run before it is reported
(three runs of identical code once gave 226/374/243 ms). On touch
there is no hover to follow: park the emitter or drive it during a
drag only. Under reduced motion, render a designed still frame — a
composed trail already laid across the frame — rather than hiding
it. Nothing may depend on the pointer alone; give the emitter a
non-pointer driver path.

## Validation

A future lane proves this procedure by: (a) sweeping one fixed path
slowly and quickly through the stepper and comparing laid mote
counts — the spread must be ≈1.0×, not the timer's ≈1.6×;
(b) asserting spacing along the path is constant at both speeds
from the spawn log; (c) planting the ring-buffer inversion and
confirming motes appear one step behind, then restoring;
(d) teleporting the driver and confirming the spawn cap holds the
frame budget; (e) holding the driver still for 10 s and confirming
an aura without a column. A failure names the rule that
under-specifies the emitter.

## Provenance

Adapted clean-room from the technique `pointer-trail-emitter` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills), generalised from pointer trails
to the estate's universal trail emitter under frozen-spec
determinism; no source code or prose was carried over. The tuned
instance `pollen-pointer-trail` and the GPU-pool variant
`build-interactive-particle-trail` were censused as STUDY and fold
into this skill's family notes (see the adaptation record).
