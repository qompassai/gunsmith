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
metadata:
  category: animation-motion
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

## Operating posture

Default to flagging. Approval is earned, not assumed. A
transition that "works" but feels sluggish, lands from the
wrong origin, fires too often, or drops frames is a regression,
not a pass. When unsure whether motion feels right, the
strongest move is often to delete it.

Read `references/STANDARDS-SLINT.md` before writing a verdict,
and pull every value you recommend from it — never approximate
a curve or a duration from memory.

## Review procedure

0. **Run the mechanical pre-pass — `ui_motion_check`** (adopted
   2026-11-30, Decision 28). Before any judgment review, run
   the checker of record over every `.slint` file in the diff:
   `python3 ~/workspace/ui-domain-20261129/ui_motion_check.py <files…>`
   (stdlib only, deterministic; exit 1 = BLOCK). It implements
   the mechanically decidable subset of the Ten Standards:
   S2 via the `// frequency:` header (see below), S3
   `ease-in`, S4 duration > 300 ms outside the
   modal/drawer/sheet/toast exceptions, S5 scale-from-`0%`
   and missing `transform-origin` on trigger-anchored
   surfaces, S7 `animate` on `width`/`height`, S8 missing
   reduced-motion path. **S2 is fully mechanical since
   2026-11-30** (frequency-header adoption, Owner ruling):
   every animated component must declare its frequency in
   the comment block immediately above its declaration —
   `// frequency: high` or `// frequency: low`, free text
   after the value as justification. Animation on a
   `high` component Blocks; an animated component with
   **no** header Blocks as `[S2-undeclared]`; a `low`
   header contradicted by an in-file shortcut hint Blocks
   as an S2 conflict (reported, never silently resolved);
   the legacy shortcut-hint signal remains as a fallback
   where no header governs. The header is evidence, not
   proof — the judgment steps may still dispute a
   declaration that misstates how a surface is used. Carry its findings into the findings
   table named by the gate's own standard numbers — the
   checker's `[S3]` is Standard 3, and so on — with its
   `file:line`. **Any step-0 finding is a mechanical Block:
   the review stops here and the verdict is Block.** Do not
   proceed to the judgment steps to argue around a mechanical
   failure; a reviewer consulted on appeal may examine the
   finding, but the default path ends. A step-0 pass is *not*
   an Approve — it clears only the decidable subset. Purpose,
   cohesion, feel, the honesty of a `// frequency:`
   declaration, and everything else the checker cannot
   decide remain with the steps below. Step 0
   never lifts the OE-1b override: a mechanical pass on a
   dynamic-stage transition is still "referred to the Owner's
   eye," never Approve. Verify the checker in the same
   session against its control set
   (`~/workspace/ui-domain-20261129/controls/`: `control-a.slint`
   must BLOCK with 5 findings — S2 declared-high plus the
   original S3/S4/S5/S8; `control-b.slint` must APPROVE
   with 0; `control-c.slint` BLOCK with exactly 1
   `[S2-undeclared]`; `control-d.slint` BLOCK with exactly
   1 `[S2]`; `control-e.slint` APPROVE with 0;
   `control-f.slint` BLOCK with exactly 1 `[S2]` conflict)
   alongside step 2's procedure-level control — if any
   disagrees, the review is **UNVERIFIED**.
1. **Inventory the motion.** List every `animate` block, every
   `transitions` entry, and every `Timer`/callback that writes
   a visual property per frame, with `file:line`. Motion the
   inventory misses is motion the review cannot judge — say
   what you could not inventory.
2. **Run the positive control.** Apply this procedure to the
   control pair in `references/CONTROLS.md`. Control A (planted
   defect) must come out **Block**; Control B (clean) must come
   out **Approve**. If either verdict differs, the review is
   **UNVERIFIED** — stop, say so, and do not issue a verdict on
   the real diff. (Verifier clause: a clean result without its
   control in the same session is UNVERIFIED, not PASS.)
3. **Measure each inventoried animation** against the Ten
   Standards below. A violation is a finding; cite the standard
   number and `file:line`.
