---
name: local-review-ui-motion
description: >-
  Block/Approve gate for application-UI motion in Slint: review .slint diffs
  (menus, panels, sheets, toasts, drawers, in torogao apps, MoonDeep mobile,
  the rig editor, the desktop workbench) against ten motion standards with
  exact Slint values — frequency gate (never animate keyboard-initiated
  actions), sub-300ms duration budgets, strong ease-out cubic-bezier tokens,
  no ease-in on UI, no transform-scale from 0%, trigger-anchored
  transform-origin, interruptible animate blocks over Timer loops, render-only
  properties, reduced-motion honoured, OE-1b flicker safety. Also judges
  realised-motion evidence when supplied: frame-burst contact sheets compared
  against the motion the diff declares (realised duration, dropped frames,
  drift tails, luminance swings). Trigger when the Owner asks to review UI
  animation, check a Slint transition or easing, gate motion in an app screen,
  or audit durations in a diff. NOT character animation — that is
  local-animate-a-character; NOT animated text — that is local-kinetic-ui.
content_label: sfw
---

# Review UI Motion

The estate gates character visuals hard — expected-vs-seen
doctrine, verdict packs, the Owner's eye — but application-UI
motion in Slint shipped on the builder's say-so. Menus, panels,
sheets, toasts, and drag gestures in torogao apps, MoonDeep
mobile, the rig editor, and the workbench had no review gate at
all. This skill is that gate: a Block/Approve review of UI
motion code against ten standards with exact Slint values.

Plain-English version: this is the pre-filter that keeps
mechanically-wrong motion — sluggish easing, 600 ms keyboard
panels, things that scale up from nothing — from ever reaching
The Owner's eye. His eye stays the final gate on *feel*, exactly
as with verdict packs. This skill judges the mechanics a
checklist can judge, and blocks what fails them.

## Scope — what this gate is and is not

**In scope:** motion declared in `.slint` files and the Rust
code that drives Slint properties frame-by-frame — `animate`
blocks, state `transitions`, `Timer`/`animation-tick()`-driven
property writes — on application surfaces: menus, popovers,
dialogs, sheets, toasts, lists, tab/screen swaps, press
feedback, drag-and-dismiss gestures.

**Out of scope — do not review these here:**

- **Character animation** (rigs, takes, motion clips, sprite
  performance): owned by `local-animate-a-character` and the
  grammar family. If the diff animates a character, decline and
  point there.
- **Animated interface text** (typewriter dialogue, progress-bar
  personality): owned by `local-kinetic-ui`.
- **Scene/cinematic transitions between game levels**: the
  cadence and dream-transition skills own the craft; the
  OE-1b override below still applies as a safety floor.
- Non-motion code. This skill does one thing.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-review-ui-motion/SKILL.md (~5153 est. tokens)
- references/CONTROLS.md — 4018 bytes
- references/REALISED-EVIDENCE.md — 5317 bytes
- references/STANDARDS-SLINT.md — 17725 bytes
- skill.yaml — 1263 bytes
