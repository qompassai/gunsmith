---
name: local-ai-surface-ux-eval
description: >-
  Scored, repeatable UX evaluation for estate
  surfaces where an AI acts — rose/phlow agent faces, glass-face,
  qompass.ai AI features, in-game AI dialogue: an eval set of real
  journeys, unitised criteria, score bands tied to ship decisions,
  and rater calibration. Use when an AI surface is approaching
  release, when "the AI feels off" needs to become a number, or when
  comparing two versions of an AI experience. Adapted clean-room from
  the ai-ux-skill-library's RUBRIC eval method (design-skills review,
  2026-12-09).
metadata:
  content_label: sfw
---

# AI Surface UX Eval

## References index

- `references/rubric.md` — the four dimensions, their criteria, the
  score bands and the weakest-dimension rule, restated for estate
  surfaces.
- `references/eval-set.md` — how an eval set is built (real,
  messy, and adversarial journeys), gold examples, and rater
  calibration/agreement measurement.

Load the body first; open references when running an eval.

## The principle

An eval is a **decision instrument, not a report card**. Every
criterion must change what ships. A criterion whose score can move
40 points without changing any decision is decoration — cut it
before the eval runs, not after it scores badly.

## Workflow

1. **Name the surface and the decision.** Which AI surface, and what
   ship / iterate / rework decision this eval feeds. An eval with no
   named decision does not run.
2. **Build the eval set** (`references/eval-set.md`): real user
   journeys sampled from actual use, including the messy and
   adversarial ones (nonsense input, mid-task correction, refusal
   cases, the user trying to make the AI contradict itself). Where
   a journey uses an OS-provided service, include its platform path:
   Wayland-first on Linux, with file chooser, sharing, or
   notification flows mediated by `xdg-desktop-portal` under
   Hyprland, plus the equivalent Android/Windows adapter journey
   when a cross-build is intended. Gold examples with agreed scores
   are fixed before scoring starts.
3. **Score the four dimensions separately** — Transparency,
   Recoverability, Predictability, Trust (`references/rubric.md`).
   Report all four before any average; the band is set by the
   weakest of Transparency / Recoverability when either is the
   minimum, because users cannot work around those two.
4. **Calibrate the raters.** Human or model raters score the gold
   set first; agreement is measured and recorded. A rater (including
   a model) that cannot reproduce gold scores within the agreed
   tolerance does not score the real set.
5. **Compare to a baseline.** Every number is reported against the
   prior version, a control, or the named alternative. A score with
   no comparison is a vibe with decimals.
6. **State the consequence.** The report ends with the band's action
   (ship / ship with the weakest dimension on the next board /
   iterate / rework) and the specific journeys that drove the
   weakest dimension. Scores are re-run next release; the eval set
   and gold scores are versioned with the surface.

## Estate notes

- Refusal and correction journeys are first-class eval items here:
  an AI surface that refuses well and recovers well outranks one
  that merely answers well.
- Model raters are permitted and expected (the estate's lanes are
  the workforce), which is exactly why step 4 is a gate and not a
  courtesy.
- This eval judges the *experience* of the AI surface. It does not
  replace capability evals, safety gates, or the Owner's ear/eye
  verdicts; where they disagree, the disagreement is reported, not
  averaged away.
- **Platform conformance is a pass/fail eval dimension beside the
  four scored dimensions**, not a fifth RUBRIC score: a journey
  fails it when a declared service bypasses the portal on
  Linux/Wayland, depends on an X11-only path, loses the task across
  a portal cancellation/denial, or changes behaviour materially
  under the Android/Windows adapter. Report failures by journey and
  platform; do not average them into the UX band.

## Quality gates

- Named decision, named surface, versioned eval set.
- Four dimension scores reported separately; band by the rule.
- Rater agreement measured against gold before real scoring.
- Baseline comparison present; consequence stated in ship terms.
- Portal/Wayland conformance reported separately for every journey
  that invokes an OS-provided service, with intended cross-build
  adapters checked or explicitly marked untested.