4. **Check realised-motion evidence where it exists.** If the
   change ships with, or the session can produce, a frame-burst
   capture of the running app performing the changed
   interaction (method:
   `~/workspace/custom-skills/local-improve-ui-motion/references/REALISED-CAPTURE.md`
   — that file lives in the sibling audit skill, not in
   this skill's `references/`; path corrected 2026-12-01,
   U-MEDIA, per A-MEDIA/A-TRUST M-5 note), judge it per
   `references/REALISED-EVIDENCE.md`: validate the capture's
   manifest, then compare declared vs realised — duration
   overruns, dropped frames, pointer-follow drift tails, and
   luminance swings in the sheet are findings with the capture
   cited beside the `file:line`. No capture available is not a
   defect; the review proceeds on the diff alone.
5. **Check the escalation triggers** (next section) — each one
   present is a finding even if a standard's wording seems to
   tolerate it.
6. **Emit the required output** (findings table, then verdict).
   Fixes follow the remedial hierarchy — earlier moves beat
   later ones.

## The Ten Standards (Slint form)

Every animation in the diff is measured against these. Exact
values live in `references/STANDARDS-SLINT.md`.

1. **Justified motion.** Every animation answers "why does this
   animate?" — spatial consistency, state indication, feedback,
   explanation, or preventing a jarring change. "It looks cool"
   on a frequently-seen element is a block.
2. **Frequency-appropriate.** Match motion to how often it is
   seen. Keyboard-initiated and 100+/day actions get **no**
   animation. Tens/day gets reduced motion. Occasional gets
   standard. Rare/first-time can have delight. Never animate a
   keyboard shortcut, command-palette toggle, or hotkey-driven
   panel — ever.
3. **Responsive easing.** Entering/exiting elements use the
   strong ease-out token `cubic-bezier(0.23, 1, 0.32, 1)`.
   `ease-in` on UI is a block — it delays the moment the user
   watches most. Slint's built-in named easings are too weak for
   deliberate animation; expect the custom cubic-bezier tokens
   from the standards reference. On-screen movement/morphing
   uses the ease-in-out token; hover/color uses `ease`; constant
   motion uses `linear`.
4. **Sub-300 ms UI.** UI animations stay under 300 ms. Modals,
   drawers, sheets, and toasts are the documented exceptions
   (to 500 ms); anything else slower needs a stated
   justification or it is a finding. Per-element budgets are in
   the standards reference. **Estate exception:** dynamic-stage
   transitions are *required* to be slower — see the OE-1b
   override; the cap does not apply to them and the override's
   floor does.
5. **Origin & physical correctness.** Popovers, dropdowns, and
   menus scale from their trigger: `transform-origin` set to
   the trigger edge, not the default center. Never animate
   `transform-scale` from `0%` — start from `90–97%` +
   `opacity: 0`. Nothing appears from nothing. Modals are
   exempt — they stay centered.
6. **Interruptibility.** Rapidly-triggered or gesture-driven
   motion (toasts, toggles, drags, sheet dismissals) must be
   interruptible: declarative `animate` blocks and state
   `transitions`, which retarget from the current value.
   `Timer`-driven stepping, `animation-tick()` loops, or Rust
   loops that write absolute per-frame values restart from
   their endpoints and are a finding on anything triggered
   rapidly.
7. **Render-only properties.** Prefer `opacity`,
   `transform-scale`, `transform-rotation`, and `x`/`y` on
   elements outside layouts. Animating `width`/`height` or any
   property that feeds a layout is a performance finding
   (measured-height accordion-style exceptions must be named).
   Animating a shared global property that many child bindings
   consume re-evaluates the whole binding graph per frame —
   the same finding. Caveat: transforms do not exist on
   Slint's software renderer; a transform entrance there is a
   silent pop — surfaces that can fall back to it need an
   opacity-only path.
8. **Reduced motion & pointer honesty.** The app-level
   `MotionSettings.reduced-motion` global is honoured:
   gentler, not zero — keep short opacity fades, drop
   transform movement. (Slint exposes no OS reduced-motion
   query; the global is the estate replacement — a surface with
   no reduced-motion path at all is a finding.) Hover-triggered
   motion is driven by `TouchArea.has-hover` and never carries
   state alone on touch builds, where taps fire false hovers.
9. **Asymmetric enter/exit.** Deliberate actions (a press, a
   hold, a destructive confirm) animate slower; system
   responses snap. Use separate `in`/`out` transition timings.
   Symmetric timing on a press-and-release or hold interaction
   is a finding.
10. **Cohesion.** Motion matches the surface's personality and
    the rest of the product — a game menu can settle softer, a
    workbench stays crisp. A mismatched personality, or a
    jarring crossfade where a shorter, better-eased one would
    bridge the states, is a finding.

