<!-- Detail file for TIGER_STYLE_JULIA.md — resources/performance, security/processes/concurrency, naming, dispatch, anti-patterns. -->
# Tiger Style Julia — Operations and Dispatch Detail

Detail for `TIGER_STYLE_JULIA.md` §9, §11, §12, §13, §15, §17. Open when
working on resource lifetime, allocation/performance, security,
filesystem or process code, concurrency, macros/dispatch design, or
reviewing against the anti-pattern table. The main guide states the
binding rules; this file carries the full elaboration.

## Resources, memory, performance

- Files/sockets: `open(path) do io ... end` or `try/finally` with
  `close` — one owner, deterministic close. A bare handle is a loan
  the code documents repaying.
- Tasks are resources: a `@spawn`ed task is fetched or its failure
  observed; unobserved failure is a swallowed error with concurrency
  seasoning.
- Channels bounded at construction (`Channel{T}(capacity)`), closed
  by their producer; an early-exiting consumer arranges for the
  producer to learn (close, cancellation flag) — a blocked producer
  on a full undrained channel is a deadlock types won't prevent.
- Memory-mapped files, `ccall` handles, finalizer-managed resources:
  finalizers are a backstop, not a strategy; explicit
  `close`/`release` is the documented path. Scratch buffers name
  their owner in the docstring; escaped scratch is accidental shared
  mutable state.
- Julia's GC is generational and good; allocation discipline is
  hot-path *volume*, measured: `@allocated`
  and allocation profiling are the instruments; a hot function
  allocating per element where a preallocated form exists is a finding
  with numbers. Preallocate from validated bounds: `sizehint!` for
  growable collections, exact `Vector{T}(undef, n)` + fill for known
  sizes; `push!` growth over a known count is a missing `sizehint!`.
- `undef` arrays hold garbage: write before any read; for non-`isbits`
  types they may hold undefined references — initialise by
  comprehension or explicit assignment, never read "to check". Views
  avoid copies where aliasing is safe; `copy` at trust boundaries.
  Build strings in loops with `IOBuffer` + `sizehint!`, not `*`
  (quadratic). Stream large external inputs (`eachline`, chunked
  reads); the §4 byte bound decides what qualifies for whole-read.
- Type stability is the performance contract: public hot functions
  pass `@inferred` in tests and stay clean under `@code_warntype`
  (no red `::Any`). Function barriers: a dynamic seam (parsing,
  config) computes concrete values and passes them into a stable
  kernel — that named boundary *is* fast Julia's architecture.
- Abstractly-typed struct fields are the standard instability source:
  fields concrete or parameterised (`struct Foo{T<:AbstractFloat}`).
  Hot-path globals `const` and typed, or passed as arguments; a
  non-const global read is a race and a deoptimisation.
- Broadcasting fuses: `y .= f.(x)` over materialised temporaries;
  `@views` on hot slicing. `@inbounds`/`@simd` are claims with proofs:
  only where indices are proven in-range by a checked precondition or
  construction, proof in a comment; bare `@inbounds` over external
  indices is a memory-safety hole wearing a speed badge.
- Measure with BenchmarkTools (`@btime`/`@benchmark`) on the pinned
  version; optimisation claims carry numbers — "the compiler will
  handle it" is not a number. Startup/TTFX is user-visible for
  scripts: `PrecompileTools` workloads for slow first calls; scripts
  keep imports small.

## Security, filesystem, processes

- **Evaluation is execution:** `eval`, `Meta.parse` on external text,
  `include` of a caller-supplied path, and `invokelatest` tricks for
  freshly defined methods are forbidden on untrusted input. Running
  user-supplied expressions means a separate process with OS-level
  confinement, not in-process good intentions.
- Julia `Serialization` and `JLD2`/peers can encode arbitrary types;
  loading an untrusted serialised blob is code-adjacent and forbidden.
  Data arrives as text/JSON/binary with schema and bounds, validated
  into types.
