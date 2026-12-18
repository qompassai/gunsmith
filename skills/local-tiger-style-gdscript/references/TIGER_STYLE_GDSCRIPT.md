<!-- TIGER_STYLE_GDSCRIPT.md — Independent language adaptation; no active scripts. -->
# Tiger Style for GDScript

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0 · **Target:** Godot 4 (reference build 4.7.2) ·
**Line width:** 100-column review target, subject to the formatter ·
**Function size:** 70 physical lines ordinary review threshold ·
**Platform emphasis:** Arch Linux; portable core with explicit OS adapters

Independent adaptation of TigerBeetle's Tiger Style and Tiger Style
for Lua v1.0 — not an official TigerBeetle standard. **MUST** is a
safety requirement; **SHOULD** is a default changeable with a documented
reason. Language facts and project policy are separate; size metrics
are review aids, never a reason to damage formatter output.

## 1. The contract

1. Preserve correctness, invariants, resource bounds, and authority
   boundaries.
2. Make resource use predictable; optimize measured costs.
3. Make the implementation easy to read, review, test, and maintain.

Reveal permitted inputs, failure outcomes, maximum work, mutable
state, resource owners, and success postconditions; a compiler check is
evidence, not a runtime trust boundary. Each public operation records
**input → validation → bounded computation → validated change → commit
→ cleanup** and whether failure leaves state unchanged, partially
updated, or requiring recovery — players meet the release build, where
debug checks are removed (§4).

## 2. Language and runtime assumptions

Declare and respect the Godot minor targeted (reference: 4.7.2):
typing, warnings, and builtins move between minors; validate against
the pinned editor.

- Dynamically typed with optional, gradual static typing. Typed code is
  checked at parse time by the editor and by
  `godot --headless --check-only`; untyped code defers every error to
  runtime.
- Everything is a `Variant` under the hood. Built-in value types (int,
  float, String, arrays, dictionaries) are distinct from
  `Object`-derived types (nodes, resources), which are reference types
  with explicit lifetimes (§8).
- `int` is signed 64-bit and wraps on overflow; `float` is a double in
  the engine's Variant.
- Contexts differ: editor (`@tool`), game, headless. A `@tool` script
  runs with the user's project open and unsaved work one call away —
  a trust boundary (§11).
- Signals, `await`, and the scene tree are the concurrency model.
  There are no exceptions.

Toolchain: editor LSP (TCP, `GDScript_Port`, default 6005) and DAP
(6006); `gdformat`/`gdlint` — **neither installed on the reference
machine** (probed 2026-10-17), so format/lint gates there are absent,
not passed; the headless parse gate is run. See
`toolchain-arch-sources.md`.

## 3. File and module layout

Official declaration order — also the file's table of contents:

1. `@tool` (and other global annotations) 2. `class_name` 3. `extends`
4. Class docstring (`##`) 5. Signals 6. Enums 7. Constants — the bounds
live here (§5) 8. `@export` variables 9. Public member variables
10. Private member variables (leading underscore) 11. `@onready`
variables 12. Methods: virtual callbacks (`_ready`, `_process`, …) in
engine order, then public, then private helpers.

One script, one concern: a second `class_name` means two files. Inner
classes hold small owned data shapes, not filing systems.

## 4. Assertions, errors, and absence

Never confuse the three mechanisms:

- **`assert()` is debug-only** — evaluated in editor play sessions and
  debug exports, **removed in release exports**. Use it for programmer
  invariants whose violation means "fix the code", never to reject
  player input, save data, or network data. Any check whose absence in
  release would corrupt state is control flow, not an assert.
- **Preconditions on external input** are explicit checks returning an
  `Error` or a fixed result shape, or `push_error` plus early return —
  identical in every build.
- **Postconditions** are verified before success is reported: a load
  has checked the resource `is` the expected type; a save promising
  durability has re-opened or stat'ed what it wrote.

Expected failures return an `Error` or a documented result shape,
same on every path. `push_error()` doesn't stop execution — pair it
with the early return; `push_warning()` is degraded-but-continuing.
Check engine `Error` returns (`FileAccess`, `DirAccess`, loads) at the
call site; a discarded `Error` is a finding, `OK` a value to compare,
not a hope. No transactions exist: validate → locals → commit members
last. Crashes (`null` access, untyped type errors) are bugs, not an
error model — typing moves them to parse time, tests find the rest.

Absence discipline:

- `null` is absence for objects/Variants. A freed reference is
  invalid, not merely null: after any possible free (`await`, signal,
  scene change), `is_instance_valid(ref)` is the only honest test.