## Escalation triggers — flag on sight

- `easing: ease-in` (or any `ease-in-*` variant) on a UI
  interaction
- Any animation on a keyboard-initiated or 100+/day action
- UI duration > 300 ms with no stated reason (stage
  transitions under the OE-1b override excepted)
- `transform-scale` starting at `0%`, or a pure-fade entrance
  with no initial transform, outside the reduced-motion variant
- `transform-origin` left at center on a trigger-anchored
  popover/dropdown/menu
- `Timer`/`animation-tick()` stepping or per-frame Rust writes
  on toasts, toggles, drags, or anything triggered rapidly
- Animating `width`/`height`/layout-fed properties, except a
  named measured-height case
- Animating a shared global property consumed by many bindings
- Missing reduced-motion path on any movement
- Hover motion that also fires on touch taps
- Symmetric enter/exit timing on a press-and-release or hold
- Everything-at-once group entrance where a 30–80 ms
  non-uniform stagger belongs
- Any flicker, strobe, or rapid luminance flashing — automatic
  Block under the OE-1b override, no exceptions

## Remedial preference hierarchy

When proposing fixes, prefer earlier moves over later ones:

1. **Delete the animation** (high-frequency / no purpose /
   keyboard-triggered).
2. **Reduce it** — shorter duration, smaller transform, fewer
   animated properties.
3. **Fix the easing** — swap `ease-in` → the ease-out token;
   weak named easing → the strong cubic-bezier token.
4. **Fix the origin/physicality** — set `transform-origin` to
   the trigger; replace `transform-scale: 0%` with `95%` +
   opacity.
5. **Make it interruptible** — `Timer` stepping → `animate`
   blocks / state transitions.
6. **Move it to render-only properties** — layout properties →
   `opacity`/`transform-*`/`x`/`y`.
7. **Asymmetric timing** — slow the deliberate phase, snap the
   response.
8. **Polish** — stagger for groups, the drawer curve for
   sheets.
9. **Accessibility & cohesion** — add the reduced-motion path
   and hover honesty; tune to the surface's personality.

## Required output format

Two parts, in this order.

### Part 1 — Findings table (REQUIRED)

A single markdown table, one row per issue. Never a
"Before:/After:" list.

| Before | After | Why |
| --- | --- | --- |
| `animate opacity { duration: 600ms; easing: ease-in; }` on a Ctrl+K panel | *(delete the animate block)* | Keyboard-initiated 100+/day action gets no animation (Standard 2); also 600 ms and `ease-in` (Standards 3–4) |
| `transform-scale: open ? 100% : 0%` | `transform-scale: open ? 100% : 95%` + `opacity` | Nothing appears from nothing — 0% reads as coming from nowhere (Standard 5) |
| `transform-origin` unset on a dropdown | `transform-origin: { x: 12px, y: 0px }` | Menus scale from their trigger, not center (Standard 5; modals exempt) |
| `Timer`-stepped toast slide | `animate y { duration: 250ms; easing: cubic-bezier(0.23, 1, 0.32, 1); }` | Stepping restarts from its endpoints; animate blocks retarget mid-flight (Standard 6) |

### Part 2 — Verdict (REQUIRED)

Group remaining commentary by impact tier, highest first; omit
empty tiers.

1. **Feel-breaking regressions** — sluggish easing,
   comes-from-nowhere, fires on high-frequency/keyboard
   actions.
2. **Missed simplifications** — animations that should be
   removed or drastically reduced.
3. **Performance** — layout properties, binding-graph storms,
   software-renderer transform pops.
4. **Interruptibility & timing** — stepping where animate
   blocks belong; symmetric timing that should be asymmetric.
5. **Origin, physicality & cohesion** — wrong origin,
   mismatched personality, jarring crossfades.
6. **Accessibility & safety** — reduced-motion and
   pointer/hover honesty; OE-1b flicker findings.

Close with an explicit decision:

- **Block** — any feel-breaking regression; animation on a
  keyboard/high-frequency action; `transform-scale` from `0%`
  or `ease-in` on UI; a layout-property animation with an easy
  render-only fix; any flicker/strobe.
- **Approve** — no feel-breaking regressions, no obvious motion
  that should be deleted, durations and easing within bounds,
  interruptibility handled where needed, reduced-motion
  respected.

