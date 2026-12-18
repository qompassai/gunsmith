<!-- TIGER_STYLE_JULIA.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Julia

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0 · **Target:** Julia 1.13 (1.12 supported; 1.10
LTS is the compatibility floor) · **Line width:** 100 columns, subject
to the formatter · **Ordinary function threshold:** 70 physical lines
· **Platform:** Arch Linux; portable core with explicit OS adapters.

## 1. The contract

An independent adaptation of TigerBeetle's Tiger Style and the supplied
Tiger Style for Lua v1.0; not an official TigerBeetle standard.
Hierarchy: (1) correctness, invariants, resource bounds, authority
boundaries; (2) predictable resource use, optimize measured costs;
(3) readability, review, test, maintenance. **MUST** is a safety
requirement; **SHOULD** is a default changeable with a documented
reason. Language facts and project policy stay separate.

Julia collapses prototype/production (exploratory code is copied into
libraries), so promotion is deliberate: permitted inputs, failures,
maximum work, mutable state, and owners become visible in source. A
compiler check is evidence, not a trust boundary; fast inferred code
is evidence the contract is machine-checkable (§9).

At each public operation record **input → validation → bounded
computation → validated change → commit → cleanup**, and state whether
failure leaves state unchanged, partially updated, or needing recovery.

## 2. Language and runtime

Declare Julia version, project environment, and lane (package,
application, notebook export). Reviewed 2026-10-17: **1.13**
(1.13.0 2026-09-10; 1.13.2 then-current patch); LTS **1.10** is the `[compat]`
floor a package may claim — a newer floor is stated in
`Project.toml`, and post-floor features are never used silently
while claiming the floor. [J1, Detail Files]

- **JIT/type stability:** methods compile per concrete argument-type
  tuple; performance and much correctness follow when every value's
  type, especially the return, depends only on input *types* (§9).
- **Multiple dispatch** on all arguments: extensibility's centre, and
  type piracy's source (§15). **Axis indexing:** iterate axes, not
  `1:length` (§7). Semantics versioned by `VERSION` + loaded compat
  bounds; `Manifest.toml` makes runs reproducible (§14).

Toolchain (2026-10-17 pairing): LanguageServer.jl (LSP), `jlfmt`/JuliaFormatter.jl
(formatting) as paired in Diver; no DAP (DebugAdapter.jl opt-in only),
no SCIP. A missing tool is a missing gate — report not-run honestly.
Pairing, Arch loop, notebooks, sources: Detail Files.

## 3. File and module layout

One module per `Project.toml` at `src/<Package>.jl`; textual
`include` order is the dependency order (the module file is the build
script). One concept per `snake_case.jl` file. Scripts live outside
packages, declare their environment, and run constants → types →
functions → one `main()` at the end — never top-level statements
defining functions other files `include`. Tests mirror source in
`test/`; examples in `docs/`/`examples/` run in CI or are labelled
unrun. Layout example: Detail Files.

## 4. Assertions and bounds

`@assert` (`AssertionError`) is **never compiled out**.
`@boundscheck` checks depend on `--check-bounds=yes|no|auto`; a
library must be correct with them off — a caller's flag is not its
contract.

- External rejection: explicit `throw` of a precise type (§6), never
  a macro inviting "optimising it away".
- `@assert`: internal invariants/postconditions only — violation is a
  bug here, not in caller data. Never on user-controlled values;
  its argument is evaluated, but never put a required side effect in it.
- Cheap boundary preconditions throw; expensive proofs go to tests /
  bounded property checks (§16).

