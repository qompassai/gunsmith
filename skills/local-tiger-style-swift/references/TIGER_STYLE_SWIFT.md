<!-- TIGER_STYLE_SWIFT.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Swift

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0 · **Target:** Swift 6.2, Swift 6 language mode
(complete strict concurrency), SwiftPM · **Review targets:** 100 columns
(swift-format's default), 70 physical lines per ordinary function ·
**Platform:** Arch Linux (Linux Swift, no Objective-C runtime), official
swift.org toolchains.

An independent adaptation of TigerBeetle's Tiger Style and the supplied
Tiger Style for Lua v1.0, not an official TigerBeetle standard, written
fresh against primary sources [W1–W5] (Detail Files). Honesty note: no
Swift toolchain was installed on primo or the sandbox when written
(probed 2026-10-17), so the reference module is reviewed, not
compile-verified. Never report an unrun gate as passed.

## 1. The Tiger Style Contract

Hierarchy, as project policy: (1) correctness, invariants, resource
bounds, authority boundaries; (2) predictable resource use, measured
optimization; (3) readability, reviewability, testability. Swift meets
this halfway — memory safety, value semantics, exhaustive matching, and
since Swift 6 compile-time data-race safety in the full language mode.
The compiler cannot check bounds on data sizes, error-surface discipline,
Optional intent, or lifetime reasoning across closures and tasks; those
remain the author's contract, visible without reverse-engineering.

**MUST** = safety requirement; **SHOULD** = default changeable with a
documented reason. Language facts and policy stay separate; the 70-line
and 100-column targets are review aids — never damage formatter output
for a metric. Contract order: **invariants (types) → validation (typed
throws) → bounded execution → explicit outcome**.

## 2. Language and Runtime Assumptions

**Swift 6.2** (September 15, 2025, with Xcode 26 [W1]) in **Swift 6
language mode** (`.swiftLanguageMode(.v6)` per target in Package.swift):
complete strict concurrency, typed throws (`throws(E)`, Swift 6.0 [W2]),
data-race safety as a compile-time property. Swift 6.2's approachable
concurrency (optional default actor isolation in app targets) and new
types (`InlineArray`, `Span`) change none of these rules; §20 covers
what stays deliberate under default isolation.

House code targets **Linux**: swift-corelibs Foundation, no Objective-C
interop, no UIKit/AppKit — Darwin-only APIs are a review finding. ARC
manages class lifetimes; values copy. Stdlib and Foundation are the
default substrate; third-party packages are deliberate (§22). Pairing:
sourcekit-lsp (LSP), `swift-format` (formatter; house default over the
also-catalogued third-party SwiftFormat — one per project), `lldb-dap`
(debugger), no SCIP indexer in Diver, no separate linter — zero warnings
under complete strict concurrency is the lint bar. Diver paths and the
dated install probe: Detail Files.

## 3. File and Module Layout

SwiftPM layout is the module layout: `Sources/<Target>/`,
`Tests/<Target>Tests/`. In a file: `import`s alphabetical, declarations
in dependency order, `// MARK: -` only for genuinely multi-concern files
(a growing file is first a candidate for splitting). Access is layout:
`private`/`fileprivate` helpers, `internal` default, `public` the
deliberate export. One primary type per file, named for it, except its
small `extension`s or a tight family of tiny value types. Package.swift
gets the same review; targets and dependencies alphabetical where allowed.

## 4. Assertions, Preconditions, and Postconditions

`assert`: debug-only invariants the author controls. `precondition`:
caller contract violations (programmer error — crashing is correct).
`fatalError`: truly unreachable states, message saying why. **Typed
throws (§7): everything data-shaped** — bad input must never crash; a
parser that `precondition`s on untrusted bytes has inverted the ladder.
Postconditions are return types (non-Optional = proven) and doc
`Returns:` lines. Checks ride at boundaries (§5); internal code trusts
the boundary and asserts cheaply.

## 5. Bound Everything

Swift will happily allocate a 4 GB array from a length field.

| Resource | Policy | Exhaustion behavior |
| --- | --- | --- |
| Input sizes (arrays, data, strings) | Named maxima, checked at decode/entry | Typed error (§7), never a trap |
| Integer accumulation | Check before adding — `+` traps on overflow | Typed error; `addingReportingOverflow` where the flag is the API's shape |
| Recursion depth | Data-derived recursion: explicit depth parameter and cap | Typed error at the cap (JSON/XML inputs) |
| Task fan-out | Named maximum in-flight count | Queue/backpressure, not OOM |
| Retries | Named attempt caps, backoff ceilings | Error after the cap; no `while true` retry |
| Buffers/Data growth | Byte cap checked per append iteration | Typed error; partial data discarded, not returned |

Constants carry units in their names (§9) — `maxItemCount`,
`maxPayloadBytes` — beside the type whose contract they bound.

## 6. Control Flow

`guard` early exit: preconditions at the top, happy path unindented.
Exhaustive `switch`; a `default` on an owned enum is a finding (tomorrow's
new case becomes silent misbehavior), `@unknown default` is for foreign
enums. Iterate collections directly; index arithmetic needs its proof in
a comment or guard. `defer` owns cleanup across multiple exits (§14).
Flatten `if let` pyramids with `guard let` chains or intent-named
`compactMap`-family transforms.

## 7. Error Handling and Typed Throws

The error surface is a designed API: **public APIs throw typed**
(`throws(E)`), one `<Domain>Error` enum per subsystem, cases named for
the violation (`emptyInput`, `itemCountOutOfRange(count:limit:)`,
`totalWouldExceedLimit(limit:)`) carrying reaction data (indices, counts,
limits), `Equatable` for tests, `Sendable` because errors cross domains
(§20). Callers get compiler exhaustiveness — a new case is
compile-visible to every handler. Internal helpers throw the same type;
crossing layers wraps in the layer's own case, never leaking the lower
type publicly; doc `Throws:` lines get parameter-level care. Bare
`throws` publicly needs a recorded reason.

Never swallow (`catch {}`, `try?` without a comment proving the loss
acceptable); never turn a data error into a trap (§4). `Result` stores or
delivers outcomes asynchronously; it is not a sync throws substitute,
and `Never`-throwing paths excuse nothing either.
Async errors propagate through structured concurrency — an unstructured
`Task` printing its error away is a defect.

## 8. Absence, False, and Defaults

Keep meanings separate: `nil` = no value yet/ever; empty collection = a
value, none of them; thrown error = required but unproducible.
Force-unwrapping is banned on production paths; implicitly unwrapped
optionals are for platform bridging (IBOutlets, two-phase init), never
house library code. `??` names a deliberate fallback, documented where
silent; default parameters are genuine defaults, not absence in disguise.
Dictionary subscript is Optional — handle it, or use `default:` only
where absent truly means empty.

## 9. Numbers, Counts, and Units

`Int` is the platform word (64-bit on house targets); fixed-width types
only where wire/FFI contracts dictate. Overflow traps: check before
arithmetic (§5) or use `addingReportingOverflow`/
`multipliedReportingOverflow`; wrapping `&+`/`&-`/`&*` only where
wraparound is the semantics (hashes, checksums, PRNGs), commented.
`Double` default, `Float` for storage/interop; money is never binary
floating point (minor units or `Decimal`, choice in name/doc).
Conversions explicit and fallible (`Int(exactly:)`; `UInt32(clamping:)`
only when clamping is stated policy). Units in names: `timeoutSeconds`,
`sizeBytes`, `radiusPoints` — `TimeInterval` still says `Seconds` across
API boundaries.

## 10. Collections and Data Shapes

Structs with named fields are the record type; `[String: Any]` domain
data is an untyped hole and a finding. Arrays: ordered work. `Set`:
membership/uniqueness. `Dictionary`: genuine mapping, no order assumptions
(§16). Enums with associated values model closed states
(loading/loaded/failed), beating boolean flag pairs. Never store a
`Substring` beyond its producing expression (it retains the source);
convert to `String` at boundaries; `ArraySlice`/`Span` (6.2) are
borrow-scoped performance tools. Codable DTOs stay separate when wire ≠
domain; validate sizes before materializing (§5) — `JSONDecoder` builds
whatever the bytes describe.

## 11. State, Mutation, and Ownership

**Structs and enums are values**: assignment copies logically (CoW defers
the physical copy), aliasing is designed out, mutation is local and
`mutating`-marked. **Classes are ARC references**: deterministic
destruction at last strong release, no GC pauses, hazards are retain
cycles and shared-mutation races (§20). Break cycles with `weak` (proof:
outlives by design, nil is a real state) or `unowned` (stronger proof:
can never outlive, nil would be a bug). A class needs an identity or
shared-lifetime reason, stated, and is `final` unless designed for
inheritance (open = API surface §14 + dispatch cost §15).

Shared-mutable state is actor-isolated (§20) or a deliberate class with a
documented synchronization story — no third option in Swift 6 mode.
Global mutable `static var` outside actor/global-actor isolation is
banned. Closures capture variable references, not snapshots, unless the
capture list says otherwise; capture lists are ownership decisions,
reviewed as such. `ObservableObject`/`@Observable` are app-layer;
libraries expose values and async sequences. Every mutation must answer:
who observes the intermediate state, under which isolation? "Anyone,
none" means the design is wrong.

## 12. Function Design

Small, Guideline-named (§21), call site reads as a sentence, near or
below 70 lines. Labels are API; dropping one (`_`) needs a reason
(unambiguous operands). Overloads differ by meaning, not trivia; defaults
shorten genuine families. Long functions are usually two abstractions
(parse+validate+execute) — split at §1's seams. Return values, not
out-parameters (tuples for small multiples, struct past three); `inout`
only for mutation-as-the-point (the sort-in-place family), marked in the
name.

## 13. Scope

`internal` default, `private`/`fileprivate` eagerly, `public`
deliberately — each `public` symbol is an API commitment (§14).
Extensions organize conformances; a `private` helper in another file's
extension is scope theater. No shadowing even where legal. Nested types
(`Config.Limits`) namespace small related types instead of prefixing.

## 14. Resource Lifetime and Memory

ARC is deterministic; the bugs are cycles (§11) and over-retention (a
`Substring`, a captured array, a never-ending task holding its context).
Close `FileHandle`/streams on every path, `defer` at acquisition. Cancel
a stored `Task` in its owner's `deinit`/`close()`; an unowned detached
task is a leak with a stack. Public symbols are forever-ish: deprecate
via `@available(*, deprecated, message:)` with a migration note, remove
only at a major version, never depend on `@_spi`/underscored APIs from
outside their module.

Don't defeat CoW (mutating a shared buffer in a loop after bridging it
immutable); capture the field, not the big owner (`weak` where lifetime
dictates); a cache is bounded with an eviction policy, even if that
policy is "process-lifetime by design" said aloud (§5).
`withUnsafeBytes`/unsafe pointers are §17's audited hatches: scoped,
minimal, never crossing an API boundary. `autoreleasepool` is Darwin-only;
on Linux, lifetime reasoning stays ARC-explicit.