- `ccall` is the FFI boundary: review every signature (pointer
  provenance, lifetime, GC rooting via `GC.@preserve`) — a wrong
  `ccall` is memory unsafety in a memory-safe language. No shell
  strings built from values (below). Registry packages pinned by the
  Manifest; a script that silently `Pkg.add`s at startup mutates its
  own environment — forbidden; environments are prepared, then run.
  Secrets are never logged or embedded in exceptions; secret-bearing
  file outputs are `0600`.
- Paths are `AbstractString`/`Path`-shaped values composed with
  `joinpath`/`normpath`, never `/` concatenation
  (`..` traversal is the main reason): check containment on normalised
  absolute paths before writes under a caller-supplied root. Writes a
  reader may observe are atomic (sibling temp, `mv(..., force=true)`);
  `open(path, "w")` truncation only where loss is acceptable. State
  symlink policy per feature; `islink`/`readlink` precede writes
  through untrusted trees. Temporary files via `mktemp`/`mktempdir`
  do-block cleanup. Secret outputs created `0600` — mode controlled
  by the creating call, or `chmod` before any content is written.
- External commands are `Cmd` argv arrays, never shell strings.
  Interpolation (`` `cmd $value` ``) quotes one argument per
  interpolation — know it, use it deliberately; external values pass
  as separate argv elements via splatting a validated vector.
- `run(cmd)` throws on nonzero exit; don't defeat it with
  `ignorestatus` except at a seam that checks `exitcode` itself and
  documents why. Captured output is bounded (`read(cmd, String)` on
  an unbounded producer violates §4): `Pipe` + counting reader, or
  redirect to a file and read bounded. Every long-running child has
  a deadline and kill path owned by the spawner (`Timer`/task pair);
  drain both stdout and stderr (blocked-pipe deadlock is
  cross-language). Environment explicit via `setenv`/`addenv` from a
  stated base. A real shell is `sh -c` with a committed string and no
  external interpolation, or a script file run by path.

## Concurrency: tasks and threads

Tasks are cooperative coroutines on one thread by default; OS threads
come from `Threads.@threads`/`@spawn` with `-t` set at process start.
Read `Threads.nthreads()` — a deployment parameter, never hard-coded,
never assumed ≥ 2. Fan-out is bounded (§4): `@spawn` per element over
an external collection is an unbounded task queue; use a bounded
worker pool over a channel or a chunked `@threads` loop. `@threads`
loops write disjoint indices or accumulate per-thread and reduce; a
shared accumulator without a lock is a race however atomic it looks
(no GIL). Locks (`ReentrantLock`/`SpinLock` by contention shape) are
held for the shortest region, never across a `yield` that can deadlock
the holder's own resumer; `lock(f, lk)` do-block form is default so
unlock is structural. A stopped task is joined (`wait`/`fetch`, error
observed); `InterruptException` is rethrown; stale results from a
cancelled generation cannot publish. `Threads.Atomic` for shared
flags/counters; plain cross-thread field access is a data race even
for `isbits` values.

## Language-specific engineering and dispatch

- **Type piracy:** defining a method of a function you don't own for a
  type you don't own. Owning one of the two is fine
  (`Base.sum(x::MyType)`); neither (`Base.sum(x::TheirType)`) changes
  other packages' behaviour when yours loads and is forbidden in
  shipped packages. Escape hatch: upstream PR plus, at most, a
  version-gated local workaround with a removal issue attached.
- **World age:** methods defined at runtime are invisible to
  already-compiled callers in the same world; `invokelatest` crosses
  at real cost. Library code does not define methods at runtime;
  REPL/`eval` machinery (test harnesses, notebook kernels) is the
  named lane for it.
- **Macros** are reviewed like compiler features: hygiene respected
  (`esc` deliberate and commented where used), expansion bounded, and
  a non-macro function offered where the job is computation, not
  syntax. **`@generated`** functions (compile time, types as values)
  are forbidden where a normal function plus dispatch suffices.
- **Abstract types:** shallow hierarchies by capability
  (`AbstractArray`, `AbstractString` shapes); `eltype`,
  `IteratorSize`, and interface traits implemented completely or not
  at all — a half-implemented interface fails at a distance in
  someone else's generic code. `@code_warntype` hygiene (§9) is
  checked for the public API in tests; an inference regression is a
  test failure, not a curiosity.