Named module-scope bounds, units in the name — e.g.
`INPUT_BYTES_MAX = 1_048_576` (whole-read files/bodies),
`ITEM_COUNT_MAX = 1_024` (external collections),
`TOTAL_MAX = 1_000_000` (totals, retry × size),
`OUTPUT_BYTES_MAX = 65_536`, `DEPTH_MAX = 64` (external trees),
`TASKS_MAX = 64` (§12), `CHANNEL_CAPACITY = 128` (§9). Exceeding one
throws naming it — never silent truncation. Preallocation follows
bounds (`sizehint!`; `Vector{T}(undef, n)` only with validated `n`).
Count or bound-consume external iterators before
comprehensions/`collect` (which trusts the iterator's size claim);
validate `repeat`/`fill` counts before allocating.

## 5. Control flow

- Early returns for invalid cases; guard clauses at function heads.
- Ordinary `for` loops for stateful work; comprehensions and
  broadcasting (`.=`, fused `.` pipelines) for pure transforms of
  already-bounded collections. A broadcast with a side effect is a
  loop pretending not to be; a comprehension whose `if` reads external
  state is worse.
- Recursion over external structure is an explicit loop with a depth
  cap (§4).
- `&&`/`||` carry conditions only, never disguised statements
  (`cond && push!(xs, x)` is rejected: write the `if`).
- Ternary chains stop at one level; a second is a function or a
  `Dict`/dispatch lookup (§15).
- Loops that can fail midway state their partial work (§1) or buffer
  into a fresh collection committed at the end (§8).

## 6. Errors and absence

Throw precise types: `ArgumentError`, `DomainError`, language
`BoundsError`/`KeyError`/`MethodError`, plus a small domain hierarchy
(`abstract type BoundedTotalError <: Exception end`) where callers
must distinguish module failures. Exceptions carry the bound,
offending shape (size/type, not bulk data), and operation — never
secrets. Catch narrowly by type (`err isa MyError || rethrow()`) where
the failure can be interpreted; a bare `catch` returning a default is
forbidden outside a top-level log-and-exit-nonzero boundary.
`rethrow()` preserves the stack; wrap only for caller-actionable
meaning, original attached. Never swallow `InterruptException`.
Probe with `tryparse`/`get(dict, key, default)`/`something(x, fb)` —
a named fallback at one seam, not `try` around a paragraph.

Three absences, not interchangeable: **`nothing`** = no value
(`=== nothing`, `isnothing`, deliberate `something` unwrap);
**`missing`** = unknown value, propagates through operations
(three-valued comparisons) — admitting it is a type contract
(`Union{Missing,Int}`), resolved via `coalesce`/`skipmissing` at a
named boundary; **`NaN`** = a float value (`isnan`; producers and
aggregation policy documented). Absence policy is in the docstring
(§8); never test with `==`; never return `nothing` for a promised
collection — empty is a value, absent a state.

## 7. Numbers and collections

- Explicit width: counts past 2^31 are `Int64` (`Int` is 64-bit by
  default — say so); wire formats pin `Int32`/`Int64`. Overflow wraps
  silently: check `value > TOTAL_MAX - total` *before* adding
  (reference module, Detail Files). Unsigned only at bit boundaries;
  mixed signed/unsigned promotion is reviewed, not accidental.
- `Float64` default; `Float32` only where a source/GPU/model boundary
  dictates, named there. Money: integer minor units or
  `BigInt`/decimal — never bare `Float64`. Units in names
  (`timeout_s`, `size_bytes`); a bare `timeout` is a defect. Indices
  come from `axes`, counts from validated bounds. Literal suffixes and `1//2`/`3im` where
  exactness is the point; `π` is domain in numeric APIs, a review
  question in systems code.
- Concrete eltypes (`Vector{Int}`); external `Vector{Any}` narrowed
  once at the boundary or admitted dynamic. **Index by axes**
  (`eachindex`, `axes(x,1)`, `firstindex`/`lastindex`), never
  `1:length(x)` — offset arrays break it. State accepted shapes
  (`AbstractMatrix`; square checked; tuple length where the compiler
  should know). `Dict` insertion order is guaranteed, but diffed
  output sorts where semantic order differs.
- Strings are immutable UTF-8, byte-indexed at valid indices only;
  iterate via `eachindex`/`nextind`/`prevind` (§15). Views vs copies
  stated; returning a view into a caller's buffer is docstringed.

## 8. State, functions, scope

Mutating functions end in `!`; without `!`, arguments are never
mutated — a pure name with a mutating body is this guide's worst
finding. Follow paired forms (`sort`/`sort!`). Commit in §1 order
(fresh state → validate → swap/bulk-assign); mutate-while-validating
documents partial state or is restructured. Mutable structs declare
invariants and their maintainers; `const` fields (1.8+) pin identity.
Globals are `const`; rare mutable globals are `Ref`/lock-guarded with
lifecycle in the module docstring; `global` rebinding is a finding.

Functions near/below 70 lines; annotate at the dispatch level intended
(public concrete, internal genericity earned). Keywords carry policy
(bounds, verbosity, `rng`), positionals data; a defaultless keyword
is a required, docstringed decision; defaults are contract constants,
never global-reading. Public docstrings: signature, one-sentence
summary, inputs (units/bounds), return, throws, absence, mutation,
ownership. One return shape; failure throws, not a sentinel;
`Union{T,Nothing}` explains itself in line one.

Locals first; no reaching into other modules' undocumented internals.
Shadowing Base names (`length`, `sum`, `filter`) is a finding.
Comprehension variables don't leak; one `let` per loop-capture
contract (§12), commented when non-obvious.

## 9. Resources, memory, performance

One owner, deterministic close: `open(path) do io ... end` or
`try/finally`; a bare handle is a documented loan. Tasks are fetched
or their failure observed. Channels are bounded at construction,
closed by the producer, and an early-exiting consumer signals the
producer — a blocked producer on a full undrained channel deadlocks.
Finalizers (mmap, `ccall` handles) are a backstop, not a strategy;
explicit `close`/`release` is the documented path. Scratch buffers
name their owner; escaped scratch is accidental shared mutable state.

Measure hot-path allocation volume (`@allocated`, profiling);
preallocate from validated bounds (`sizehint!`, exact
`Vector{T}(undef, n)` + fill). `undef` holds garbage (undefined
references for non-`isbits`) — write/initialise before reading. Views
where aliasing is safe, `copy` at trust boundaries; `IOBuffer` for
string loops, not `*`; stream large inputs (§4 bound decides
whole-reads).

Type stability is the performance contract: hot public functions pass
`@inferred` and stay `@code_warntype`-clean (no red `::Any`). Dynamic
seams (parsing, config) pass concrete values into stable kernels
(function barriers). Struct fields are concrete or parameterised,
never abstractly typed; hot globals are `const`/typed or arguments.
Broadcasting fuses (`y .= f.(x)`); `@views` on hot slicing.
`@inbounds`/`@simd` only with an in-range proof in a comment — bare
`@inbounds` over external indices is a memory-safety hole. Measure
with BenchmarkTools on the pinned version; claims carry numbers.
`PrecompileTools` workloads for slow first calls; scripts keep
imports small.

## 10. Determinism

Same inputs + environment (`Manifest.toml`) → same output; tests
compare values, not addresses; serialisations state formats. Sort
`Set`/`readdir` output a consumer diffs (`Dict` insertion order is
guaranteed). Randomness takes explicit `rng::Random.AbstractRNG`,
caller-seeded, never global; per-task RNGs under threads (shared =
race + varying stream). Parallel float reductions state fixed order
or tolerance. Locale/timezone explicit (`Dates` formats stated).

## 11. Security, filesystem, processes

**Evaluation is execution:** `eval`, `Meta.parse` on external text,
`include` of a caller-supplied path, and `invokelatest` tricks are
forbidden on untrusted input; user-supplied expressions run in a
separate OS-confined process. Loading untrusted `Serialization`/
`JLD2` blobs is code-adjacent and forbidden — data arrives as
text/JSON/binary with schema and bounds, validated into types. Review
every `ccall` (pointer provenance, lifetime, `GC.@preserve` rooting).
No shell strings from values. Packages pinned by Manifest; a script
silently `Pkg.add`ing at startup is forbidden. Secrets never logged
or in exceptions; secret-bearing outputs are `0600`.

Paths compose with `joinpath`/`normpath`; check containment on
normalised absolute paths before writes under a caller-supplied root.
Observable writes are atomic (sibling temp, `mv(..., force=true)`);
truncation only where loss is acceptable. State symlink policy;
`islink`/`readlink` precede writes through untrusted trees.
`mktemp`/`mktempdir` do-block cleanup; secret outputs `0600` before
content is written.

Commands are `Cmd` argv arrays, never shell strings; interpolation
quotes one argument each, external values pass as separate argv
elements from a validated vector. `run` throws on nonzero exit —
`ignorestatus` only at a seam checking `exitcode` with a documented
why. Bound captured output; every long-running child has a deadline,
kill path, and both streams drained. Environment explicit
(`setenv`/`addenv`, stated base). A real shell is committed `sh -c`
with no external interpolation, or a script file. Full elaboration:
Detail Files.

## 12. Concurrency: tasks and threads

Tasks are cooperative on one thread by default; threads come from
`Threads.@threads`/`@spawn` with `-t` at process start. Read
`Threads.nthreads()`; never hard-code or assume ≥ 2. Bound fan-out
(worker pool over a channel, chunked `@threads`), never `@spawn` per
external element. `@threads` writes disjoint indices or accumulates
per-thread; an unlocked shared accumulator is a race (no GIL). Locks
(`ReentrantLock`/`SpinLock` by contention) held shortest, never across
a deadlocking `yield`; `lock(f, lk)` form by default. Join stopped
tasks with errors observed, rethrow `InterruptException`, and never
publish stale cancelled-generation results. `Threads.Atomic` for
shared flags/counters; plain cross-thread access races even for
`isbits`.

## 13. Naming, formatting, comments

`PascalCase` modules/types, `snake_case` functions/variables/files
(`totals.jl`), `UPPER_SNAKE_CASE` constants, short meaningful type
parameters (`T<:Integer`), `is`/`has` predicates, trailing `!` for
mutation. Units and domain meaning in names; domain abbreviations
only; rename `Base` collisions; Unicode identifiers only where the
symbol *is* the domain name (`θ`, `π`).

One formatter: JuliaFormatter via `jlfmt`, `.JuliaFormatter.toml` at
the root naming the style (default/Blue/SciML), never mixed per file.
It owns indentation (4 spaces), brackets, trailing commas, width
(review target 100; its default margin is 92, config records the
project's). Gate = format `src`/`test`, fail on diff. Never
hand-format against it — restructure instead.

Every exported name docstringed (§8 shape); Documenter doctests are
tested or prose. Comments explain why (invariant, bound rationale,
dispatch pitfall), never restate code. Long-lived rationale lives in
the module docstring/project notes, linked not copied.
Naming table: Detail Files.

## 14. Dependencies

`[compat]` bounds for **every** `Project.toml` entry, including
`julia` — unbounded is an unreviewed upgrade subscription.
Applications commit `Manifest.toml`; libraries don't, and their CI
tests the compat floor. Review additions like co-authors: load time,
piracy (including of *your* types in an extension), maintenance.
Prefer stdlib (`Dates`, `Printf`, `Random`, `Test`), declared in
`[compat]` like registry packages. Prepare environments in setup;
running programs never mutate them.

## 15. Language-specific engineering and dispatch

- **Type piracy** — a method of a function you don't own for a type
  you don't own (`Base.sum(x::MyType)` is fine; `Base.sum(x::TheirType)`
  is not) — is forbidden in shipped packages; escape is an upstream
  PR plus at most a version-gated workaround with a removal issue.
- **World age:** runtime-defined methods are invisible to
  already-compiled callers; `invokelatest` crosses at real cost.
  Library code defines no methods at runtime; REPL/`eval` machinery
  is the named lane.
- **Macros** are compiler features: hygiene (`esc` deliberate,
  commented), bounded expansion, non-macro function where the job is
  computation. `@generated` only where dispatch cannot suffice.
- **Abstract types:** shallow, by capability; `eltype`,
  `IteratorSize`, traits complete or not at all. Public-API
  `@code_warntype` hygiene is test-checked; inference regressions fail.
- **Strings:** `s[i]` is a byte index, `StringIndexError`
  mid-character; iterate `eachindex`; API offsets documented as bytes
  or characters, never "positions".
- **Dispatch:** generic functions with many methods only where the
  operation is genuinely shared; one-method functions stay plain.
  Dispatch-driving argument first. Specialise on owned types/traits,
  not another package's concrete type inside a generic algorithm.
  Diagonal constraints state real requirements; redundant `where`
  clauses go. Fallbacks are honest — slow/approximate labelled with
  when to specialise; a rejecting fallback is often correct.
  `Test.detect_ambiguities` hunts ambiguities as hidden behaviour.

## 16. Testing

Half validation, half adversarial (`Test` `@testset`/`@test`,
`Pkg.test()` in the test environment). Validation: boundaries (empty,
one, exactly maximum, total at cap), every postcondition, `@inferred`
hot functions, `@test_throws` every documented throw, bounded property
tests with seeds recorded in failures. Adversarial: wrong boundary
types (e.g. string for a count; documented throw, not deep
`MethodError`), max+1 count/total,
negative where non-negative required, `typemax(Int)`, excluded
`missing`/`NaN`, multi-byte strings (no `StringIndexError` leak),
missing/oversized files, producer failing mid-channel.

## 17. Review checklist

- [ ] Julia version + `[compat]` floor declared; environment committed per §14.
- [ ] External input rejected by explicit throw; `@assert` only for invariants.
- [ ] Public functions annotated; hot paths `@code_warntype`/`@inferred` clean.
- [ ] No piracy; dispatch extensions own their type or their function.
- [ ] `nothing`/`missing`/`NaN` handled as the documented states.
- [ ] Indexing via `axes`/`eachindex`; `@inbounds` only with stated proof.
- [ ] Input sizes, loops, tasks, channels bounded by named constants.
- [ ] Mutating functions end in `!`; pure functions don't mutate hidden state.
- [ ] Resources closed deterministically; channel failure propagates.
- [ ] Randomness takes an explicit RNG; no global RNG in library code.
- [ ] Process calls are argv `Cmd`s with deadlines and bounded capture.
- [ ] One configured formatter; compat bounds on every dependency.

Anti-patterns: Detail Files.

**Final rule:** a reviewer should be able to identify the program's
limits, invariants, state transitions, resource owners, failure
behavior, and external capabilities without reverse-engineering hidden
conventions.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-julia/references/REFERENCE_MODULE.md`
  — BoundedTotals module and repository layout. Open with `muse.read`
  for a bounded public API, domain exceptions, or a new package.
- `~/workspace/custom-skills/local-tiger-style-julia/references/OPERATIONS_AND_DISPATCH.md`
  — elaboration of §9, §11–§13, §15 and the anti-pattern table. Open
  with `muse.read` when working in those areas.
- `~/workspace/custom-skills/local-tiger-style-julia/references/TOOLCHAIN_NOTEBOOKS_SOURCES.md`
  — toolchain pairing, Arch loop (2026-10-17 evidence), notebooks,
  documentation rules, sources [J1]–[J5]. Open with `muse.read` for
  toolchain/editor setup, notebook promotion, or source checks.
