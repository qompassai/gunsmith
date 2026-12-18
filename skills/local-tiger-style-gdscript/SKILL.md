---
name: local-tiger-style-gdscript
description: >
  Write or review GDScript code in the Owner's Tiger Style: safety-first GDScript
  standard with explicit contracts, bounded work, and disciplined ownership.
  Use when writing, regenerating, refactoring, reviewing, or debugging
  GDScript - especially gameplay logic, tools, and data code in Godot 4
  projects that must behave identically in the editor and in exported builds.
  Toolchain pairing: the Godot editor's built-in language server for LSP (TCP,
  port from GDScript_Port, default 6005), gdformat for formatting and gdlint
  for linting (both from the godot-gdscript-toolkit; neither is installed on
  the reference machine, so format/lint gates there are honestly absent), and
  the Godot editor's built-in DAP server (default port 6006) for debugging.
  Covers static-typing discipline, assert-is-debug-only validation, bounded
  frame work and loops, signal and scene-tree ownership, and half-adversarial
  test splits. Trigger keywords: GDScript, Godot 4, class_name, signals,
  _process, typed arrays, gdformat, queue_free.
license: Apache-2.0
compatibility: >
  Requires Godot 4 (reference build 4.7.2) with its editor language server for LSP and DAP support; gdformat/gdlint from the godot-gdscript-toolkit are the catalogued formatter and linter where installed. Built for Neovim with the Owner's diver config (lsp/gdscript_ls.lua, formatters/gdformat.lua, linters/gdlint.lua, lua/dap/godot.lua); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    evidence:
        strength: independent
        supporting-families: 2
        maturity: corroborated
    language: gdscript
    lsp: gdscript
    formatter: gdformat
    dap: godot
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style GDScript

## Purpose

Apply the Owner's Tiger Style standard to GDScript. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_GDSCRIPT.md](references/TIGER_STYLE_GDSCRIPT.md);
this file is the operational core. When the two disagree, the full
guide wins.

## Workflow

1. Declare the target up front: Godot 4 minor version (reference:
   4.7.2) and whether the file runs in the editor (`@tool`), in game,
   or both. Editor code paths are production code with another user.
2. Lay the file out in the official order: `@tool`, `class_name`,
   `extends`, docstring, signals, enums, constants, `@export`
   variables, member variables, `@onready` variables, methods.
   Constants carry the bounds; the layout is the table of contents.
3. Validate external input (save data, network payloads, user text,
   level data) with explicit checks that return or error visibly.
   `assert()` is **not** validation: asserts are stripped from
   release builds, so rejection that must survive export is ordinary
   control flow.
4. Bound everything with named constants: loop counts, entities per
   frame, string sizes, dictionary keys, physics queries per tick.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every public function answers: permitted
  inputs, rejected inputs and their outcome, max work (including per
  frame), what state changes, failure behaviour.
- **Errors:** return `Error` codes or a documented result shape for
  expected failures, in the engine's own idiom; use
  `push_error`/`push_warning` for diagnostics that must reach the
  debugger. Never fail silently: a function that cannot do its job
  says so in a channel the developer will see.
- **Bound everything.** `_process`/`_physics_process` work is bounded
  per call; spawns per frame, retries, and pathfinding calls carry
  named maxima. A loop over a dictionary whose keys come from data
  is unbounded until proven otherwise.
- **Control flow:** early returns for invalid cases; `match` for
  shape dispatch with a default arm that errors, not one that
  pretends the unknown case away. Guard deep nesting with extraction.
- **Absence discipline:** `null` is a value nodes and variants carry
  deliberately. Test node references with `is_instance_valid()` after
  any `await` or free could have intervened; distinguish "key absent"
  from "value is null" in dictionaries (`has()` before access).
- **Names:** `snake_case` functions/variables, `PascalCase` class
  names (`class_name`), `SCREAMING_SNAKE_CASE` constants, signal
  names in past-tense `snake_case` (`health_changed`). Units in names
  (`speed_px_per_s`, `timeout_msec`).
- **Typing:** declare types on variables, parameters, and returns
  wherever the type is known (`var count: int`, `Array[Enemy]`).
  Static typing is the cheap test suite that runs at parse time;
  untyped Variant soup forfeits it. `as` casts are checked — code
  that must not fail uses `is` first.
- **Formatting:** gdformat (godot-gdscript-toolkit) is the catalogued
  formatter; where it is not installed, the official GDScript style
  guide's layout is followed by hand (tabs for indentation, as the
  engine's own script editor produces). Do not invent a house indent.
- **Functions:** ordinary functions stay near or below 70 lines.
  Frame callbacks stay small enough to audit at a glance; heavy work
  is queued, chunked across frames, or moved off the frame path.
