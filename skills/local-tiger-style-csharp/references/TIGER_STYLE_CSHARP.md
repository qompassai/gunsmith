<!-- TIGER_STYLE_CSHARP.md — Independent language adaptation; no active scripts. -->
# Tiger Style for C#

> **Safety first. Performance second. Developer experience third.**

Version 1.0. Primary target: **.NET 10 (LTS), C# 14**; .NET 8 reached end of
support 2026-11-10 — do not target it for new work. Review targets: 100
columns (subject to formatter), 70 lines per ordinary function. Platform:
Arch Linux; portable core, explicit engine/OS adapters.

Estate C# is mostly engine-facing (Unity/Godot, shipping on Windows) plus
plain .NET tools, not ASP.NET by default. Engine compiler/runtime ceilings
win; elsewhere these rules are the contract. Adapted from TigerBeetle's
Tiger Style and Tiger Style for Lua v1.0; not an official standard.

## 1. Contract

Priority: (1) correctness, invariants, bounds, authority; (2) predictable
resources, measured costs; (3) readability, review, testing. Code reveals
inputs, failure outcomes, maximum work, mutable state, owners, postconditions.
Nullable analysis, analyzers, and types are the static half; explicit
validation at the trust boundary is the runtime half — neither substitutes
for the other. **MUST** = safety requirement; **SHOULD** = default changeable
with a documented reason. Language facts and project policy stay separate;
70 lines / 100 columns are review aids — never damage formatter output for a
metric. Exceptions name owner, reason, evidence, review date. Each public
operation: **input → validation → bounded computation → validated change →
commit → cleanup**, stating whether failure leaves state unchanged,
partially updated, or needing recovery.

## 2. Language and Runtime

Declare TFM, language version, SDK, OSes, and engines in build files.
Baseline: .NET 10 / C# 14 (default for `net10.0`), supported to 2028-11-14;
.NET 8 and .NET 9 left support 2026-11-10 [C1][C2]; new work never starts
on STS.

- Pin `LangVersion` (project or `Directory.Build.props`); never ship
  `latest`/`preview`. Pin SDK in `global.json` with roll-forward policy.
- `<Nullable>enable` in shared props from the first commit; retrofitting is
  debt this guide never creates.
- Engines generate project files and choose compiler/TFM: pin `LangVersion`
  to what the engine accepts, record engine version beside it; rejected
  syntax is unavailable however new the local SDK.
- JIT, Native AOT, Mono, IL2CPP differ: reflection/dynamic may be trimmed
  or unsupported under AOT/IL2CPP. Isolate runtime-specific behavior behind
  a boundary; test on the shipped runtime.

## 3. File and Project Layout

One primary type per file, named after it, file-scoped namespace matching
the directory. Order: usings, constants, fields, constructors, public API,
private helpers. `Directory.Build.props` carries `Nullable`,
`LangVersion`, `TreatWarningsAsErrors` (at least CI), `AnalysisLevel`,
`EnforceCodeStyleInBuild`; exceptions are visible opt-outs with reasons.
Committed `.editorconfig` carries analyzer-enforced style and must agree
with the formatter (§23). `global.json` pins SDK; `nuget.config` declares
sources (§25). Never hand-edit engine-generated files or generated code
(`*.g.cs`, designer output): exclude from formatter/analyzer gates,
regenerate instead. Constructors start no work — no I/O, threads, or service
calls; construction establishes invariants, a separate step runs.

## 4. Assertions and Boundary Validation

`Debug.Assert` is for programmer invariants not needed for safe rejection:
it is compiled out of Release and must never contain mutation, authorization,
or any needed side effect. Reject external input explicitly at the boundary
with a precise exception — `ArgumentNullException.ThrowIfNull`,
`ArgumentOutOfRangeException.ThrowIfNegative` and siblings, or a domain
exception. Guards sit atop the public member before state is touched, so
failure leaves state unchanged. Postconditions live in docs (§24) and tests
(§28), including Release. Nullable flow analysis is static evidence, not the
rejection path: reflection, deserialization, unmanaged callbacks, and engine
serialization can all deliver null where the type says never (§26).

## 5. Bound Everything

Every externally influenced size, count, duration, and fan-out gets a named
constant and rejection or clamp at the boundary: item count
(`ItemCountMax`, checked before per-element work or allocation); bytes
(`PayloadSizeMaxBytes` for payloads, file reads, captured output; streams
read in bounded chunks, never `ReadToEnd` on untrusted length); time
(`Timeout` as `TimeSpan`, enforced by `CancellationToken`); fan-out
(`MaxParallelism` via bounded channel/semaphore, never one task per item
over unbounded input); recursion depth over external data (`DepthMax` —
attacker-shaped depth is stack-overflow DoS); retries (named max attempts +
shared overall deadline + backoff, all three). Constants are `PascalCase`,
beside their enforcer; a bound assumed elsewhere is documented at both ends.