- **String indexing:** `s[i]` is a byte index and throws
  `StringIndexError` mid-character; iterate codepoints via
  `eachindex`; offsets crossing an API boundary are documented as
  bytes or characters — never "positions".
- **Dispatch design:** a small set of generic functions with many
  methods only where the *operation* is genuinely shared (the
  `Base`/`Statistics` model); a one-method function with no extension
  intent is plain, not dressed as a protocol. The dispatch-driving
  argument comes first, so method tables read "the operation, per
  type". Specialise on owned types or documented interface traits;
  specialising on another package's concrete type inside a generic
  algorithm is how piracy starts. Diagonal constraints
  (`f(x::T, y::T) where {T}`) state real requirements; redundant
  `where` clauses restating argument types are removed. Fallbacks are
  honest: a slow/approximate generic fallback is labelled with when to
  specialise; a fallback that *rejects* is often the correct generic
  method (reference module). Method ambiguities are bugs hunted by
  `Test.detect_ambiguities` — two rules claiming one call is hidden
  behaviour.

## Naming, formatting, comments

The community conventions (Julia style-guide lineage), stated exactly:

| Element | Convention | Example |
| --- | --- | --- |
| Modules, types | `PascalCase` | `BoundedTotals`, `TotalResult` |
| Functions, variables | `snake_case` | `bounded_total`, `item_count` |
| Constants | `UPPER_SNAKE_CASE` | `ITEM_COUNT_MAX` |
| Type parameters | short `PascalCase`, meaningful where read | `T<:Integer` |
| Predicates | `is`/`has` prefix, `?`-less question names | `isbounded(x)` |
| Mutating functions | trailing `!` | `accumulate!` |
| Files | `snake_case.jl` after their concept | `totals.jl` |

Names carry units (`deadline_s`, `bytes_max`) and domain meaning;
abbreviations are the domain's own; a `Base` collision is renamed.
Unicode identifiers only for mathematics-facing APIs where the symbol
*is* the domain name (`θ`, `π`); otherwise a review conversation.

One formatter: JuliaFormatter via `jlfmt`, configured by
`.JuliaFormatter.toml` at the project root, style (default, Blue, or
SciML) named in the config and not mixed per file. The formatter owns
indentation (4 spaces), brackets, trailing commas, and line breaking
at its width (review target 100 columns; the config records the
project's number — JuliaFormatter's default margin is 92). The gate is
a check run — format `src`/`test` and fail on any diff — not an
occasional cleanup commit. Never hand-format against it: restructure
(named intermediate, helper) instead.

Docstrings are the documentation system: every exported name carries
one in the §8 shape; `Documenter`, where used, renders them, and a
doctest example is tested by the docs build or is prose, not code.
Comments explain why — the invariant a loop maintains, why a bound is
what it is, the dispatch pitfall a signature avoids. A comment
restating the code is deleted. Rationale outliving the code lives in
the module docstring or project notes, linked from code, not copied.

## Anti-patterns

| Avoid | Prefer |
| --- | --- |
| `for i in 1:length(x)` | `eachindex(x)` / `axes(x)` |
| Field typed `AbstractFloat` | Parameterised `T<:AbstractFloat` |
| `x = eval(Meta.parse(input))` | Parser for a bounded data format |
| Returning `nothing` for an error | Thrown, typed exception |
| `@inbounds` "because it's faster" | Checked bound, or proven index with proof written |
| `Base.+` on someone else's type | Your own function, or an upstream PR |
| `catch` returning a default | Narrow typed catch; rethrow the rest |
| `read(path, String)` on external files | Bounded/streamed reads with the byte cap |
| Hard-coded `Threads.nthreads() == 4` | Read the count; design for 1 |
| `Vector{Any}` pipeline JSON→output | Narrow once at the boundary into typed data |
| Mutating an argument without `!` | The `!` name, or a pure function |

