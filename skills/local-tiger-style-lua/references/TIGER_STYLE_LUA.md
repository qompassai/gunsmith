# Tiger Style for Lua

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0
**Primary targets:** Lua 5.5+, LuaJIT, Neovim Lua, embedded Lua (note 5.5
incompatibilities and global-variable declarations; 5.4 remains a supported
legacy target where declared)
**Maximum line width:** 100 columns · **Ordinary function review threshold:**
70 lines

An independent Lua adaptation of TigerBeetle's Tiger Style philosophy — not an
official TigerBeetle document. Lua is dynamically typed, garbage-collected,
highly embeddable, and intentionally permissive; do not pretend it is Zig.
Tiger Style Lua therefore emphasizes explicit runtime contracts, bounded work,
narrow data shapes, disciplined resource ownership, predictable mutation,
direct process APIs, deterministic behavior, and testing at boundaries.
Worked code is in `EXAMPLES.md` (see Detail Files).

## 1. The contract

Safety > Performance > Developer Experience. When goals conflict: do not
sacrifice an invariant for convenience; do not permit unbounded behavior for
a small performance improvement; do not hide failure to make an API look
simpler; do not optimize code whose correctness model is unclear; do not add
abstraction when explicit code is safer to audit.

> Make invalid states hard to construct, easy to detect, and impossible to
> silently preserve.

A function should make these easy to answer: permitted inputs, rejected
inputs, maximum work, what state may change, who owns each resource, what
happens on failure, postconditions on return, whether async state can go
stale, whether output is deterministic, and what external capability it
invokes. A successful operation must leave state internally consistent.

## 2. Runtime assumptions

Never silently assume a runtime the project has not declared: Lua
5.1/5.2/5.3/5.4/5.5, LuaJIT, Neovim, OpenResty, or an embedded runtime differ
in integer representation, bit operations, `utf8`, `table.unpack` vs `unpack`,
`load()` signatures, garbage-collector behavior, LuaJIT FFI, host-supplied
filesystem/process APIs, coroutine scheduling, and C-module ABI compatibility.

> Put runtime-specific behavior behind a small, explicit boundary.

Lua 5.5 (gate on the declared runtime; none of this exists on 5.4 or LuaJIT,
and do not emulate it): language-level contracts where allowed;
global-variable declarations (`global`), so a write to an undeclared global
fails at load time instead of silently creating state; read-only for-loop
variables (loop state changes go through explicit locals); named varargs
(`...name`) binding varargs as a table directly; `table.create` building a
table with declared capacity. These remove common reasons to weaken a
contract with dynamic tricks.

## 3. File and module layout

Read top-to-bottom: header and purpose; standard/host API aliases; module
table (`local M = {}`); constants; LuaCATS types; validation helpers; private
leaf helpers; orchestration functions; `setup()` when required; `return M`.
Alias frequently used APIs (`local api = vim.api`) only when it improves
clarity — do not alias everything merely to save characters.

## 4. Assertions and contracts

Assertions are executable design documentation, for programmer errors and
violated internal invariants: type assumptions, index and count bounds,
state-machine state, internal ownership assumptions, postconditions,
impossible branches. Expected operating failures get normal error returns.
Split compound assertions (`assert(index >= 1)` / `assert(index <= count)`,
not one `and`) so the violated invariant is identified precisely. Never assert
on external input: validate it and `return nil, "path must be a string"`.

## 5. Bound everything

Encode finite limits deliberately, as named `*_MAX` constants (e.g.
`RETRY_COUNT_MAX = 4`, `ITEM_COUNT_MAX`): loops, retries, recursion, queues,
caches, diagnostics, files, captured stdout/stderr, request bodies,
concurrent jobs, timers, pending callbacks, nested parsing depth, history,
log retention. A genuinely infinite process still needs a bound or an
external termination invariant (e.g. asserting its generation each step) —
never an unexplained `while true`. Capacity invariant for a bounded queue:
`0 <= count <= capacity`; push only when `count < capacity`, after which
`count' = count + 1`. Slice invariant (one-based): `first_index >= 1`,
`item_count >= 0`, and for a non-empty slice
`first_index + item_count - 1 <= #values`.

## 6. Control flow, errors, nil

Control flow verifiable locally: push `if` decisions upward, `for` loops
downward; keep leaf loops branch-light; avoid clever short-circuit side
effects; avoid recursion over attacker-controlled or deep structures; prefer
positive conditions; make impossible states explicit. Never use boolean
operators as statement syntax (`ready and start()` → `if ready then … end`).

