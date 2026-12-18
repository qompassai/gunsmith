# Tiger Style GDScript — Performance, Processes, Formatting, Dependencies

Detail for `TIGER_STYLE_GDSCRIPT.md`: the expanded memory/performance/
determinism guidance, process and concurrency rules, and the formatting,
documentation, and dependency rules. Open when profiling or budgeting a
frame, spawning processes or threads, formatting/documenting a file, or
adding an addon or upgrading the engine.

## Memory, performance, determinism

The scene tree is the memory budget: every node alive is memory, draw
calls, and per-frame callback surface, so `ENEMIES_ALIVE_MAX`-style
bounds are memory bounds. Untyped containers hold Variants; typed and
packed containers avoid per-element overhead. Allocation in `_process`
(arrays or string concatenation built per frame) is garbage met every
frame — hoist and reuse buffers in hot paths, deliberately and
commented. Build strings with `"%s" % value` or joins over `+=` chains
in loops: one construction site is the clarity win. A memory claim
without an editor monitor reading is folklore.

Frame budget first: 60 fps is 16.6 ms for everything. Hot GDScript is
usually per-frame allocation, string work in callbacks, unbatched
physics queries, or node lookups (`$Path` is a lookup — cache with
`@onready`). Static typing is also a performance feature: typed code
takes faster VM paths. Move bulk transforms to packed arrays and engine
servers (`PhysicsServer`, `RenderingServer`) when node-per-item stops
scaling; that is an architecture decision, recorded where made. Measure
with the editor profiler/monitors on a release-like build; debug builds
carry checks that change the numbers.

Determinism: reproducible gameplay (tests, replays, lockstep) gets a
seeded `RandomNumberGenerator` injected; the global `randf()` family is
cosmetic only. Sort data-shaped dictionary keys before any byte-compared
output or hashing. Float results differ across platforms at the
margins; bit-for-bit agreement (netcode) uses integers and fixed-point
discipline. Frame timing is an input: logic keyed on accumulated
`delta` behaves differently at different frame rates unless the step is
fixed (`_physics_process`'s tick is the usual anchor); tests inject
`delta`.

## Processes and concurrency

- `OS.execute(path, args)` takes an **argument array**, not a shell
  string; keep it that way and there is no quoting surface. The blocking
  form freezes the main thread — long externals go on a `Thread` or
  behind non-blocking `OS.execute` with a tracked pid.
  `OS.create_process` returns a pid the caller owns (`OS.kill` exists;
  orphaned children are the game's litter). Exit code (blocking) or pid
  (non-blocking) is captured and compared, never assumed success.
  `JavaScriptBridge`/platform bridges validate data on both sides.
- The main thread owns the scene tree. `Thread`/`WorkerThreadPool`
  tasks compute into plain data and hand results back via
  `call_deferred` or completion polling; touching nodes from a worker
  is undefined behaviour the engine will eventually punish. Every thread
  is joined (`wait_to_finish`) by its owner.
- An awaited function resumes in a later frame with the world changed;
  a chain of awaits is a state machine — at the third state, write the
  state machine. Mutexes protect genuinely shared plain data, are held
  for the smallest region, and never across an `await` or a call into
  code the lock does not own.

## Formatting and documentation

`gdformat` output is canonical where it exists — a hand-format that
disagrees loses. Where it is unavailable, follow the official style
guide by hand: **tabs** for indentation, one space around operators,
two blank lines between top-level function definitions, no trailing
whitespace, and record the format gate as absent rather than
approximated. Split long lines (100-column target) at argument/element
boundaries; chained calls rarely justify continuation tricks — extract
a local.

The class docstring (`##` after `extends`) is the contract: what the
class owns, its bounds, its failure shapes. The editor renders it in
help and the LSP surfaces it — write for the reader who finds it there.
Public methods carry `##` docstrings (accepted shapes, return shape,
side effects); inline `#` explains why — a freed-node hazard, a server
call chosen over a node, a bound's provenance. Each signal gets a
one-line docstring: when it fires and what its parameters mean is its
whole API. Commented-out code is deleted code that has not admitted it;
version control is the archive.

## Dependencies

Addons under `addons/` are versioned dependencies: pin them (submodule,
release archive hash, or vendored copy with licence) and review updates
like code — an addon pulled by "latest" is unreviewed code executed by
the editor. The engine version is the biggest dependency: minor
upgrades are deliberate events — changelog read, warnings swept, tests
run, `@warning_ignore` annotations re-justified. Import settings
(`.import` files) live in version control; a texture without them is a
different asset on the next machine. GDScript reuse is classes and
scenes, not a package index; shared code lives in the project's own
folders with contract docs, never copy-pasted to drift apart.
