---
name: local-usability-audit
description: >-
  Structured usability + accessibility audit
  for estate interfaces (Slint apps, qompass.ai web, editor
  surfaces): Nielsen's ten heuristics with severity ratings, plus a
  WCAG-anchored accessibility pass (semantics, keyboard, focus,
  contrast computed from tokens, zoom, reduced motion). Use when
  auditing a screen or flow for usability problems, before shipping
  UI, or as the validation step after generating UI. Adapted
  clean-room from Uxcel's heuristics audit and MAX-DESIGN's
  accessibility audit (design-skills review, 2026-12-09).
metadata:
  content_label: sfw
---

# Usability Audit

## References index

- `references/heuristics.md` — the ten heuristics restated as checks
  with violation shapes for Slint and web surfaces.
- `references/accessibility-pass.md` — the accessibility workflow:
  semantics, keyboard, names/roles/state, contrast from token
  values, forms, responsive/input modes, motion/media, and honest
  verification layering.

Load the body first; open references when running an audit.

## Discipline

- **Every finding names its basis**: the heuristic violated, or the
  WCAG criterion — never a vague opinion. A finding that cannot name
  its basis is a preference; label it as one or drop it.
- **Every finding is severity-rated** (frequency × impact ×
  persistence) and carries a concrete fix. The list is prioritised,
  not equal-weighted.
- **The audit resists over-flagging.** A finding earns its place
  only if it plausibly costs a real user time, confidence, or task
  completion. Heuristics are principles, not a checklist to max out.
- **Scope discipline.** Run only the lens invoked (heuristics,
  accessibility, or both when asked). Sibling concerns are named as
  follow-ups, not silently absorbed.

## Workflow

1. **Fix the scope and the evidence.** Name the screens/flows, and
   what will actually be inspected: running app, rendered pages, or
   source. A screenshot alone cannot establish keyboard or
   screen-reader behaviour; source alone cannot establish rendered
   contrast or layout. Say which evidence each part rests on.
2. **Heuristics pass** (`references/heuristics.md`): work all ten,
   in order. For each issue: heuristic, severity, what's wrong
   (observed, not hypothesised), the fix.
3. **Accessibility pass** (`references/accessibility-pass.md`) when
   in scope: semantics and names first, keyboard end-to-end, then
   contrast — computed from the actual token values against WCAG
   ratios, never judged by eye — then forms, zoom/narrow layouts,
   and motion/media.
4. **Check platform conformance.** Estate surfaces are
   Wayland-first. On Linux, run the service flows under Wayland with
   Hyprland and verify that file chooser, sharing, notifications,
   and any other OS-provided service go through
   `xdg-desktop-portal`, not X11-only APIs or compositor-specific
   shortcuts. Check grant, cancellation, denial, and unavailable-
   portal behaviour. For intended Android/Windows builds, verify
   that the platform adapter preserves the same service contract;
   a platform-specific behaviour change is a finding, not an
   implementation detail.
5. **Layer the verification honestly.** Automated checks find the
   detectable subset; manual keyboard flow finds another; assistive
   technology finds what neither can. Report which layers ran and
   which did not. No blanket conformance claims: the report says
   "audited against X, layers Y, findings Z" — never "WCAG
   compliant" without the evaluation that phrase requires.
6. **Prioritise and hand off.** Barriers blocking core tasks first.
   Each finding: location, evidence, impact, remediation,
   verification method. Observed failures are separated from risk
   hypotheses, in those words.

## Estate surfaces

- **Slint**: focus chains and keyboard traversal are declared in
  code — audit the declarations *and* drive the running app where
  possible; accessible names map to the accessibility properties on
  elements; contrast is computed from the theme singleton's values.
- **Web (qompass.ai)**: native semantic elements first; custom
  widgets must carry the full keyboard pattern for their role.
- **Reduced motion** defers to the estate's motion gates
  (`local-review-ui-motion`, OE-1b): this audit checks that the
  reduced path exists and preserves the task, not new motion rules.
- **Phone readability**: narrow-layout findings are checked at the
  sizes the Owner actually reads — a layout that only works wide is
  a finding, not a preference.
- **Platform services**: portal conformance is an audit dimension,
  not a deployment afterthought. Linux/Wayland findings name the
  portal path and the Hyprland behaviour observed; Android/Windows
  findings name the adapter and any contract divergence.

## Quality gates

- Every finding: named basis, severity, concrete fix, evidence kind.
- Contrast claims carry computed ratios and the token pair used.
- Verification layers run / not run are stated.
- Portal/Wayland conformance is reported for in-scope Linux
  surfaces, with cross-platform adapter divergence named where an
  Android/Windows build is intended.
- Core-task barriers lead the report; preferences are labelled.