- `dict.has(key)` distinguishes absent from present-with-null;
  `dict.get(key, default)` deliberately conflates them. `dict[key]` on
  a missing key returns `null`, and arithmetic on it crashes.
- Truthiness traps: `if 0`, `if ""`, and `if []` are false; `if "0"`
  is true. Compare explicitly against the value meant; truthiness of
  data is a review finding.
- `var x: int` defaults to `0`; `@export` comes from the scene,
  `@onready` from the tree — state any initial-value source the
  declaration doesn't show.
- `$Path`/`get_node()` on a missing path errors; `get_node_or_null()`
  is for genuinely optional nodes, and the optionality is the contract,
  stated where declared.

## 5. Bound everything; control flow

Bounds are `const`s at the top of the file, named with units:

| Quantity | Example | Why |
|---|---|---|
| Items processed | `ITEM_COUNT_MAX` | any loop over data-shaped input |
| Per-frame work | `SPAWNS_PER_FRAME_MAX` | the frame budget is the product |
| Entities alive | `ENEMIES_ALIVE_MAX` | scene tree size is memory and draw time |
| String/dictionary size | `PAYLOAD_BYTES_MAX`, `KEYS_MAX` | Variants from data are untrusted sizes |
| Retry attempts | `ATTEMPTS_MAX` | with the wait between attempts named |
| Pathfinding/queries | `QUERIES_PER_TICK_MAX` | physics/A* calls dominate profiles |
| Recursion depth | `DEPTH_MAX` | scene/data trees from files are input-shaped |

Check bounds where quantities grow; enforce per-frame budgets *in*
the callback with the remainder queued, not by hoping producers
behave. Check data totals before addition — overflow wraps (§6).

- Early returns for invalid cases; frame callbacks (`_process`,
  `_physics_process`) read top-down as guards, then work.
- `match` dispatch with a default arm (`_`) that errors, unless
  "anything else is fine" is genuinely the contract.
- `for` over arrays/ranges with the bound visible; `while` only with a
  counter or a guaranteed-shrinking condition. Dictionary iteration
  follows insertion order for dictionaries built by insertion; never
  build logic on data-shaped key order (§8).
- `await` is control flow with a lifetime hazard: everything after it
  runs later, possibly after the node was freed. Capture what's
  needed, `await`, then `is_instance_valid` before touching
  `self`-state.
- No recursion over input-shaped trees without `DEPTH_MAX`.

## 6. Numbers, collections, and data shapes

- Overflow wraps without signal; any total built from data uses the
  pre-addition check. Float comparisons use explicit epsilons
  (`is_equal_approx`) only where the contract is genuinely approximate
  — physics values yes, money and counts never.
- Names carry units: `speed_px_per_s`, `damage_points`, `timeout_msec`,
  `angle_degrees` vs `angle_radians` (some node properties are
  historically degrees; math APIs are radians — the name tells which).
- `delta` is seconds as a float; accumulate timers in named variables
  with named thresholds, not scattered `delta * k` expressions.
- Integer division truncates (`5 / 2` is `2`; floats give `2.5`; mixed
  promotes). `fmod`/`fposmod` and `%` differ on negative signs — pick
  and document where the value can be negative.
- **Typed arrays** (`Array[Enemy]`, `Array[int]`) are the contract:
  wrong-typed assignment errors, iteration is statically typed.
  External data (JSON, saves) arrives untyped and is converted through
  a validation function into typed arrays, never cast wholesale.
- **Dictionaries** are stringly-typed in practice: keys from data are
  untrusted (`KEYS_MAX`), access follows §4. For fixed shapes, a small
  class with typed fields beats a dictionary of key conventions.
- **Packed arrays** are the memory-efficient bulk shape and native to
  many engine APIs; prefer them hot. Strings are values; `StringName`
  is the interned, pointer-fast shape for often-compared identifiers,
  converted explicitly. `range(n)` allocates — hot loops use counters;
  `for i in n` is idiomatic.

## 7. State, functions, and scope

- A node's state is its members; its owner is the node. Others read
  via methods/signals, not member reach-in.
- Autoloads are global state: each docstring names what it owns; code
  that can take a dependency as an export does, for test substitution.
- Mutation during iteration is the classic trap: queue additions and
  removals (`queue_free` exists so end-of-frame deletion is safe) and
  apply them at the defined point.
- Loaded `Resource` instances are shared by default — mutating one
  mutates it for every holder. `duplicate()` (or
  `Resource.duplicate_deep` where nested) is the deliberate
  per-instance copy, visible in code.
