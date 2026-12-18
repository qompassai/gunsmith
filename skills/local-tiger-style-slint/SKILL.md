---
name: local-tiger-style-slint
description: >
  Write or review Slint in the Owner's Tiger Style: safety-first standard for the
  estate's one game face (Slint 1.19.1) with explicit contracts, bounded work,
  and disciplined ownership. Use when writing, regenerating, refactoring,
  reviewing, or debugging .slint files and their Rust hosts — app shells, game
  faces, editor surfaces (rig editor, workbench, lumen editors), menus,
  panels, and dialogs. Covers the exact version pin, component structure,
  property/state discipline (view state vs document state, host owns logic),
  globals for app-wide settings, the editor command-stack standard,
  software-renderer limits, and dual-usability (hand use plus surgical code
  drive). Motion values are NOT here: motion review is local-review-ui-motion
  (gate) and motion audit is local-improve-ui-motion — this skill owns Slint
  language/surface style only. Trigger keywords: Slint, .slint, component,
  AppWindow, slint-build, animate block, callback, global, software renderer,
  command stack editor.
license: Apache-2.0
compatibility: >
  Requires the pinned Slint 1.19.1 crates (slint + slint-build, exact
  pin) and a Rust host. Built for the estate's Slint surfaces (torogao
  apps, MoonDeep mobile, lumen editors, the rig editor, the desktop
  workbench); usable by any coding agent that can read the guide and
  invoke cargo.
metadata:
    evidence:
        strength: self-reported
        supporting-families: 0
        maturity: unrated
    language: slint
    lsp: not-configured
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Slint

## Purpose

Apply the Owner's Tiger Style standard to Slint surfaces. Priority order,
always: **Safety > Performance > Developer Experience.** In Slint,
safety means the surface cannot reach state it was not handed, an
editor surface cannot mutate its document outside the command stack,
and motion can never endanger the user (OE-1b). The full guide lives
in [references/TIGER_STYLE_SLINT.md](references/TIGER_STYLE_SLINT.md);
this file is the operational core. When the two disagree, the full
guide wins.

## Boundary — read this first

- **This skill** owns Slint language and surface style: how
  components, properties, callbacks, globals, and hosts are shaped.
- **`local-review-ui-motion` is the motion gate.** It reviews one
  diff and renders Block/Approve against the Ten Standards with exact
  values (durations, easing tokens, the `// frequency:` header,
  `ui_motion_check` step 0). Never restate, approximate, or
  re-derive its values here — cross-reference it.
- **`local-improve-ui-motion` is the motion audit.** It surveys a
  whole surface's motion and writes execution plans; it never writes
  source. Whole-surface motion questions go there.
- Character animation goes to `local-animate-a-character`; animated
  interface text to `local-kinetic-ui`. This skill does one thing.

## Workflow

1. Pin the face exactly: `slint = "=1.19.1"` and
   `slint-build = "=1.19.1"` in the crate, `build.rs` running
   `slint_build::compile(...)` (the fg-dialoguepanel proof harness
   shape). Slint 1.19.1 is the estate's one game face; a version move
   is a deliberate act, never a drift.
2. Decide the state split before writing markup: what is document
   state (owned by the Rust core), what is view state (selection,
   form edits, panel visibility — owned by the surface), and what is
   app-wide settings state (a `global`). Write the split down in the
   crate, not in memory.
3. Lay the surface out as components that map to that split: the
   root window composes; child components receive data through
   properties and report intent through callbacks. A component that
   reaches past its properties for state is a design smell.
4. Wire the host so the core is the only logic: the `.slint` side
   declares structure and presentation; the Rust side owns data,
   validation, and every effect. The toolbench is the pattern of
   record: its form is generated from the registry's own schemas at
   runtime and `invoke` delegates to the one registry core — the
   surface contains no tool implementations and no parameter copies.
5. Review against the checklist below before calling the surface
   done. Any motion in the diff then goes through
   `local-review-ui-motion`; this checklist does not approve motion.

## Operating Rules

- **Property discipline.** Declare direction on every property
  (`in`, `out`, `in-out`) and mean it: `in` is data the host hands
  down, `out` is read-back, `in-out` is a negotiated value — reach
  for `in-out` last, because it hides who owns the write. Models
  carry lists; callbacks carry intent. A callback that passes a
  whole document back for the host to diff is a contract failure —
  name the intent and its payload.
- **View state is not document state.** Selection, form edits, and
  run results are view state and may live in the surface (the
  toolbench mutates no state of its own; a run is exactly the core
  call). The moment state must survive, undo, or be inspected, it is
  document state and belongs to the core behind the surface.
- **Editor surfaces follow the command-stack standard** (Owner
  adopted 2026-11-30,
  `~/workspace/fyrox-adaptation-review-20261130/EDITOR-COMMAND-STACK-STANDARD.md`):
  all mutations flow through named commands (execute/undo/redo,
  data payloads, inspectable stack); no direct-mutation path exists
  — no inspector write path, no debug or automation back door. The
  lumen rig/canon editors are the implementation of record:
  document fields private, builders capture before-values so undo
  is exact, the Slint bins mutate only via
  `stack.execute/undo/redo` (grep-verifiable), and a mutation that
  cannot be expressed as a command is a defect in the command
  vocabulary, never an exemption.
