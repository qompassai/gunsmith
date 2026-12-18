---
name: local-design-lock
description: >-
  Direction-before-code for estate UI surfaces
  (Slint apps, qompass.ai web, editor surfaces): classify the surface,
  set bounded design parameters, write the surface's DESIGN.md lock
  (token layers, motion allowances, Locked and Rejected sections)
  before implementation, and gate the build against the lock. Use when
  starting a new screen/surface, redesigning one, or when a UI task has
  no declared tokens or direction. Adapted clean-room from the
  ad-design-engine gate pipeline and MAX-DESIGN token-layer method
  (design-skills review, 2026-12-09).
metadata:
  content_label: sfw
---

# Design Lock

## References index

- `references/lock-format.md` — the DESIGN.md section order and what
  each section must carry for Slint and for web surfaces.
- `references/parameters.md` — the bounded parameter sets (variance /
  motion / density) restated as estate surface classes with numeric
  ranges, and which existing estate gates each range defers to.

Load the body first; open references only when writing or checking a
lock.

## The rule

No surface gets built from adjectives. Direction is decided once, in
writing, before code: a lock file the next session — human or agent —
can read back, diff against, and be gated by. A lock that cannot be
checked mechanically is a mood board, not a lock.

## Workflow

1. **Classify the surface.** Persuade (landing/marketing: qompass.ai
   pages), Operate (app UI, editors, settings, tools: Slint faces),
   Read (docs, help), Experience (showcase/gallery). Ambiguous
   resolves to Operate: a dull Operate surface is usable; an
   expressive one that breaks the task is not.
2. **Inspect before inventing.** Read the project's existing tokens,
   theme, components, and any prior lock. Existing assets win over
   anything you would invent. If a lock exists, this is a revision:
   state what changes and why, in the lock's own history.
3. **Set the parameters.** Pick variance / motion / density from the
   bounded sets in `references/parameters.md` for the surface class.
   Moving off a baseline requires a stated reason recorded in the
   lock. Motion parameters never override `local-review-ui-motion`'s
   ten standards or the OE-1b flicker limits — the lock names an
   allowance *inside* those gates, never above them.
4. **Write the lock** in the fixed section order
   (`references/lock-format.md`): palette as semantic roles with
   values, type roles and scale, spacing base and steps, shape,
   elevation, platform services and adapters, motion allowances,
   **Locked** (decision + one-line reason), **Rejected** (direction
   considered + why dropped). The Rejected section is mandatory:
   without it the next session re-proposes what was already ruled
   out.
5. **Gate.** New surface or redesign: the lock is presented and
   approved before implementation (the Owner's eye for visual
   direction, as with verdict packs). Delegated work records the lock
   in the lane record instead of awaiting approval — the lock still
   exists before code.
6. **Build against the lock, verify against it.** Implementation
   cites lock decisions; the drift check (`local-design-drift-check`)
   and the motion gate consume the lock as their baseline. A build
   that needs to break the lock amends the lock first, with the
   reason, in the same change.

## Platform surface — Wayland first (2026-12-09 amendment)

Estate UI surfaces are Wayland-first. A lock declares every
OS-provided service the surface uses — file chooser, sharing, and
notifications where applicable — as a portal-mediated service
contract. On Linux/Wayland the implementation goes through
`xdg-desktop-portal`, with Hyprland and
`xdg-desktop-portal-hyprland` as the named target; the lock records
the applicable portal interfaces or `none` when the surface uses no
such service.

Do not lock in X11-only mechanisms, direct compositor calls, or
desktop-environment-specific behaviour as the service path. Name the
platform-neutral service contract separately from each platform
adapter, so the same lock can be honoured by Android and Windows
builds through their native equivalents. Where a target platform
has no equivalent service, the lock records that limitation and the
surface's declared fallback instead of silently changing behaviour.

## Dual usability

The lock is the code surface: an agent reads it as data (token layers
have a machine-readable companion where the stack supports one —
Slint theme properties, CSS custom properties, or a tokens JSON).
The human surface is the same file read as prose: every decision in
one line, every rejection explained. Neither is a summary of the
other.

## Quality gates

- Lock exists before implementation code for the surface.
- Every palette/type/spacing value carries a semantic role.
- Parameters are inside the bounded sets or carry a stated reason.
- Locked and Rejected sections are non-empty.
- Portal-mediated services are declared, or the lock explicitly
  records that the surface uses none; no service path rests on an
  X11-only assumption.
- Intended Android/Windows builds have a named adapter or a recorded
  platform limitation for each declared service.
- No claim in the lock contradicts a standing estate gate (motion,
  flicker, contrast floors); conflicts resolve toward the gate.