- Typed public parameters/returns; docstring states the contract. A
  "sometimes String, sometimes null, sometimes int" return has none —
  split the shapes.
- Functions near/below 70 lines; frame callbacks shorter, orchestrating
  helpers. Safe defaults, short parameter lists; 8 arguments is a
  config class passed as one.
- Lambdas: small local behaviour only; a 30-line capturing lambda is
  a named function escaping review. `static func` is the pure home:
  no `self`, no tree, headless-testable.
- A local shadowing a member is a defect — GDScript warns; keep
  warnings at zero so the warning means something.
- `class_name` registers a **global** class in the project's global
  class cache: collisions are project-wide and the name is visible
  everywhere without import. Choose names as project API and prefix
  project-wide utilities (§11 for the cache trap).
- Constants are per-class and home the bounds; a "global constants"
  autoload is global state in a trench coat. Centralise load-bearing
  signal/group/node names as constants/`StringName`s so renames are
  searches, not archaeology.

## 8. Lifetime, memory, performance, determinism

Two lifetimes, never confused:

- **Nodes** are owned by the scene tree: a parent owns its children;
  removal is `queue_free()` (deferred, safe mid-frame) or `free()`
  (immediate, dangerous mid-iteration). Whoever added a child owns its
  removal story (§11).
- **RefCounted** objects (including `Resource`) live while referenced;
  cycles between them leak until the cycle breaks — keep reference
  graphs acyclic or use `WeakRef` deliberately at the cycle edge.
- `FileAccess`, `StreamPeer`, servers: close explicitly; "eventually"
  is not a flush strategy.
- `preload()` binds at parse time (compile-checked path); `load()`
  binds at runtime and can fail — check its result, and cache reused
  resources in a member.

Memory, performance, and determinism detail — frame budget, hot-path
causes, seeded RNG, fixed time step — is in
`performance-process-style-detail.md`.

## 9. Security, filesystem, processes, concurrency

- **Saves/network payloads are untrusted**: validate shape and bounds
  before use; JSON Variants are not a schema.
- **Code-execution surfaces** — `Expression`, `load()`/
  `ResourceLoader` on data-chosen paths, `OS.execute` — never receive
  data-derived text. A mod/config expression system sandboxes with an
  explicit allowlist of base instances and an expression-size bound.
- **`bytes_to_var` on untrusted bytes is forbidden**: it reconstructs
  arbitrary Variants including objects. Prefer JSON or a hand-checked
  packed format.
- Resource paths from data are validated against the intended root;
  `user://` is the writable sandbox and the only place saves belong.
  `res://` is read-only in exports — a save written there fails only
  in production, the worst classroom.
- Writes are commit-shaped: write `path + ".tmp"` in the same
  directory, then `DirAccess.rename_absolute` — a crash mid-save
  leaves the old save, not a torn one.
- `FileAccess.get_as_text` without a size check is an unbounded read:
  stat first (`get_length` after open, or `DirAccess` metadata) and
  enforce `PAYLOAD_BYTES_MAX`. A null `FileAccess` used fluently is
  the GDScript null-crash classic.
- Processes/concurrency detail is in
  `performance-process-style-detail.md`: `OS.execute` argument arrays,
  owned pids/threads, workers never touching the scene tree, mutexes
  never held across `await`.

## 10. Naming, formatting, documentation, dependencies

Official style guide, enforced: classes/node types `PascalCase`;
functions/variables/signal parameters `snake_case`; constants and enum
*members* `SCREAMING_SNAKE_CASE`, enum names `PascalCase`; signals
past-tense `snake_case` (`health_changed`); private leading underscore;
units on boundary numbers (§6).

Formatting, documentation, and dependency detail is in
`performance-process-style-detail.md`: canonical `gdformat` (else tabs
and the official guide by hand), `##` docstrings as contract, pinned
addons, deliberate engine upgrades, `.import` files in version
control.

## 11. GDScript traps; nodes, scenes, ownership

- **Debug/release split.** Warning settings, `assert`, and several
  runtime checks differ between editor play and release export. Any
  behaviour existing only in debug is one the player does not get;
  test exports (§12).
- **`@tool` scripts execute in the editor.** A `_ready()` or setter
  with side effects runs when the scene opens — including deletes and
  writes. Guard with `Engine.is_editor_hint()` where the two lives
  differ; editor execution is a privileged context.
- **Property setters run at load**, during scene instantiation, before
  `@onready` variables exist. Setters touching the tree check
  readiness or defer.
- **Signal discipline.** `connect` in `_ready`; bound arguments are
  captured by value at connect time. A lambda connected to a
  longer-lived object's signal keeps its captures alive — lambdas are
  not anonymous garbage.