## 15–19. Performance, Determinism, Security, Filesystem, Processes

Full rules in `references/PLATFORM_PERFORMANCE_SECURITY.md` (Detail
Files): measured per-platform performance, sorted boundary output,
validating decode and the unsafe perimeter, atomic writes and path
checks, argv process execution with timeouts.

## 20. Concurrency: Actors, Sendable, and Structured Tasks

Complete checking turns data races into compile errors inside the
checked world; a `Sendable` warning is a design question, not something
to suppress.

- **Isolation domains are architecture.** Each piece of mutable shared
  state belongs to exactly one actor (or global actor, e.g. `@MainActor`
  for UI/main). Domains are stated by declaration, not comments;
  cross-domain `await`s are countable.
- **`Sendable` is the border law.** Values, immutable classes, and actors
  cross domains; anything else does not. `@unchecked Sendable` is an
  unverifiable personal guarantee (§17) — proof comment required.
- **Structured concurrency scopes work.** `async let` for fixed small
  parallelism, task groups (bounded, §5) for dynamic sets; children
  inherit priority and cancellation, errors propagate to the scope, the
  scope waits for children. Unstructured `Task` only at fire-and-own
  boundaries with stored handles and cancellation ownership (§14).
- **Cancellation is contractual** beyond trivial work: cooperative,
  checked at loop heads (`Task.isCancelled`,
  `try Task.checkCancellation()`) and before committing partial results;
  non-cancellable functions say why. Never block the cooperative pool —
  blocking work is isolated, bounded, counted.