Every fallible operation has a deliberate failure path. Leaf convention:
`return value, nil` or `return nil, "descriptive error"`. Never silently
discard `pcall` — capture and propagate (`"do_work failed: " .. tostring(result)`).
Errors describe the failed operation, not merely the low-level symptom
(`"failed to open configuration: " .. tostring(open_error)`).

`nil` and `false` are both falsey, so `options.enabled or true` is dangerous
when `false` is a valid setting — default only on an explicit `== nil` check.
Give `nil` one documented meaning per context; it must not ambiguously mean
absent, unknown, disabled, error, default, and not-initialized at once. Use a
richer state representation when several meanings are required.

## 7. Numbers, units, tables

One numeric type serves semantically different values; your code must not
conflate them: `item_index`, `item_count`, `buffer_size_bytes`,
`offset_bytes`, `capacity`, `timeout_ms`, `retry_count`, `generation_id`.
Name units last (`timeout_ms_max`, `payload_size_bytes`,
`cache_size_bytes_max`), never bare `timeout`, `size`, `max`, `len`. An
integer check rejects non-numbers, NaN (`value ~= value`), `±math.huge`, and
non-integral values (`value % 1 ~= 0`).

Tables are arrays, maps, records, sets, objects, and namespaces — that
flexibility needs discipline: do not mix array/map semantics accidentally; do
not rely on `#table` for sparse arrays; do not rely on `pairs()` ordering;
avoid fields that change type over time; prefer constructors; document table
invariants; use metatables only when the semantic gain is substantial. For
deterministic map traversal, collect and sort the keys first.

## 8. State, mutation, functions, scope

Mutable state has a clear owner. Model: input → validate → control function →
pure/bounded leaf work → validate delta → single commit point. Mutate at a
small number of obvious points; separate computation from mutation; document
valid state transitions; copy caller-owned configuration if later mutation is
possible; no shared module state as a hidden message bus; no implicitly
coupled globals.

Ordinary functions stay near or below 70 physical lines — a review threshold,
not an excuse to fragment cohesive logic into dozens of trivial functions.
Prefer named option tables over positional booleans:
`copy_range({ source = …, target = …, first_index = 10, item_count = 20,
overwrite = true, preserve_metadata = false })`.

Make variable lifetime visually obvious: declare locals near first use,
compute derived values near consumption, do not carry mutable derived values
across async boundaries, minimize closure captures, avoid shadowing when it
harms reviewability.

## 9. Resources, memory, performance, determinism

Every resource has one clear owner: files, sockets, `vim.uv` handles,
subprocesses, timers, temporary directories and files, FFI allocations,
registrations/autocmds with lifecycle semantics. Close on failure paths too.
Teardown is idempotent: if the handle is `nil` return; if not closing, close
it; then nil the handle.

Lua is garbage-collected, so static allocation translates to: memory use
predictable, bounded, and visible (`retained <= cache_max + queue_max +
active_max`). Cap caches, histories, queues; remove references to large
finished objects; avoid accidental closure retention, repeated giant table
copies, and repeated giant string concatenation (build fragments and
`table.concat`); treat LuaJIT FFI allocations as manual resources; do not
force GC in hot paths without measurements. Lua 5.5 note: major collections
are incremental and large arrays use about 60% less memory than in 5.4 — that
changes the headroom behind the caps, not the caps; bounds stay explicit, are
proven against the declared runtime, and no 5.4/LuaJIT budget may silently
assume 5.5 headroom.

Performance starts with design:
`T_total = T_network + T_disk + T_memory + T_cpu + T_coordination` (for a
request: queue + I/O + compute + serialization) — the largest meaningful term
deserves attention first. Batch system calls, RPC, diagnostics, and redraw
work; avoid repeated filesystem probing; separate control plane from data
plane; keep hot loops simple and free of unnecessary allocation in measured
paths; profile after implementation; do not postpone basic capacity/resource
modeling until profiling.

Determinism: sort map keys before serialization; never rely on `pairs()`
order; normalize platform-sensitive output; pass explicit options; seed
pseudo-random tests; make locale/timezone assumptions explicit; pin external
tool behavior when output parsing depends on versions.

## 10. Security, filesystem, processes

Treat as security boundaries: `os.execute`, `io.popen`, `load`, `loadfile`,
`dofile`, `require` from writable/untrusted search paths, `package.loadlib`,
LuaJIT FFI, Neovim `vim.system`, filesystem writes, shell command
construction, dynamic plugin loading. Untrusted Lua gets no arbitrary access
to `os`, `io`, `debug`, `package`, `ffi`, `vim.system`, `vim.uv`; an empty
environment passed to `load()` is **not** a complete security sandbox.

