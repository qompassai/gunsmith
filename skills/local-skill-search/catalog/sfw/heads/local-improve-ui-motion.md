---
name: local-improve-ui-motion
description: >-
  Read-only audit of UI motion on Slint surfaces (torogao apps, MoonDeep
  mobile, rig editor, workbench) that emits brief-grade execution plans.
  Modes: audit (fix what is badly built), find (places that do not animate but
  should, via the frequency/purpose/speed/function gate; mandatory
  rejected-candidates section), remove (motion that should not exist —
  decorative, redundant, high-frequency, OE-1b-violating — never executed by
  the audit), measure (the record→recheck loop: capture realised motion as
  frame bursts and contact sheets, rank defects by frame cost, tune constants,
  re-measure to closure). Trigger when the Owner asks to "audit the UI motion",
  "improve the animations in this app", "what should animate here", "make this
  feel better", "this feels over-animated / tone down the motion", "measure
  the running app's motion", "how does this actually animate", or wants a
  roadmap of motion fixes across a Slint surface rather than a single-diff
  review (that gate is local-review-ui-motion).
content_label: sfw
---

# Improve UI Motion

Survey an existing Slint surface's motion the way a senior motion
advisor would, then turn what you find into execution plans so
precise that a lane with zero context from the audit can run them
without taste of its own. The audit reads; it never writes source.
Execution is a separate, dispatched act, gated per change by
`local-review-ui-motion`.

Plain-English version: this skill walks every animation on a
screen, puts each one on trial (why does it move, how often is it
seen, is it built so it can be interrupted), and writes up the
survivors' fixes — plus the deletions — as lane briefs. It is the
survey-and-plan tool for application-UI motion: menus, panels,
sheets, toasts, toggles, and touch gestures in Slint apps and
games. Character and scene motion are a different estate family
(`local-animate-a-character` and the grammar skills); animated
*text* performance is `local-kinetic-ui`.

## Provenance

Adapted from Emil Kowalski's `improve-animations`,
`find-animation-opportunities`, and `remove-animations` skills
(github.com/emilkowalski/skills, commit `64eb3deb`, MIT licence —
see the repo LICENSE). The audit→plan workflow, the eight audit
categories, the four-question opportunity gate, the removal gate
tree, and the drift-stop rule are his, kept and credited. What
changed in adaptation: the target stack is Slint + Rust hosts, not
CSS/React; the audit categories were re-based on Slint idioms in
`references/AUDIT-SLINT.md` (with upstream categories that have no
Slint analogue flagged, not dropped silently); emitted plans are
full estate lane briefs per `references/PLAN-TEMPLATE.md`; the
upstream `execute` variant was dropped (dispatch belongs to Pax,
not to a skill); and the estate's OE-1b motion-safety constraints
were added as a first-class removal ground.

Measure mode and the capture method behind it came from a
different shelf: the MCP Registry motion review (2026-11-27,
`~/workspace/mcp-registry-motion-review-20261127/REVIEW.md`
§3.1–3.2) banked two patterns REFERENCE-ONLY — Keyframer
Inspector's record→recheck loop and MotionLint's
measure-the-running-thing stance. Neither tool is installed or
depended on (Keyframer's hub is macOS-only and closed, its
tools Functional-Source-Licensed, with no Slint SDK;
MotionLint audits a live DOM the estate doesn't ship). Only
the methods were taken, re-based on Slint in
`references/RECORD-RECHECK.md` and
`references/REALISED-CAPTURE.md`.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-improve-ui-motion/SKILL.md (~5475 est. tokens)
- references/AUDIT-SLINT.md — 12279 bytes
- references/PLAN-TEMPLATE.md — 5462 bytes
- references/REALISED-CAPTURE.md — 6099 bytes
- references/RECORD-RECHECK.md — 7287 bytes
- skill.yaml — 1432 bytes