- Default isolation may cut annotation noise in app targets; library and
  server code declares isolation explicitly — the domain map is the
  design documentation.

## 21. Naming, Formatting, and Documentation

API Design Guidelines [W3] are the naming law: clarity at point of use,
needed words only, role not type, fluent phrases (`x.append(y)`,
`x.insert(y, at: 0)`), `sort`/`sorted` mutating pairs (verb /
-ed-or-ing noun), Bool assertions
(`isEmpty`, `hasPrefix`), capability protocols in `-able`/`-ible` or
nouns. Acronyms per the Guidelines (`url`/`id` in lowerCamel, `URL`/`ID`
leading UpperCamel). House additions: units across API boundaries (§9),
`<Domain>Error`, bound constants `max…`/`limit…` so grep finds §5 in code.

swift-format, `.swift-format` JSON, defaults 2-space/100-column [W4],
check mode in the gate (`swift format lint`/`--strict` family per pinned
version; standalone vs toolchain subcommands differ — the build script
records which). SwiftFormat is a different formatter: one per repo, named
in the tooling record. Import sorting and trailing commas are formatter
config, not review debate.

Doc comments (`- Parameter`, `- Returns`, `- Throws`) render in
sourcekit-lsp/DocC; a public API without `Throws:` is an incomplete
contract (§7). Body comments explain constraints: bound provenance (§5),
`unowned` lifetime proofs (§11), why a `#if` exists — `#if os(Linux)`
names the corelibs gap (§2). Delete commented-out code.