- **Globals are for app-wide settings only.** The estate pattern is
  the `MotionSettings` global carrying `reduced-motion`, consumed by
  components' animate blocks. A global consumed by many bindings is
  a binding-graph cost (the motion gate flags animating one); never
  park document state in a global to dodge a property.
- **The software renderer is a real target.** Estate editor
  surfaces run it (creator-ui, toolbench). Transforms do not exist
  there — a transform entrance is a silent pop — so surfaces that
  can fall back to it need an opacity-only path (the gate owns the
  motion verdict; this skill owns remembering the renderer exists
  when the component is shaped).
- **Bound the surface.** Lists render from models with known
  provenance and bounded size; generated forms derive field count,
  kinds, and required flags from the schema of record at runtime,
  never from a hand-copied parameter list (a hand copy fails the
  toolbench's form-generation census by construction). Refusals from
  the core (missing required field, unparsable value, disabled
  tool) surface by name in the surface, typed — never swallowed
  into a generic error pane.
- **Dual usability is an acceptance criterion, not a nicety.**
  Every surface ships fully usable two ways: by hand, and to
  surgical precision through code. The proven shapes: headless
  modes on the same binary (the toolbench's `--dump` census and
  `--call <tool> <args-json>`), the headless testing backend
  (`i-slint-backend-testing`) for UI smoke tests, and parity tests
  asserting the hand surface's outcomes equal the code face's
  byte-for-byte (parsed-JSON equality where an envelope differs,
  with the difference named, never smoothed over).
- **Names carry domain meaning.** Components are named for the
  surface concept (`DialoguePanel`, `AppWindow`), properties for
  the data they carry, callbacks for the intent they report. No
  `data2`, no anonymous catch-all properties.
- **Comments explain why**, including settled tradeoffs a later
  lane must not re-litigate (a clock-driven ambient cycle that is a
  surface's stated architecture is recorded as such in the file).

## Output Contract

Slint you produce for the Owner must: compile against the exact 1.19.1
pin, keep document state in the Rust core with the surface holding
only view state, route every editor mutation through the command
stack, declare property directions honestly, derive any generated
form from its schema of record, refuse by name on bad input, and
ship a code-drive path (headless mode or testable surface) beside
the hand surface. Motion values come from
`local-review-ui-motion`'s standards, never from this skill.

## Review Checklist

- [ ] Exact Slint pin (`=1.19.1` for both crates); `build.rs` compiles the `.slint` of record.
- [ ] State split written down: document vs view vs global settings.
- [ ] Every property's direction declared and honest; callbacks carry named intent.
- [ ] No logic in the surface that the core owns; no parameter or schema copies.
- [ ] Editor surface: all mutations via named data-carrying commands; no direct-mutation path (grep the bins).
- [ ] Globals hold app-wide settings only; no document state parked in one.
- [ ] Software-renderer fallback considered for any transform-based shape.
- [ ] Generated forms/lists derive from the schema/model of record at runtime.
- [ ] Core refusals surface by name, typed, in the surface.
- [ ] Code-drive path exists and parity with the hand surface is tested (half validation / half adversarial, per family core).
- [ ] Motion handed to `local-review-ui-motion`; whole-surface motion questions to `local-improve-ui-motion`.

## Sources

- Slint 1.19.1 as the one game face: `~/MEMORY.md`; proof harness
  `~/workspace/fg-dialoguepanel-proof-20261130/RECORD.md` (exact pin,
  `slint_build::compile`, `MotionSettings` consumption, compile +
  construction gates).
- Surface shape and parity discipline:
  `~/workspace/dual-usability-rewrites-20261201/TOROGAO-TOOLBENCH-RECORD.md`
  (schema-generated forms, no state of its own, `--dump`/`--call`,
  headless UI smoke, reduced-motion property, software renderer).
- Command-stack implementation of record:
  `~/workspace/dual-usability-rewrites-20261201/LUMEN-EDITORS-RECORD.md`
  (private document fields, before-value builders, bins mutate only
  via the stack, grep-level no-direct-mutation gate).
- The standard itself:
  `~/workspace/fyrox-adaptation-review-20261130/EDITOR-COMMAND-STACK-STANDARD.md`
  (adopted 2026-11-30; named consumers the torogao rig editor and
  the desktop workbench).
- Motion ownership: `~/workspace/custom-skills/local-review-ui-motion/SKILL.md`
  and `~/workspace/custom-skills/local-improve-ui-motion/SKILL.md`
  (their boundary statements, mirrored here from this side).
- Family shape: `local-tiger-style-rust` and
  `local-tiger-style-typescript` SKILL.md (frontmatter, Purpose /
  Workflow / Operating Rules / Output Contract / Review Checklist).
  Note: the Tiger Style family's frontmatter convention carries no
  Bloch `origin_lane`/`content_label` fields, so this skill follows
  the family and carries none; its Bloch posture is stated here
  instead — origin_lane: estate-wide (qompass + ntranch surfaces),
  content_label: sfw.