- **Resources:** a node owns its children and its `queue_free()`
  discipline; a `RefCounted` is freed by its last reference — know
  which lifetime each object has. A per-frame `load()` is a defect.
- **Security:** save files and network data are untrusted input.
  Never `Expression.execute` or `load()` a path built from data;
  never deserialize with `var_to_bytes`-style binary formats from
  the wire without a validated schema. `JSON.parse_string` results
  are Variants — validate shape before use.
- **Processes:** the game is the process; threads (`Thread`,
  `WorkerThreadPool`) are explicit, joined, and never touch the
  scene tree off the main thread. Anything blocking waits with a
  timeout the player cannot feel as a hang.
- **Determinism:** gameplay logic that must replay (tests, replays,
  netcode) takes randomness from a seeded `RandomNumberGenerator`
  passed in, never the global RNG. Frame timing is input, not constant.
- **Comments explain why**, not what. The `##` docstring on the class
  and public methods carries the public contract; the editor shows
  it in help, so write it like documentation, because it is.

## Output Contract

GDScript you produce for the Owner must: parse clean under
`godot --headless --check-only`, carry static types on its public
surface, validate boundary input with control flow that survives
release export (never `assert` alone), bound loops/spawns/frame work
with named constants, name node and resource ownership explicitly,
and keep frame callbacks auditable at a glance.

## Godot pack adaptation — reading and callback discipline (added 2026-12-16)

> **Marked extension section.** Added by the skills-adaptation
> tranche 2 lane (hatch `~/workspace/skills-adaptation-20261216/tranche2-godot/`),
> adapting in the estate's own words the `godot-gdscript-mastery`
> skill from the primo Godot skills pack (`/home/phaedrus/.godot/skills`
> on primo, a primo path), per the review in hatch
> `~/workspace/godot-skills-review-20261216/` (verdict ADAPT-AS-SKILL,
> rank (b)3, whose ruling was to fold this material into this existing
> skill rather than create a duplicate). Licence: none found anywhere
> in the source pack; treated as most permissive under the estate
> NO-LICENCE standard (Owner ruling 2026-12-16); the terms ledger
> records "licence: none found". No source prose or code copied. The
> rules below add to — and do not replace — the standard above; where
> they overlap, the stricter reading wins.

- **Typed signals are the contract.** Declare signal arguments with
  types (`signal item_collected(item: ItemResource)` in the source
  idiom). An untyped signal in decompiled code under RE study is a
  census observation, not a shape to imitate.
- **Connect through the signal object, never by string name.** The
  string form fails silently on a typo; the object form is checked at
  parse time. In code being read, string connects mark fragile wiring
  worth a finding.
- **Never combine `@onready` and `@export` on one variable.** The
  onready assignment runs after inspector values are applied and
  overwrites them; pick the one that owns the value.
- **Dictionary mutation iterates a snapshot.** Erasing keys while
  iterating the live dictionary is a runtime error class; iterate a
  duplicated key list. Lookups for possibly-absent keys use a
  defaulted `get`, with `has()` reserved for when absence itself is
  the signal (see Absence discipline above).
- **Callback shape is adjustable at the connection site.** Extra
  fixed context can be bound into a callable, and unwanted signal
  arguments can be unbound, so the receiving function's signature
  stays honest instead of growing dummy parameters.
- **`await` sequences are read as timelines.** An awaited signal or
  timer is a sequencing point: when reading decompiled code, record
  what is awaited, in what order, and what state the awaits assume —
  and re-validate node references after each one (the rule above).
  When writing, an await chain that needs cancellation or timeout is
  a state machine wearing a trench coat; write the state machine.
- **Pre-size bulk arrays.** A loop that appends thousands of entries
  pays repeated reallocation; `resize()` first when the final size is
  known. The same applies to any bulk collection built from data.
- **Prefer a static variable over a new autoload** for a small piece
  of shared state; an autoload is a project-level commitment and
  should be justified as one.
- **Node access is resolved once.** `%UniqueName` or a cached
  `@onready` reference for anything used more than once; path lookups
  inside frame callbacks are defects (already the standard above —
  repeated here because the source pack's reading material violates
  it often enough to be a recognisable smell).

## Review Checklist

- [ ] Boundary input validated without relying on `assert`.
- [ ] Loops, spawns, per-frame work bounded by named constants.
- [ ] Node references re-validated after `await`; dictionary absence
      tested with `has()` where it matters.
- [ ] Static types on the public surface; no unchecked `as` on data.
- [ ] Signals connected once, disconnected or freed with their owner;
      no anonymous leaks across scene changes.
- [ ] `load()`/`preload()` placement deliberate; per-frame loads are
      defects.
- [ ] Randomness for logic is seeded and injected; frame `delta` is
      treated as input.
- [ ] `godot --headless --check-only --script` clean for the file.