- **`as` on data-shaped Variants** fails to a `null` that travels;
  `is` checks precede `as` on anything data-shaped.
- **Arrays and dictionaries pass by reference** — a function that
  "reads" one can mutate the caller's. Copy at ownership boundaries
  (`duplicate()`) and document mutation in the docstring. Mixed
  int/float expressions promote (§6).
- **`String %` formatting** with a wrong-shaped argument errors at
  runtime, and a format string built from data is a security surface;
  keep format strings constant.
- **Global class cache** (`.godot/global_script_class_cache.cfg`):
  scripts checked outside/half-imported projects may not resolve
  siblings. Run headless checks inside the project.

A **scene** root owns its subtree's contract: docstring names what it
owns, emits (signals), and requires (exports, groups, dependencies).
Composition over inheritance — child scenes wired by the parent; deep
chains hide `_ready` order. Signals flow **up** (child announces,
parent decides), calls **down**; `get_parent().do_thing()` couples a
child to one parent shape where a signal keeps it reusable. Groups are
set queries ("all enemies"), not individual addressing; paths serve a
scene's *own* structure, not cross-scene reaches. Construct in order:
`instantiate()` → configure exports → `add_child` (`_ready` then reads
the configuration).

## 12. Testing, review, anti-patterns

- Parse gate first, headlessly, inside the project:
  `godot --headless --check-only --script <file>` exits 0. Warnings
  swept to zero under the project's settings, or each remaining one
  carries `@warning_ignore` with a reason — a reviewed exception, not
  a silencer.
- Logic tests: headless `extends SceneTree` runners calling
  `verify()`-style statics and `quit(code)`, or an adopted framework
  addon. Fixtures in, verdicts out, exit codes honest.
- **Validation cases (~50%):** every accepted shape; exact bounds
  (`ITEM_COUNT_MAX` items passes); postconditions verified.
- **Adversarial cases (~50%):** one past each bound; wrong Variant
  shapes (`true`, `1.5`, a String where an Array belongs); `null`
  where an object is contracted; a freed node touched after `await`;
  save data with extra keys, missing keys, size past
  `PAYLOAD_BYTES_MAX`.
- **Export testing**: ≥1 release export run per milestone — an
  editor-only gate proves the editor. Reference-machine format/lint
  gates are **absent** (§2), recorded, not substituted.

Review checklist:

- [ ] No validation depends on `assert` (§4).
- [ ] Bounds enforced where quantities grow; totals pre-checked (§5).
- [ ] Node references re-validated after `await`; dictionary absence
      handled with `has()` (§4).
- [ ] Public surface typed; `as` preceded by `is` on data (§7, §11).
- [ ] Signal connections have owners and a disconnect/free story (§11).
- [ ] Shared resources duplicated where per-instance state is meant (§7).
- [ ] Editor (`@tool`) paths reviewed as privileged (§11).
- [ ] Headless check clean inside the project; export smoke recorded.

Anti-patterns: **validation by assert**; **the god autoload** (all
state in one singleton "for access"); **per-frame `load()` /
`$Deep/Path/Lookups`**; **cast and pray** (`as Enemy` on data);
**freeing mid-iteration** (use `queue_free`); **signal spaghetti**
(connections as the only architecture — ungreppable, unordered,
unowned); **stringly scene paths** (`$"../../../HUD/Label"` in twelve
files); **`@warning_ignore` without reason and review**.

**Final rule:** a reviewer can identify limits, invariants, state
transitions, owners, failure behavior, and external capabilities
without reverse-engineering hidden conventions.

## Detail Files

- `references/toolchain-arch-sources.md` — verified toolchain pairing
  (editor LSP/DAP ports, gdformat/gdlint, diver catalogue paths), the
  Arch Linux install and headless working loop, and the source list
  [G1]–[G5]. Open when setting up or verifying the toolchain, or
  checking a claim's provenance, with `muse.read`.
- `references/performance-process-style-detail.md` — memory,
  performance, and determinism guidance; `OS.execute`/thread/mutex
  rules; formatting and `##` documentation rules; addon/engine/import
  dependency discipline. Open when profiling, spawning processes or
  threads, formatting a file, or adding a dependency, with `muse.read`.
- `references/reference-module.md` — the `BoundedTotal` reference
  module (≤1,024 non-negative ints, total ≤1,000,000, fixed result
  dictionary, `verify()` case tables) and its `SceneTree` headless
  runner. Open when writing a bounded contract-first pure function or
  its tests, with `muse.read`.
