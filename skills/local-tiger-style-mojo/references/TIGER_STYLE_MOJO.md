# Tiger Style for Mojo

**Safety > performance > developer experience.**

A practical coding standard for Mojo CPU programs, numerical kernels, GPU applications, and
Python integration on Arch Linux, adapted from the supplied Lua guide for Diver's language
documentation. An independent interpretation of
[TigerBeetle's Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official TigerBeetle or Modular document.

Baseline: manual reviewed 2026-09-20 (version 1.1.0); [Mojo manual](https://mojolang.org/docs/manual/)
is the reference. Pin compiler, standard library, and related packages together. Four spaces,
100-column target, pinned formatter governs; review functions above 70 lines. Validate CPU/GPU
support for the exact Arch toolchain. Examples are documentation-reviewed, not compiled here.
Mojo evolves quickly — the pinned compiler and matching docs outrank this guide. Use current
`def`/`raises`/`comptime`/`mut`/`var`; do not mix older-release examples.

## 1. Engineering contract

Design correctness before speed: state accepted inputs, resource budget, ownership, failure
modes, and commit point in direct control flow. Safety includes memory, authorization, bounded
work, numerics, reproducible transitions, and honest failure — compilation and benchmarks
prove none of these.

Limit inputs, buffers, nesting, queue depth, diagnostics, retries, and concurrent work
explicitly. A service may run indefinitely, but each batch is bounded and cancellation has a
documented effect. This is not a ban on allocation/abstraction/dynamic behavior: use the
simplest clear mechanism, with kernels and orchestration behind explicit boundaries.

Exceptions require a reason, a local owner, and a check, plus what assumption would invalidate
the exception. Avoid global suppressions that make later violations invisible.

## 2. Toolchain and Arch Linux policy

Pin compiler and matching standard library (and MAX/accelerator libraries consistently, when
used); keep manifest and lockfile in the project; a moving nightly is not reproducibility.

Record in build/release evidence: compiler version and package environment, source and
dependency revisions, CPU target, OS and native libraries, optimization/assertion settings,
GPU model/driver/device when applicable, Python implementation/environment when interop is on.

Run `mojo --version`/`build --help`/`format --help` from Neovim's environment — global and
project executables can be different releases; resolve that before weakening diagnostics.

Mojo 1.1 removed the public async task API (`std.runtime.asyncrt`) and prelude coroutine types
(`AnyCoroutine`, `Coroutine`, `RaisingCoroutine`): no stdlib task runtime exists. Async
discipline (cancellation, stale-result suppression, bounded lifetimes) applies only at
host-driven boundaries — Python (§11), GPU `DeviceContext` (§10) — where the host schedules.

Arch is rolling: do not infer vendor support from local installability; check supported
platforms/devices before claiming compatibility. Keep compiler updates separate from system
maintenance for attribution and rollback. Build/test as an ordinary user; review channels,
installers, AUR files, and foreign dependencies before executing them; keep credentials out of
build environments. Opening source must not silently authorize installation, builds, Python
imports, benchmarks, or device access.

Toolchain upgrades are reviewed changes: re-run formatting, compilation, tests, benchmarks,
and foreign-boundary checks; record syntax migrations, no ad hoc historic-compat branches.

## 3. Source structure and naming

`.mojo` filenames for shell/editor interoperability; `snake_case` modules/functions/variables/fields, `UpperCamelCase`
structs/traits, `SCREAMING_SNAKE_CASE` limits/comptime constants. Names expose units/role
(`input_bytes_max`, `offset_elements`, `deadline_ms`); distinguish bytes/elements, rows/strides,
logical shape/physical allocation.

Public contracts before machinery; group by ownership/domain. Explicit imports over wildcard;
no shadowing standard/project names. Pinned `mojo format` decides mechanical formatting. Split
functions above 70 lines at a responsibility boundary; never hide a long algorithm behind
helpers with unexplained preconditions. Annotate public inputs/outputs, and locals only where
precision, element type, or a boundary conversion needs clarifying. `var` is runtime,
`comptime` compile-time; `var` does not license gratuitous reassignment. See
[variables](https://mojolang.org/docs/manual/variables/) and
[compile-time evaluation](https://mojolang.org/docs/manual/metaprogramming/comptime-evaluation/).

## 4. Functions and ownership

Functions use `def`, explicit public return types, `raises` when errors escape; the old
"`fn` required for strict code" rule is dead. See [functions](https://mojolang.org/docs/manual/functions/).

Conventions: `value: T`/`imm` immutable reference, `mut` mutable reference, `var` callee owns,
`out` callee initializes, `ref` parametric mutability, `deinit self` destructive access —
full table with review questions in Detail Files.

`read` was removed in 1.1 (hard error); use `imm`. Transfer `value^` only when giving up
ownership is intended; an immutable argument is not a deep-copy promise; `mut` obeys
exclusivity; constructors commonly use `out self`. See
[ownership and argument conventions](https://mojolang.org/docs/manual/values/ownership/).

Prefer immutable inspection at boundaries. Mutation shows in the signature, with which state
may change before an error documented; ownership-taking states consume/retain/transform/return.
Avoid boolean policy arguments where a named option/domain type is clearer, and tuples mixing
unrelated ownership/status meanings without a contract.

Bounded validated mutation pattern (`consume_budget` fragment): validate every rejection
condition before the single mutation, so rejected calls preserve state. Full fragment in
Detail Files.

## 5. Lifetimes and resource cleanup

Name every list/allocation/file/callback/foreign-object/device-buffer owner; a view must not
outlive its storage, so re-review ownership when values enter closures, containers, async work,
or foreign runtimes. Mojo tracks origins/lifetimes — do not translate Rust lifetimes
mechanically or assume a raw pointer guarantees ownership. See
[lifetimes](https://mojolang.org/docs/manual/values/lifetimes/).

ASAP destruction may destroy an owned value after its last use, not at scope end — lexical
scope is not a lifetime-extension proof. Mojo 1.1 `deinit()` (any `Deinitable`) explicitly
extends lifetime to a point and runs the deinitializer there; use it or a suitable owner when
delayed work needs storage. See
[destruction and lifetime extension](https://mojolang.org/docs/manual/lifecycle/death/).

For device work/callbacks, distinguish submission lifetime from memory lifetime: keep storage
valid until the completion condition is satisfied; enqueuing is not evidence inputs can be
released. Use explicit completion when close/flush/sync/commit can fail meaningfully; cleanup
must not turn failure into success; one owner handles final release including partial-init
failures. Define cancellation as stopping admission, stopping computation, waiting, or only
suppressing publication — never release foreign/device memory merely because a UI task cancelled.

## 6. Errors and assertions

External input: branches and explicit errors. Assertions: internal facts already established.
Tests: verify violations are detected. Do not merge these responsibilities.

Use `raises` where failure is contractual; add context at the layer that knows its meaning,
preserve the underlying failure, and prefer domain error types when callers must distinguish
cases (typed errors exist alongside general `Error`; see
[error handling](https://mojolang.org/docs/manual/errors/)). The example's `Error` messages are
not a machine-readable protocol — production uses a reviewed structured representation,
especially across Python/process/editor boundaries. Never catch-all into zero/empty/success;
report unavailable as unavailable; on cleanup failure during another error, preserve the
primary failure and record cleanup without leaking secrets.

`debug_assert` depends on `ASSERT`; normal assertions are off by default,
`debug_assert[assert_mode="safe"](...)` joins default safe mode. Record the mode:

`ASSERT=all` enables all, `ASSERT=safe` (default) safe only, `ASSERT=none` disables,
`ASSERT=warn` reports without exiting.

Never let a removable assertion be the sole check before unsafe use of untrusted input; keep
assertion expressions side-effect/allocation-free (cost may remain when disabled). See
[`debug_assert`](https://mojolang.org/docs/std/builtin/debug_assert/debug_assert/). Policy:
dev/CI `ASSERT=all`, deployment at least reviewed safe checks, benchmarks on `none`/`warn`
disclose it and never substitute for safety validation; do not infer from `-O0`/`-O3`.

## 7. Bounds and numeric contracts

Choose limits from workload and budget; enforce before allocating, converting, copying,
decompressing, indexing, or launching device work. Contract each of: input
(bytes/records/dimensions/nesting), container (elements, aggregate bytes), numeric value
(range/width/precision/exceptionals), loop (iterations, cancellation granularity), queue
(capacity, retained bytes, full behavior), output (size, truncation/error), retry (retryable
failures, attempts, total deadline), device work (shape, launch bounds, memory, completion).

`Int` is not a fixed-width protocol integer: explicit wire/storage types, validated
conversions. Prove size arithmetic before evaluating — checking an overflowed product is too
late. For `[offset, offset+count)`: establish `length >= 0`, `0 <= offset <= length`,
`0 <= count <= length-offset`, only then form the end.

For tensors, validate rank and each dimension, then prove each multiplication fits the
arithmetic type and memory budget, accounting for strides, padding, alignment, layout, and
backing storage; a valid logical shape does not prove every physical address in range. Define
NaN/infinity/signed-zero/denormal/precision-loss policy and validate before finite-dependent
comparisons. Integer/floating-point conversions are deliberate; narrowing is not formatting.

Nonnegative reduction, `N` elements each `<= V`: `0 <= S <= N*V`, partials included (example:
`N=4096`, `V=1000`, `S <= 4,096,000`). Bound allocation before constructing the list; a later
length check cannot undo allocation.

## 8. State and mutation

Separate raw input from validated state; keep related fields behind invariant-preserving
operations; do not expose mutable buffer length independently of storage/capacity without a
compelling low-level contract. Use distinct states, not contradictory flags; document legal
transitions and failure effects; never publish "ready" before data/handles/transfers are ready.

**Validate → prepare → commit**: preparation failure keeps old visible state; unavoidable
partial mutation returns an explicit partial/recovery result, never implied transactions.
Editor work captures generation + input version at submission and re-verifies before publishing
(cancellation is resources, freshness is correctness). Only completed, still-current requests
publish; rejected/failed/cancelled/obsolete stay distinct (diagram in Detail Files).

## 9. Memory and unsafe boundaries

Prefer owned values and safe containers, paired with application limits — memory-safe can
still exhaust resources; reserved capacity is not a maximum.

Mojo 1.1 pointer currency: unified `MutPointer`/`ImmPointer`/`ImmOpaquePointer`/
`OptionalPointer` alongside `OwnedPointer`/`ArcPointer`; pre-unification aliases
(`MutUnsafePointer`, `ImmUnsafePointer`, `ImmutPointer`, `OptionalUnsafePointer`, etc.) removed,
`UnsafePointer` deprecated for `Pointer`. Mutability lives in the type — prefer explicit
`MutPointer`/`ImmPointer`; `unsafe_mut_cast()` is an unsafe operation, not a convenience.
Unsafety is per operation: raw operations carry `unsafe_` spellings (`unsafe_memcpy()`,
`unsafe_memset()`, `unsafe_destroy_n()`, `Pointer.unsafe_write()`, `unsafe_deinit_pointee()`);
pre-`unsafe_` spellings were removed in 1.1, and each `unsafe_` call site is the review point
whose preconditions are the caller's contract. Prefer safe `Pointer.write()`/`MaybeUninit.write()`
for overwriting a live trivially-deinitializable value. Uninitialized storage is `MaybeUninit`
(renamed from `UnsafeMaybeUninit` in 1.1), conforming to `Movable`/`Copyable`/
`ImplicitlyCopyable`/`Deinitable` only when the contained type is trivially so — do not assume
unconditional conformance. `Pointer` retains explicit unsafe contracts; safe conveniences do not
make every raw operation safe. Full detail in Detail Files; see
[pointers](https://mojolang.org/docs/manual/pointers/) and
[Mojo 1.1 release notes](https://mojolang.org/releases/v1.1.0/).

Every unsafe boundary documents allocation origin, alignment, initialized extent, lifetime,
aliasing, mutability, address space, concurrent access, and which allocator frees it, behind a
small interface with enforceable preconditions. Never create an unchecked pointer merely to
suppress a type/ownership error; if the relationship is external, state it and test rejection
paths. Reuse buffers in hot loops only with reset semantics and an aggregate limit; review
stack size for large locals/nested values; device/foreign copies count toward peak. Length
reset or owner drop does not erase a buffer — secrets need explicit storage/copying/lifetime/
erasure policy.

## 10. Compile-time programming, SIMD, and GPU

Compile-time parameters only for genuinely fixed properties (element type, vector width,
layout, small algorithm set); request/user-sized data stays runtime. `comptime` evaluation and
`comptime if`/`for` differ from runtime — respect restrictions, control specialization. See
[parameters](https://mojolang.org/docs/manual/parameters/) and
[compile-time evaluation](https://mojolang.org/docs/manual/metaprogramming/comptime-evaluation/).
Bound specializations: a Cartesian product of dtypes/widths/layouts/shapes/devices explodes
compile time and binary size; prefer a reviewed finite set with runtime selection. Compile-time
checks validate compile-time facts only, never runtime contents, file sizes, offsets, or
permissions. Direct code beats generated code with no measurable benefit; documented variants
belong in the test matrix.

Kernels start from a scalar CPU reference and precise numerical contract; the optimized kernel
is a second implementation with its own memory/sync obligations. SIMD/GPU detail in Detail Files.

## 11. Python and operating-system boundaries

Python is a dynamic, executable trust boundary: validate imported objects, returns, shapes,
dtypes, lengths, and exceptions before trusting them; keep conversion outside tight loops.
Importing executes code — never import an untrusted project merely to discover metadata.
Files, processes, and network work need path-authority, bounded I/O, supervised execution, and
deadlines. Full boundary rules are in Detail Files.

## 12. Performance and reproducibility

Measure the real workload after correctness; attribute cost (Python conversion, host allocation,
compilation, transfer, synchronization, kernel, output) before optimizing, and record the
measurement environment (Detail Files). Prefer removing unnecessary work and copies before
unsafe memory access or more specializations; keep a simple reference path for tests and
debugging; require reproducible evidence for speed, allocation, or vectorization claims.

Parallel reductions change rounding order: state exact-bits vs absolute/relative/domain
tolerance and accepted error on representative + adversarial data. Sort visible unordered
results for stability. Control test seeds (vary in exploration, record failing seeds); never
let nondeterministic order hide shared-state dependence.

## 13. Tests

Cover empty inputs, exact limits, one beyond each limit, negative indexes, extreme integers,
rejected mutation, ownership boundaries, cleanup, and supported dtype/shape/target combinations.
Numerics: finite extremes, NaN/infinity policy, rounding-sensitive data, scalar comparison.
GPU: tails, multiple launch shapes, explicit completion; unavailable hardware is not a pass.

`std.testing`/`TestSuite`: a test file's `main` discovers and runs module tests via `mojo run`
— no invented `mojo test`. See [testing](https://mojolang.org/docs/tools/testing/). Bounded-window
example (seven tests), commands, sanitizers, and formatting gate are in Detail Files. Report
formatter/compiler/runtime/CPU/GPU separately; syntax review is not compilation, CPU is not GPU.

## 14. Review card and validation

Before merging:

- [ ] Compiler, libraries, formatter, and documentation use a compatible pinned baseline.
- [ ] Public signatures make types, ownership, mutation, and failure visible.
- [ ] Views and foreign/device references cannot outlive their owners.
- [ ] ASAP destruction is accounted for where delayed work retains storage.
- [ ] Input checks remain effective independently of assertion settings.
- [ ] Allocation, work, output, retries, and concurrency have explicit limits.
- [ ] Arithmetic is proven safe before computing sizes, offsets, and products.
- [ ] Rejected operations preserve state or explicitly report partial progress.
- [ ] Unsafe operations have local, reviewable contracts.
- [ ] Specializations and compile-time work are bounded.
- [ ] SIMD/GPU tails, synchronization, and completion are tested where supported.
- [ ] Python conversion and imports cross an explicit trust boundary.
- [ ] Benchmarks state numerical, device, optimization, and assertion assumptions.
- [ ] Test reports distinguish reviewed, compiled, executed, skipped, and unavailable work.

**Validation:** conventions, ownership, destruction, assertions, testing, and build/format
commands reviewed against linked official sources; Markdown/example consistency checked
locally. No compiler was available — examples not compiled/run, GPU and Arch runtime unverified.
The seven tests/commands in Detail Files are the validation path for the pinned toolchain.
**Maintenance:** on Mojo/MAX/Python/device upgrades, refresh syntax and examples together,
record versions tested, remove obsolete guidance instead of accumulating contradictions.

## Detail Files

- `references/REFERENCE_EXAMPLE_AND_COMMANDS.md` — complete bounded-window example with seven
  tests and arithmetic proof, `mojo run`/`build` commands, sanitizer note, CI formatting gate.
  Open with `muse.read` when adopting the example or running its tests.
- `references/KERNELS_AND_BOUNDARIES.md` — state-transition diagram, SIMD and GPU review
  checklists, Python interoperability, files/processes/network rules, performance measurement
  recording. Open with `muse.read` for kernel, boundary, or benchmark work.
- `references/MEMORY_AND_UNSAFE.md` — argument-convention review questions, `consume_budget`
  fragment, Mojo 1.1 pointer/`MaybeUninit`/`unsafe_` detail. Open with `muse.read` for
  ownership-convention or pointer work.
- `references/EDITOR_AND_DOCS.md` — Neovim/Diver integration (`mojo-lsp-server`, workspace
  trust, helper-output schema) and documentation/media rules. Open with `muse.read` when wiring
  editor tooling or authoring docs.