## 22. Dependencies

SwiftPM only. Package.resolved committed in app and library repos alike
(consumers resolve their own; the library's gates need the pin). Exact or
narrow-ranged versions by manifest policy, never floating
`branch:`/`revision:` in shipped code. Review a new dependency like
vendored code (§17): platform support (Darwin-only in a Linux target is a
build failure with extra steps) and concurrency annotations (one forcing
`@unchecked Sendable` on you charges interest). Foundation first —
reaching past it is a review conversation. swiftly pins the toolchain as
Package.resolved pins libraries (Detail Files).

## 23. Language-Specific Engineering

Full rules in `references/PLATFORM_PERFORMANCE_SECURITY.md`: `some`
over `any`, retroactive conformance, wrappers/builders, `#if` lattice,
FFI facades.

## 24. Testing

Swift Testing (`@Test`, `#expect`/`#require`, parameterized) for new
suites — ships with Swift 6.x [W2]; XCTest where suites exist or its
machinery (performance, UI) is the point. Half validation (success paths,
boundary-exact values), half adversarial (overflow-shaped inputs,
empty/maximal collections, malformed bytes, cancellation mid-operation,
non-Sendable misuse — a compile-fail negative test kept as a commented
fixture or harness, never a surprise). Same language mode as the code;
Swift 5-mode green proves nothing about §20. Linux is the house platform;
Darwin results reported separately (§15).

## 25. Review Checklist

- [ ] Swift 6 language mode set; strict-concurrency warnings zero.
- [ ] No force-unwrap, force-try, or implicitly unwrapped optionals on production paths.
- [ ] Inputs bounded by named constants, validated before work.
- [ ] Accumulations and index arithmetic checked before they can trap.
- [ ] Public errors typed (`throws(E)`); no silent swallowing.
- [ ] Value types by default; classes justified by identity/lifetime.
- [ ] Capture lists and `weak`/`unowned` carry lifetime reasoning where non-obvious.
- [ ] Shared mutable state actor-isolated; `@unchecked Sendable` absent or proof-commented.
- [ ] Fan-out, retries, child processes carry §5 bounds and timeouts.
- [ ] Set/Dictionary-derived output sorted at the boundary.
- [ ] One formatter (swift-format) clean; Package.resolved committed and current.
- [ ] Gate results per platform, only for gates actually run.

## 26. Anti-Patterns

The avoid/prefer table is in
`references/PLATFORM_PERFORMANCE_SECURITY.md`.

**Final rule:** a reviewer should identify a module's contracts, error
surface, bounds, ownership, and concurrency domains without
reverse-engineering hidden conventions.

## Detail Files

- `references/PLATFORM_PERFORMANCE_SECURITY.md` — full §§15–19, 23, 26.
  Open with `muse.read` when optimizing, handling untrusted
  input/files/processes, using unsafe/FFI surfaces, or checking
  anti-patterns.
- `references/REFERENCE_MODULE.md` — the worked bounded-sum module and
  its validation record. Open with `muse.read` for the example code.
- `references/TOOLCHAIN_LAYOUT_SOURCES.md` — install probe, swiftly
  route and gate commands, Diver pairing paths, repository layout,
  sources [W1–W5]. Open with `muse.read` when pinning a toolchain,
  laying out a repo, or following a citation.
