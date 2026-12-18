---
name: local-spring-gesture-physics
description: "Spring and gesture physics for Slint UI surfaces: which primitive to use for drags, sheets, swipes, and dismissals — damping-ratio/response springs, velocity handoff, momentum projection to snap points, and rubber-banding — with the parameter values Apple ships and the failure modes that make gestures feel wrong. Use when building or fixing anything a user drags, flings, or dismisses in torogao-mobile, MoonDeep mobile, the rig editor, or any Slint surface, or when a gesture trails the finger, jumps on release, or can't be caught mid-animation."
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 0
    maturity: unrated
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-spring-gesture-physics/SKILL.md (~2051 est. tokens)