Never concatenate untrusted values into a shell command. In Neovim use argv
form — `vim.system({ "git", "status", "--porcelain=v1", "--", user_path },
{ text = true })` — and nil-guard the `:wait()` result before indexing it:
`SystemObj:wait()` can return `nil` (proven 2026-11-24, NVIM v0.13.0-dev; a
short timeout plus event-loop load can leave the result unset even after
SIGKILL), so degrade to the documented contract instead of crashing. Check
the exit code; `stderr` alone is not failure.

Validate paths before privileged use (string, non-empty, no NUL `%z`);
normalize before policy checks; define symlink behavior; never implement
containment with naive string prefixes; use controlled temporary directories;
prefer write-temp + atomic rename for important file replacement; avoid
overwriting sensitive files accidentally; use exclusive creation where
appropriate.

Prefer direct process execution. Process checklist: executable explicit; each
argv element separate; user path behind `--` if supported; cwd explicit;
timeout defined where hangs matter; output bounded where possible; exit code
checked; signal checked where exposed; stderr not mistaken for failure by
itself; machine-readable output preferred.

## 11. Coroutines and async work

A precondition can become false after a yield or callback delay — use
generation tokens: capture the request generation, and have the callback
return without applying its result if the generation has moved on. Bound
outstanding work; reject stale callbacks; cancel owned work during teardown;
revalidate buffers/windows/files after asynchronous delay; minimize callback
captures; avoid mutation of deleted Neovim resources.

## 12. Naming, formatting, comments, dependencies

`snake_case`, domain language over abbreviations: `request_count`,
`diagnostic_count`, `buffer_size_bytes`, `timeout_ms_max`, `retry_count`,
`generation_id`, `source_path`, `target_path` — not `n`, `sz`, `tm`, `x`,
`tmp2`, `data2`, `stuff`, `obj`. Short names only for tiny conventional local
roles (a compact loop index) where the code remains obvious.

Formatting: 4-space indentation, ≤100 columns, one statement per line,
trailing commas in multiline structures, blank lines between conceptual
phases, deterministic formatter output. `stylua.toml`: `column_width = 100`,
`indent_type = "Spaces"`, `indent_width = 4`, `line_endings = "Unix"`,
`quote_style = "AutoPreferSingle"`, `call_parentheses = "Always"`.

Comments explain why, how, constraints, and invariants — not syntax
("Increment only after insertion succeeds so count remains a committed-item
count", not "Increment count"). Use LuaCATS (`---@class`, `---@field`,
`---@param`, `---@return`) where it aids review.

Every dependency adds supply-chain, compatibility, startup, installation,
update, and transitive risk; add one only when it earns its cost. Prefer, in
order: Lua standard library; trusted host APIs; small audited internal code;
mature external dependency. Pin versions or commits when reproducibility
matters. Never download executable dependencies at runtime in trusted paths
unless that is explicitly part of the product's security design.

Documentation follows the same rule: semantic Markdown first; styling,
images, SVG, video, and JavaScript are progressive enhancement, never
load-bearing or remote from an untrusted origin. Templates are in
`RICH_MARKDOWN.md` (see Detail Files).

## 13. Neovim Lua

Prefer `vim.api`, `vim.fs`, `vim.system`, `vim.uv`; avoid deprecated APIs;
keep `setup()` idempotent; group autocmds and clear/recreate owned groups
intentionally; validate asynchronous buffer/window handles (assert the event
shape, check `nvim_buf_is_valid` before use). `require("module")` loads
definitions rather than performing large global side effects.

Three proven hazards in the Owner's config:

- **Alphabetization** (Owner 2026-10-05, hazard learned 2026-10-06): the
  config is kept as alphabetical as possible (dependency order wins only
  where the language requires it), but reordering top-level `local function`
  definitions alphabetically breaks lexical scoping when an earlier function
  calls a later one — the call silently compiles as a global lookup and fails
  only at runtime. After any such reorder, run the luacheck
  undefined-variable sweep: an "accessing undefined variable X" warning paired
  with an "unused function X" for the same name in the same file is the
  signature of the break.
- **Treesitter staleness** (2026-10-11): `vim.treesitter.get_node()` serves a
  cached tree that lags buffer edits and can return pre-edit nodes, so ranges
  taken from it rewrite the wrong lines. Range-critical work parses fresh
  (`vim.treesitter.get_parser(bufnr, lang):parse()`, walk
  `named_descendant_for_range`) and verifies the extracted node text before
  applying it.
