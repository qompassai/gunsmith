---
name: local-design-drift-check
description: >-
  Deterministic drift checking for estate UI:
  a surface is checked against its own design lock and token system,
  and findings are tiered must / drift / taste with a numeric score.
  Covers Slint theme usage and web CSS. Use before calling UI work
  done, when auditing a screen for generic-default creep ("AI slop"),
  or when a redesign must prove it stayed inside the lock. Adapted
  clean-room from broom-design's checker concept, ad-design-engine's
  signature registry, and the DSH design_lint rule style
  (design-skills review, 2026-12-09). This skill is the method and
  the checker's contract; the checker itself is carried with the
  skill in `checker/` (see below).
metadata:
  content_label: sfw
---

# Design Drift Check

## References index

- `references/finding-tiers.md` — the three tiers, what belongs in
  each, the score bands, and the "kept as theirs" rule.
- `references/signature-starter.md` — the starter signature set for
  Slint and CSS (each signature: id, tier, the default it catches,
  the lock/token evidence it checks against).

Load the body first; open references when running or extending a
check.

**The checker** lives in `checker/` beside this file (the
`design_drift_check` crate, with its `RECORD.md`, registry, and
frozen fixture). Build: `cargo build --release` in `checker/`
(toolchain pinned by its `rust-toolchain.toml`). Run:
`design_drift_check --lock <DESIGN.md> [--tokens <file> …]
[--catalogue <file>] [--changed] [files …]`.

## The principle

Slop is not distance from someone's taste. **Slop is drift from the
surface's own declared system toward generic defaults.** A declared
blur, gradient, or pill shape in the lock is the product's own and is
never a finding. An undeclared one that matches a known default
signature is. This is what makes the check deterministic enough to
gate on: the baseline is a file, not an opinion.

## Workflow

1. **Load the baseline.** The surface's design lock and token source
   (theme singleton for Slint, custom properties / token file for
   web). No baseline → the check cannot run; say so and route to
   `local-design-lock`. Checking against a generic ideal instead is
   explicitly out of scope.
2. **Run the checker** over the changed files (or the named surface).
   The checker is read-only, offline, and prints one line per
   finding: `path:line  message  [signature-id]`, grouped by tier,
   ending with the score line. (Checker contract below.)
3. **Fix in tier order.** Every `must` is fixed. Every `drift` is
   fixed by using the surface's own token or component. Each `taste`
   line is weighed and either fixed or named in the handoff as
   accepted, with the reason.
4. **Never fix the code to fool the check.** A value moved into a
   variable or a comment is still the same value; signatures match
   resolved values where the stack allows. A finding that is wrong
   for this code — the code is right as it stands — is left alone
   and named in the summary; signatures that false-positive twice
   get a fixture and a fix in the registry, not a habit of ignoring.
5. **Report honestly.** The handoff states the score, the tier
   counts, what was fixed, what was accepted and why, and what the
   checker cannot see (hierarchy, density, and contrast on the real
   screen are rendered-evidence questions — pair with the usability
   audit and the motion gates; never claim the checker saw them).

## Checker contract (for the build that implements it)

- Rust, zero network, deterministic: same tree + same lock → same
  findings, byte-identical report.
- Inputs: file list or `--changed` against git HEAD; the lock path.
- Signature registry is data (id, tier, applies-to, pattern class,
  evidence source), versioned with the skill; a signature enters the
  registry only with a real observed instance, mirroring the estate's
  no-speculative-rules discipline.
- Portal usage is a checkable rule class in the registry: the lock's
  Platform section is the evidence source. A declared OS-provided
  service with no platform-adapter call is `drift`; a direct
  X11-only or compositor-specific call used as the Linux/Wayland
  service path where the lock declares a portal service is `must`.
  Android/Windows adapters are checked against the same declared
  service contract, not against Linux API names.
- Exit codes: 0 = no `must`; 1 = `must` present; 2 = baseline or
  inputs missing/invalid (a loud failure, never a silent pass).
- The checker reads code; it renders nothing, and its report says so.

## Relation to existing gates

This check owns *static drift against the lock*. It does not
duplicate `local-review-ui-motion` (motion mechanics, realised-motion
evidence) or `local-improve-ui-motion` (audit → execution plans);
it consumes the same lock those skills' plans are gated by, and its
`taste` tier is advisory where their standards are binding.
Accessibility floors (contrast, focus, names, keyboard paths) hold
whatever the lock says — a lock may not declare its way below them;
those findings are `must`, sourced from `local-usability-audit`.
Platform conformance likewise follows the lock's Platform section:
Wayland-first, `xdg-desktop-portal` under Hyprland for declared
Linux services, and native adapters preserving the same contract
for Android/Windows. A lock with no Platform section cannot support
the portal rule class — that absence is reported, not passed over.

## Quality gates

- Baseline loaded from the surface's own lock, named in the report.
- Zero `must` at handoff; `drift` zero or itemised as accepted.
- Score and tier counts stated; checker's blind spots stated.
- Portal rule class run when the lock declares platform services;
  when it cannot run, the missing Platform section is named.
- No finding suppressed without a named reason in the summary.