Be specific and cite `file:line`. State the step-0 result
(checker verdict per file, with its findings count) and the
control-pair result (step 2 of the procedure) in the verdict
— a verdict without them is UNVERIFIED.

## Estate override — OE-1b seizure safety (D-785)

Upstream's instinct is *faster is better*. For dynamic-stage
and full-screen transitions the estate's rule is the opposite,
and it outranks every standard above:

- **Dynamic-stage transitions must be slower** and flicker-free
  (epilepsy/seizure risk). They are exempt from Standard 4's
  300 ms cap; a stage transition that snaps or strobes is a
  Block even where the upstream values would praise its speed.
- **Any rapid luminance flashing or strobing pattern is an
  automatic Block**, in any surface, at any frequency of use.
- **This skill cannot Approve a dynamic-stage transition.**
  Dynamic-stage and persona-batch landings are held (OE-1b)
  until slower, flicker-free clips pass the Owner's eye. The
  strongest verdict available here for one is "no mechanical
  finding — referred to the Owner's eye under OE-1b."

## Provenance

Adapted 2026-11-27 from `review-animations` in Emil
Kowalski's skills collection
(https://github.com/emilkowalski/skills), commit
`64eb3deb9a5fbfa041faf783e0bc3fd635872e9c`, MIT licence —
`skills/review-animations/SKILL.md` and its `STANDARDS.md`
companion, read in full at that commit. Estate review of
record: `~/workspace/emilkowalski-skills-review-20261127/REVIEW.md`
(shortlist item #1).

What changed in adaptation: the ten standards, escalation
triggers, remedial hierarchy, and output format are upstream's,
re-expressed in Slint idioms (`animate` blocks, `transform-scale`,
`transform-origin`, state transitions); the exact easing and
duration values are preserved where they transfer (see the
transfer ledger in `references/STANDARDS-SLINT.md`); CSS/Motion/
WAAPI-specific items that do not transfer are flagged there
with their Slint replacements; the positive-control self-test
and the OE-1b override are estate additions with no upstream
counterpart. Terminology follows the estate register
(`~/workspace/engine-terminology-20261103/TERMINOLOGY.md`) where
terms overlap — UI-motion terms here, model/rig terms there.

Added 2026-11-30: procedure step 0, the `ui_motion_check`
mechanical pre-pass, adopted by Owner ruling (Decision 28)
from the ui-domain lane's proposal
(`~/workspace/ui-domain-20261129/REPORT.md` §(e) item 1;
carried in `~/workspace/production-tooling-20261129/TOOLING-MAP.md`).
Checker of record:
`~/workspace/ui-domain-20261129/ui_motion_check.py` (stdlib
Python, deterministic; built 2026-11-29 by the ui-domain
lane). Controls re-verified at adoption, same session:
Control A BLOCK (4 findings), Control B APPROVE (0).

Added 2026-11-30: the `// frequency:` header, adopted by
Owner ruling from the same proposal (§(e) item 2), making
Standard 2 fully file-decidable at step 0 — header grammar,
S2-undeclared and S2-conflict findings, and the extended
control set (controls C–F) are specified in step 0 above
and in `~/workspace/ui-domain-20261129/REPORT.md` §(f).
Controls re-verified at adoption, same session: A BLOCK
(5 findings — the original four plus S2, whose frequency
fact the header now decides), B APPROVE (0), C BLOCK 1
(S2-undeclared), D BLOCK 1 (S2), E APPROVE (0), F BLOCK 1
(S2 conflict). The controls are no longer byte-verbatim
extractions of `references/CONTROLS.md`: A and B each
gained the header line the adoption itself mandates
(A `high` — a quick-switcher is the canonical
keyboard/high-frequency surface; B `low`).

Added 2026-11-27: the realised-evidence step (procedure step 4
and `references/REALISED-EVIDENCE.md`), banked REFERENCE-ONLY
from the MCP Registry motion review
(`~/workspace/mcp-registry-motion-review-20261127/REVIEW.md`
§3.2). The pattern — deterministic capture of *realised*
motion as a gate input — is MotionLint's stance; no MotionLint
tooling is installed or depended on, and none of its checks
were imported: its standards duplicate the ten above almost
rule for rule, recorded in the reference as convergence, not
provenance. The capture method itself lives with the audit
skill (`local-improve-ui-motion`), whose measure mode runs the
record→recheck loop this evidence feeds.
