---
name: local-spring-gesture-physics
description: "Spring and gesture physics for Slint UI surfaces: which primitive to use for drags, sheets, swipes, and dismissals — damping-ratio/response springs, velocity handoff, momentum projection to snap points, and rubber-banding — with the parameter values Apple ships and the failure modes that make gestures feel wrong. Use when building or fixing anything a user drags, flings, or dismisses in torogao-mobile, MoonDeep mobile, the rig editor, or any Slint surface, or when a gesture trails the finger, jumps on release, or can't be caught mid-animation."
metadata:
  evidence:
    strength: independent
    supporting-families: 0
    maturity: unrated
  category: animation-motion
  content_label: sfw
---

# Spring / Gesture Physics

An interface feels alive when motion starts from the current
on-screen value, inherits the user's velocity, projects momentum
forward, and can be grabbed and reversed at any instant. Springs
are the tool that makes all four natural, because they are
inherently interruptible and velocity-aware. This skill is the
estate's knowledge layer for that physics; the implementation of
record is the **`torogao-spring`** crate in the torogao
workspace — do not hand-roll a second integrator.

Provenance: adapted from the `apple-design` and `gestures`
skills in emilkowalski/skills at commit
`64eb3deb9a5fbfa041faf783e0bc3fd635872e9c` (MIT licence), which
distil Apple's *Designing Fluid Interfaces* (WWDC 2018). Values
and formulas are upstream's; the Slint/Rust framing is ours.

## The two phases of every gesture

Mixing these up is the #1 cause of gestures that feel wrong.

- **Track phase (pointer down):** position maps 1:1 to the
  pointer. No easing, no duration, no spring — a spring during
  tracking makes the element trail the finger like it's moving
  through syrup. Respect the grab offset (where on the element
  they grabbed it), keep a short position/velocity history —
  you need the velocity at release — and rubber-band past
  boundaries instead of stopping dead.
- **Release phase (pointer up):** physics finishes the motion.
  Seed a spring with the release velocity (velocity handoff),
  choose the target from the *projected* resting position
  (momentum projection), never from the release point. Never a
  keyframe animation: keyframes restart from zero and cannot be
  caught mid-flight.

## Which primitive when

| Situation | Primitive | Parameters |
|---|---|---|
| Element must settle somewhere after a drag/fling | `Spring::from_gesture` (velocity handoff built in) | Sheet/drawer preset below |
| Programmatic move, no gesture (panel opens, PiP moves) | `Spring::new` | Move/reposition preset; **no bounce** — no force was applied |
| User grabs a moving element, or destination changes mid-flight | `Spring::set_target` | Retargets preserving velocity — never restart the spring |
| Deciding where a flick lands (detent, page, dismiss vs return) | `projected_position` → `nearest_snap_point` | Deceleration 0.998 (normal) or 0.99 (snappy) |
| An API wants velocity relative to remaining distance | `relative_velocity(v, target, current)` | `v / (target − current)`; undefined at zero distance |
| Drag runs past a boundary | `rubber_band(overshoot, dimension)` | Constant 0.55; bounded by `dimension`, continuous at the seam |
| Dismiss decision | Distance **or** velocity | Past ~40–50% of travel dismisses; so does a fast flick over a short distance. Distance-only thresholds make flicks feel ignored |
| Hold-to-confirm progress | Linear, always | The hold visualises time passing and time is linear; cancel snaps back fast with the spring |

## Spring parameters (upstream's values)

Springs are parameterised by **damping ratio** and **response**
(seconds — how quickly the value reaches the target, *not* a
duration; settle time emerges). The crate maps them to physics
at unit mass: `ω = 2π / response`, stiffness `k = ω²`, damping
coefficient `c = 2 · damping ratio · ω`.