## 6. Control Flow

Guard clauses first; success path shallowest — deep nesting means two jobs
(§12). Switch expressions/pattern matching over if-chains; trust-boundary
values (deserialized enums, engine callbacks) get a throwing discard arm.
Loops for stateful work, LINQ for bounded transforms (§10); never modify
while enumerating (bounded snapshot first). No `goto` outside generated
code, no boolean flags (§12), per-iteration cost visible.

## 7–8. Errors, Absence, Defaults

Full text: `references/extended-engineering.md`. Contract violations throw
precise exceptions (messages name the value's role, never secret content);
expected failures return via `TryX(out ...)`/result types — exceptions are
not routine control flow. Catch narrowly; empty catch forbidden; bare
`Exception` only at a top-level boundary that logs and translates/terminates
by policy. Wrap preserving the inner exception; rethrow bare `throw;`.
Cancellation propagates, never becomes a failure result. Custom exceptions:
few, standard constructors, `sealed` unless a designed family base. Async
failures surface where awaited — document them; no unowned fire-and-forget
error copy (§21).

Nullable is contract law: `string` never null, `string?` a designed state;
suppressed warnings falsify it. Null/empty/missing are distinct — prefer
empty collections, null only for named "not yet known". `!` only with a
commented proof. `default(T)` only where zero is designed; otherwise
uninitialized. Default parameter values compile into callers — choose as if
permanent. `??`/`?.` only where absence is benign. Value absence via
`Nullable<T>`/result types, never sentinels.

## 9. Numbers, Counts, Units

Units in name or type: `Timeout` is `TimeSpan`, `PayloadSizeBytes` is bytes;
a bare `int interval` invites ms/ticks/frames confusion. Counts/indexes are
`int`; byte sizes/offsets past 2 GiB are `long` — state which per API.
Unsigned is for bit work/interop, not "can't be negative". Boundary
arithmetic runs `checked` or pre-addition form (`value > TotalMax - total`,
§31) that cannot overflow either way; silent wraparound in size math is a
memory-safety bug. Never `==` on computed doubles — stated tolerance.
Money/exact quantities: `decimal`. Engine `float` and tool `double` have
different precision contracts; convert deliberately. Boundary enums are
validated (§6); persisted enums by name or frozen numeric mapping, never
compiler-assigned values. Time: `DateTimeOffset` for instants crossing
machines, injected `TimeProvider` for testable logic (§17), `DateTime` only
for genuine local wall-clock domain concepts.

## 10. Collections, LINQ, Data Shapes

Full text: `references/extended-engineering.md`. By contract: fixed/owned/
hot = arrays; growable = `List<T>` with capacity bound; exposed =
`IReadOnlyList<T>`/`IReadOnlyCollection<T>`/`ReadOnlySpan<T>`, never a
mutable collection you keep using; thread-shared = immutable or
locked/confined (§11). Dictionary keys state their comparer (`Ordinal` for
machine keys) and need a deliberate `Equals`/`GetHashCode` story. LINQ is
deferred: materialize once, named, bounded
(`query.Take(ItemCountMax).ToArray()`); never return an unmaterialized query
over mutable state as a snapshot; validate before building (exceptions defer
too). Hot paths use loops, ordinary code readable LINQ. Data shapes: records
(§26) or small sealed validated classes, not settable bags.

## 11. State and Mutation

Immutable by default (`init`/`required`, records with `with`, readonly
fields); mutation is a visible decision. Mutable state has one owner and one
synchronization story, written on the type: confined to a named thread,
guarded by a private lock object (never `lock (this)` or a public object),
or serialized by channel/queue. Static mutable state is a hidden global:
bounded size, stated owner, test story, or it does not ship — engine
singletons included. Every `+=` on a long-lived object has its `-=` on the
teardown path, or a documented publisher-lifetime reason; handler leaks are
the standard C# leak (§15). Commit only after validation: build, validate
whole, swap. A half-updated object visible to another thread or re-entrant
callback is a partial commit.

## 12. Function Design

Ordinary methods near/below 70 lines; the threshold starts a conversation
("one long switch over a closed set" is a legitimate answer), never bought
by crushing code. One job per method, named for it; separate decoding,
validation, computation, I/O for independent testing. Over ~5 parameters or
a second boolean → parameter record; a behavior-switching boolean splits
into two honestly named methods. Public async methods end in `Async`
(engine callback names exempt), return `Task`/`Task<T>`; `ValueTask` only
per §21. Overloads differ in contract, never only by nullable annotation.
Precise return types: `object`, `dynamic`, or bare `Task` for a result at a
public boundary is a contract failure; `dynamic` banned outside a documented
interop shim. Properties/indexers cost like a field read — I/O, heavy
allocation, or throwing getters are methods pretending.

## 13. Scope

Smallest visibility that works: `private` default, `internal` for assembly
collaboration, `public` only as published contract — widening is forever
once depended on. One file-scoped namespace per file, matching folder role;
types not belonging to it do not belong in the file. Usings sorted, minimal,
enforced; global usings limited to a reviewed project-wide set in one place.
Nested types are private implementation details; one wanted elsewhere is its
own file (§3). `partial` only for generated/hand-written pairing (source
generators, engine/editor extensions), named as such — not one class in five
places.

## 14–20. Resources, Performance, Determinism, Security, Files, Processes

Full text: `references/extended-engineering.md`. Binding summaries:

- **Lifetime (§14):** creator disposes `IDisposable` on every path, docs say
  who; `using`/`await using`, cleanup registered as acquisition succeeds,
  ownership transfer in return docs/shape, `SafeHandle` over finalizers. One
  long-lived `HttpClient`/factory, never per call; dispose token sources,
  registrations, timers; streams/connections scoped to their operation.
  Engine objects are not `IDisposable` (Destroy/scene-unload separate);
  wrappers owning both document both. Own `Dispose`: idempotent, partial-safe,
  never throws.
- **Allocation/performance (§§15–16):** know retention roots (handlers,
  statics, caches, capturing closures); caches bounded with eviction. Hot
  allocation visible and accounted (boxing, `params`, per-frame logging/LINQ);
  ordinary code allocates freely. Pool large cycling buffers, return always;
  reuse large-object-heap buffers (~85,000+ bytes); struct copies via
  `in`/`ref readonly` where measured. Profile first (BenchmarkDotNet/engine
  profiler), record before/after; order I/O batching, loop allocation,
  accidental O(n²), then micro-optimization. `Span<T>` stack-only, `Memory<T>`
  heap-safe; no per-frame string building/reference fetching. Async is not a
  speedup.
- **Determinism (§17):** no ambient dependence in persisted/hashed/tested
  output: sort keys before serializing; machine strings `Ordinal` +
  `InvariantCulture`, human text names culture; injected `TimeProvider`,
  monotonic deadlines, seeded randomness, tokens from
  `RandomNumberGenerator`; bit-exact float stated/tested; explicit
  serialization options.
- **Security (§18):** validate at boundaries (deserialization, reflection,
  `P/Invoke`, engine/plugin/mod callbacks), trust inside. No
  `BinaryFormatter`, `dynamic` execution of external text, or untrusted
  assembly loads without a trust decision; bounded allowlisted
  deserialization with pre-parse size limits. SQL parameterized always; XML
  `DtdProcessing` prohibited, no external resolution; regex timeouts;
  secrets never in source/logs/exceptions/fixtures; `unsafe` small with
  commented invariant and adversarial tests; narrow capabilities.
- **Filesystem/processes (§§19–20):** `Path.Combine`; containment on
  canonicalized paths with separator appended, ordinal (prefix ≠
  containment); intent-expressing open modes over check-then-open, stated
  symlink policy; atomic same-volume temp+flush+`File.Move`; unique temp
  names in owned dirs; XDG locations, cwd untrusted. No shell:
  `UseShellExecute = false`, exact program, `ArgumentList`; stated cwd,
  pruned environment, deadline/kill owner (kill tree, reap); bounded output
  drained concurrently; exited/killed/failed-to-launch distinguished;
  `cmd /c`/PowerShell wrappers are shells.

## 21–25. Async, Naming, Formatting, Docs, Dependencies

Full text: `references/extended-engineering.md`. Binding summaries:

- **Async (§21):** async all the way; no `.Result`/`.Wait()`/
  `.GetAwaiter().GetResult()` outside a documented framework-forced shim.
  Libraries `ConfigureAwait(false)` (CA2007); app/engine capture deliberate;
  one position per layer. `CancellationToken` last, passed down, honored.
  `Task.Run` measured CPU only; `async void` handlers only; `ValueTask`
  profiled hot paths, awaited once. Fire-and-forget owned/observed/bounded.
  Locks short, never across `await`; engine/`Task` async cross only at
  explicit adapters.
- **Naming (§22):** BCL conventions — `PascalCase` types/methods/properties/
  events/constants/enum members, `camelCase` parameters/locals, `_camelCase`
  private fields, `I` interfaces, `Async`/`Try`/`Create`. Units in
  names/types; no implementation encoding or Hungarian. Constants
  `PascalCase` (deliberate deviation from sibling `UPPER_SNAKE_CASE`).
- **Formatting (§23):** CSharpier alone owns whitespace — pinned local tool,
  `printWidth: 100`, 4 spaces; deterministic re-printing holds the width
  bound `dotnet format` cannot. `dotnet format --verify-no-changes` checks
  style/analyzers in CI, never reformats; `dotnet csharpier check` is a gate;
  `.csharpierignore` for generated/vendored. Tool-less exception recorded.
- **Docs (§24):** XML docs on public members carrying the contract; comments
  explain why; `TODO` owner+reason; no commented-out code or required
  headers; external docs plain Markdown, traceable claims.
- **Dependencies (§25):** pinned/single-sourced (Central Package
  Management), lock-file restore, declared `nuget.config` sources; review
  build-time code, prefer BCL, CI vulnerability scan; engine packages exact
  versions, no auto-update under shipped builds.

## 26. Language-Specific Engineering

Full text: `references/extended-engineering.md`. Records are the default
data shape (§10) — `record class` vs `record struct` by copying/identity/
nullability, `with` copies, and records do not validate (validating factory
or constructor checks for domain components). Pattern matching carries
dispatch/validation (§6). Primary constructors suit DI/record-like classes;
captured parameters have wider in-type visibility, so write the explicit
constructor when capture surprises. Collection expressions/target-typed
`new()` where the target is obvious; spread copies. Nullable analysis is
lied to by deserialization, reflection, `Activator`, engine serialization,
and unannotated dependencies — validate at boundaries (§4), trust dependency
annotations only if it enables nullable. Interpolation by default, raw
literals for embedded formats, never SQL (§18) or shell (§20). `sealed`
unless inheritance is designed. Events/indexers/operators/conversions obey
§12 cost honesty; failing/heavily allocating implicit conversions are
defects.

## 27. Arch Linux Development

Supported Arch, full-system updates, no partial upgrades. Per-major .NET
packages in `extra` (currently `dotnet-sdk-10.0`, versioned lines coexist);
`global.json` selects, validated SDK recorded. Project tools via `dotnet
tool restore`, not global installs. Roslyn language server is house LSP
(OmniSharp fallback only); netcoredbg via DAP. Recipes/versions: toolchain
detail file.

## 28. Testing

Plain .NET: **xUnit v3**; engine-hosted: **NUnit** (Unity Test Framework).
One runner per project. Split evenly — **half validation, half
adversarial**. Validation: exactly-at-maximum admitted, one past
rejected, empty/single inputs, designed nulls, §4
postconditions, disposal on success. Adversarial: nulls where type says
never, deserializer-invented enums, oversize/malformed payloads, cancellation
mid-operation, disposal during use, concurrent callers vs the §11 story,
culture/time-zone shifts vs §17, double-returned pooled buffers, unawaited
faulting tasks. Async tests await real operations with a test timeout (a
test that can hang is a defect); cancellation is tested by cancelling. Engine
tests: pure logic against the engine-free core carries most weight;
engine-hosted only where the engine is genuinely needed. Deterministic:
seeded randomness, `TimeProvider` fakes, no wall-clock sleeps, no inter-test
order dependence.

## 29–31. Review Aids and Reference Module

Checklist and anti-pattern table (restating §§1–28, no new rules): toolchain
detail file. The reference module sums at most **1,024 nonnegative
integers** to a maximum total of **1,000,000**: count validated first,
elements in order, first error returned, `value > TotalMax - total` pre-addition check that cannot
overflow in `checked` or default context. Input unmodified, no partial
result, caller must not mutate concurrently; upstream byte parsing needs its
own byte/allocation/depth limits. Types retire string/float callers at
compile time; runtime still defends null, negatives, and both budgets. O(n),
n ≤ 1,024, no allocation beyond the rejection exception. Self-test: four
validation + six adversarial cases, prints `C#: 10 cases passed`. A small
arithmetic/contract reference, not the file/process/async policies. Complete
source: detail file below.

**Final rule:** a reviewer identifies limits, invariants, state transitions,
resource owners, failure behavior, and external capabilities without
reverse-engineering hidden conventions.

## Detail Files

- `references/extended-engineering.md` — §§7–8, 10, 14–26 in full. Open with
  `muse.read` when a task turns on any of these beyond the main summaries.
- `references/toolchain-layout-sources.md` — §27 Arch packages, validation
  recipes, Roslyn/OmniSharp and netcoredbg versions; §§29–30 checklist and
  anti-patterns; repository layout; sources/provenance (reviewed
  2026-10-14). Open with `muse.read` for setup, layout, provenance, or a
  full review pass.
- `references/bounded-sum-reference.md` — §31 complete source:
  `ValidationException` hierarchy, `BoundedSum.Sum`, 10-case self-test.
  Open with `muse.read` when implementing/reviewing the reference example.
- `references/documentation-rendering.md` — images, HTML, CSS, SVG, video,
  JavaScript in documentation, mathematics/resource models, renderer
  compatibility. Open with `muse.read` when publishing beyond plain Markdown.