- **`vim.system():wait()` nil** (2026-11-24): see §10 — always nil-guard.

## 14. Arch Linux tooling and testing

Gates: `lua-language-server --check .`, `stylua --check .`, `luacheck .`,
`lua tests/run.lua`. Static-gate order matters: LuaLS diagnostics
(`lua-language-server --check` with the project's `.luarc.json`) are the
primary static gate. Luacheck's documented syntax ceiling is Lua 5.1, 5.2,
5.3, and LuaJIT (no 5.4/5.5 syntax), so retain it for the undefined-global
sweep on syntax it can parse; a luacheck parse failure on 5.4/5.5 syntax is a
tooling limit, recorded as such, not a code defect — that file's gate is
LuaLS plus StyLua. A LuaLS failure is a defect.

Use `pacman` for system packages when suitable; review AUR `PKGBUILD` files
for security-sensitive tooling; never run project language package managers
with `sudo`; do not build ordinary project dependencies as root; keep
repository tooling reproducible; prefer argv-safe direct invocation over
shell pipelines in application code.

Test boundaries before happy-path permutations. For a maximum `M`, test
`{0, 1, M-1, M, M+1}` when meaningful; also `nil`, `false`, malformed input,
cancellation, retry exhaustion, stale
callbacks, cleanup after failure, invalid state transitions, deterministic
ordering, partial external output.

## 15. Review checklist and anti-patterns

- [ ] Safety outranks performance and developer convenience.
- [ ] External input validated before privileged use; internal invariants
      asserted, one per assert.
- [ ] Loops over externally influenced data bounded; retries have a maximum;
      queues/caches/histories have capacity limits.
- [ ] `nil`/`false` semantics deliberate; no `or` default clobbers `false`.
- [ ] Index/count/size/unit semantics explicit, units last in names.
- [ ] Every resource has one clear owner; cleanup exists on failure paths;
      teardown idempotent.
- [ ] Errors not discarded; no bare `pcall(do_work)`.
- [ ] No interpolated untrusted input in shell strings; argv arrays used;
      every `vim.system(...):wait()` result nil-guarded.
- [ ] State mutation centralized at an obvious commit point.
- [ ] Async callbacks reject stale generations; handles revalidated after
      delay.
- [ ] Output deterministic where persistence/testing requires it; no
      `pairs()` order reliance.
- [ ] Dependencies justified and pinned where reproducibility matters.
- [ ] Functions ≤ ~70 lines, lines ≤ 100 columns, comments explain intent.
- [ ] Alphabetical `local function` reorders followed by the luacheck
      undefined-variable sweep; range-critical treesitter work parses fresh
      and verifies node text.
- [ ] Tests cover boundaries and failure cleanup.

Anti-patterns: hidden global mutation (`state = state or {}`); shell
injection (`os.execute("tool " .. user_input)`); swallowed failure
(`pcall(do_work)`); unbounded retry (`while true` around `try_again()`);
`local enabled = options.enabled or true`; sparse-table length assumption
(`#possibly_sparse`); untrusted code execution (`load(user_text)()`).

## Final rule

A Tiger Style Lua codebase should make correctness visible. The reader should
be able to identify the program's limits, invariants, state transitions,
resource owners, failure behavior, and privileged operations without
reconstructing them from hidden conventions.

## Sources

- TigerBeetle, **Tiger Style** —
  <https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md>
- Lua Reference Manuals — <https://www.lua.org/manual/>
- Neovim Documentation — <https://neovim.io/doc/>
- Lua 5.5 readme, changes since Lua 5.4 —
  <https://www.lua.org/manual/5.5/readme.html>
- Luacheck README, supported Lua syntax (5.1, 5.2, 5.3, LuaJIT) —
  <https://github.com/mpeterv/luacheck>
- LuaLS / lua-language-server releases (3.19.0) —
  <https://github.com/LuaLS/lua-language-server/releases/tag/3.19.0>

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-lua/references/EXAMPLES.md` —
  worked code for the rules above (module skeleton, assertions, bounded
  retry, errors, tables, teardown, shell safety, generation tokens, LuaCATS,
  Neovim autocmds, boundary test, anti-patterns, reference module). Open with
  `muse.read` when writing or reviewing a concrete module.
- `~/workspace/custom-skills/local-tiger-style-lua/references/RICH_MARKDOWN.md` —
  rendering-test material: CSS, image/HTML/SVG/video/JavaScript/LaTeX
  templates, renderer compatibility, repository layout, media-conversion
  commands. Open with `muse.read` only for a richly rendered document. Its
  `assets/…` embeds are templates — those files do not exist in this skill.
