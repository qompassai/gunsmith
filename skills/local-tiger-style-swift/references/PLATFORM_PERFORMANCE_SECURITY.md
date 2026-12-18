# Tiger Style for Swift — Performance, Determinism, Security, Platform

Detail file for `TIGER_STYLE_SWIFT.md` (§§15–19, 23, 26 there).
Section numbers below match the main guide.

## 15. Performance

Measure with Instruments/signposts on Darwin and `perf`/timing harnesses
on Linux, and record the target platform in any claim — Linux and Darwin
performance stories diverge (Foundation implementations differ, §2).
Source-level rules that survive measurement: value types and
generic-specialized code paths in hot loops (existentials — `any
Protocol` — add indirection and allocation; use `some`/generics where the
abstraction is static); `reserveCapacity` when the final size is known
(`Array(unsafeUninitializedCapacity:)` only in audited hot code); do not
defeat CoW (§14); `Span` (Swift 6.2) gives borrow-scoped buffer access
without copying and is the modern spelling for hot read paths.
Concurrency is not a speed multiplier by default — structured fan-out is
bounded first (§5) and parallel only where measurement shows the win.

## 16. Determinism

Dictionaries and Sets iterate in an order stable within a run but
randomized across runs by design (hash seeding) — output that leaves the
process is sorted at the boundary, always. Floating-point results are
IEEE-determined per operation but transcendentals and fused operations
vary across platforms; byte-identical floats across Darwin/Linux are not
promised and tests compare with stated tolerances. Build determinism:
SwiftPM resolution is pinned (Package.resolved, §22) and the toolchain
version is part of the build record, since concurrency diagnostics and
even some stdlib behaviors move between releases. Set/dict-dependent
failures that "only happen sometimes" are determinism violations, not
flaky tests.

## 17. Security

Memory safety removes whole vulnerability classes; the remaining surface
is the usual one in Swift spelling. Untrusted input decodes through
validating Codable layers with §5 caps (never `NSKeyedUnarchiver`/forced
casts on external data). Outside strings are length-checked before
slicing — an untrusted byte offset into a UTF-8 string is both a
correctness and a crash vector; `String.Index` conversions validate
character boundaries. Shell-outs go through argv APIs (§19), never string
interpolation into a command. Secrets never enter logs, error associated
values that get printed, or defaults in source. The unsafe family
(`unsafe`, `withUnsafe*`, `@unchecked`) is the audited-perimeter list:
each use carries its proof comment, a new one is a review event. On
Linux, corelibs gaps mean a Darwin security API may be absent or thinner
— platform claims are verified per platform (§2), not assumed from Xcode
familiarity.

## 18. Filesystem Safety

Paths are `URL`/`FileManager` (or the project's path library), never
string concatenation with `/`. Writes are atomic where a reader can race
them (write-temp-then-rename, or `Data.write(options: .atomic)`).
Downloads and decodes land in a stated directory with §5 size caps before
processing. Symlinked inputs are resolved deliberately — following a
caller-supplied path out of the intended root is the classic
archive/config bug; canonicalize and prefix-check paths the code did not
create. Temporary files come from the platform temp-directory APIs with
unique names and are removed by the code that made them (`defer`, §14).
Permissions are set explicitly on files carrying credentials or keys
(0600), never inherited from a umask hope.

## 19. Processes and Shells

`Foundation.Process` takes an argv array (`arguments`), an explicit
`executableURL`, and a captured termination status the caller checks — a
non-zero exit passed through as success is an error-handling violation
(§7). Pipes drain concurrently with waiting (fill the pipe buffer, block
forever is the canonical deadlock): read output on a task while awaiting
exit. Environment passed to children is constructed, not inherited
wholesale, when the child is influenced by it; absolute paths for
house-invoked tools, no PATH lookups. A child without a timeout is an
unbounded wait (§5): race the process task against a sleep, cancel, and
reap — always reap; zombies are §14 leaks.

## 23. Language-Specific Engineering

- **`some` vs `any`:** opaque types (`some Collection`) keep static
  dispatch and no
  existential box; existentials are for genuinely heterogeneous storage.
  Default `some`; `any` is a measured choice (§15).
- **Retroactive conformance:** conforming a type you don't own to a
  protocol you don't own is a global, unrepealable act — banned outside
  module-local wrappers. Wrap, don't conform.
- **Property wrappers and result builders** are compile-time code
  generation: the generated shape must be understandable from the use
  site (SwiftUI-style DSLs are the sanctioned extreme; a wrapper that
  hides I/O is a finding).
- **`#if` platform lattice:** compiler conditions (`os`, `arch`,
  `canImport`, `swift(>=…)`) are checked per platform in the matrix that
  exists (§24) — an untested branch is untested code however small.
- **FFI and C interop** surfaces (imported C types, `Unsafe*`) are
  concentrated behind a Swift-shaped facade (§17); on Linux there is no
  Objective-C bridge to lean on, which the facade makes invisible to
  callers.

## 26. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| Force-unwrapping "because it can't be nil" | `guard let`, or propagate absence as a typed error |
| `precondition` on untrusted input | Typed throws — data errors are not programmer errors (§4) |
| Bare `throws` on a public API | Typed throws with a named error enum (§7) |
| `@unchecked Sendable` to end a warning | Restructure ownership, copy at the boundary, or an actor |
| A class "because reference semantics feel easier" | A struct, until identity is the actual requirement (§11) |
| Unstructured `Task {}` fire-and-forget | Task groups / `async let`, or a stored, owned, cancellable task |
| Relying on overflow traps as bounds policy | Check-before-arithmetic with typed errors (§5) |
| `default:` on an owned enum's switch | Exhaustive cases; `@unknown default` only for foreign enums |