| Interaction | Damping | Response | Crate preset |
|---|---|---|---|
| Move / reposition | 1.0 | 0.4 s | `SpringParams::move_reposition()` |
| Rotation | 0.8 | 0.4 s | `SpringParams::rotation()` |
| Drawer / sheet | 0.8 | 0.3 s | `SpringParams::drawer_sheet()` |

Rules that ride with the numbers:

- Start UI at damping **1.0** (critically damped, no overshoot).
- Bounce (damping ~0.8) is earned **only** when the gesture
  itself carried momentum. Overshoot on a menu that faded in
  feels wrong; overshoot on a card you flicked feels right.
- A "weird" spring is usually fixed by *increasing* damping.
- Decompose 2D motion into **independent X and Y springs**. One
  spring on a 2D distance desyncs when the axes carry different
  velocities.
- Spatial consistency: an element dismisses in the direction it
  entered, along the same axis. Enter-from-right /
  exit-through-bottom has to be learned; reversing the entrance
  is *felt*.

## Driving the crate from Slint

- The integrator is fixed-step (240 Hz, `FIXED_STEP_SECONDS`)
  and clock-free: the same inputs produce a bit-identical
  trajectory. The UI owns the clock — a Slint `Timer` or frame
  callback decides how many steps a frame consumes (4 per frame
  at 60 Hz, 2 at 120 Hz) via `Spring::advance(steps)` and
  writes `spring.position()` to the element's x/y. Never feed
  wall-clock dt into the integrator.
- During the track phase, don't run the spring at all: bind the
  element position to the pointer (with `rubber_band` applied
  past boundaries). On release, construct the spring with
  `from_gesture` at the current position and the tracked
  release velocity.
- When `is_settled()` holds, call `snap_to_target()` so the
  resting value is exact, and stop the timer — a settled spring
  that keeps stepping is a battery bug.
- Linked values (scrim opacity, background scale) derive from
  the one position value every frame. Two separate animations
  drift apart the moment a gesture is interrupted.

## Failure modes

- **Velocity discontinuity ("brick wall"):** retargeting by
  constructing a fresh spring at the target value, or restarting
  a keyframe, throws away the current velocity. Always retarget
  the live spring (`set_target`) so velocity carries through.
- **Overshoot on interrupted animations:** interrupting an
  underdamped spring near its peak and retargeting compounds
  the swing. If an interaction is interrupted often, raise the
  damping toward 1.0 for that surface.
- **Jump on release:** the spring was seeded with zero velocity
  instead of the release velocity — the seam between dragging
  and animating becomes visible. This is the detail that most
  separates "fluid" from "fine."
- **Snap from the release point:** choosing the detent nearest
  where the finger lifted, instead of the projected resting
  position, makes flicks feel ignored. Project first, snap
  second, then hand off velocity.
- **Hard stop at a boundary:** reads as "frozen." Rubber-band:
  continuous resistance reads as "responsive, but there's
  nothing more here."
- **Spring in the track phase:** the element trails the finger
  and feels disconnected. Track 1:1; spring only on release.
- **Sub-step instability:** response below 0.05 s cannot be
  integrated stably at 240 Hz; the crate refuses it by contract
  (`PhysicsError::ResponseOutOfRange`) rather than exploding on
  screen. All invalid parameters (NaN, non-positive, out of
  range) are refused the same way — a `PhysicsError` at setup
  time beats a NaN trajectory at runtime.

## Reduced motion

Tracking is direct manipulation — the user is producing the
motion — so it stays. What reduces: momentum flings, bounce,
and decorative motion around the gesture. On release under
reduced motion, settle with the critically damped preset and no
overshoot.

## Consumers

Named consumers (integrations are theirs to build; this skill +
crate are the shared core): **torogao-mobile** (Slint touch
surfaces), **MoonDeep mobile** (sheets/menus), and the **rig
editor** (drag interactions). Character/scene motion is *not*
this skill's territory — that belongs to the animation-grammar
family (`local-animation-grammar-atlas` and kin); this skill
governs the interface layer around the characters.
