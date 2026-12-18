---
name: local-tiger-style-swift
description: >
  Write or review Swift code in the Owner's Tiger Style: safety-first standard with
  explicit contracts, bounded work, and disciplined ownership - for Swift 6
  with complete strict concurrency. Use when writing, regenerating,
  refactoring, reviewing, or debugging Swift - especially SwiftPM packages,
  command-line tools, Linux services, and library code that must be correct
  without an Objective-C runtime. Toolchain pairing: sourcekit-lsp for LSP,
  swift-format for formatting, lldb-dap for DAP debugging. Covers
  contract-first design, Optional discipline (no force-unwrap or force-try on
  production paths), typed throws, value semantics vs ARC class ownership,
  actors and Sendable boundaries, bounded async work (task groups with caps,
  cancellation), SwiftPM pinning (Package.resolved), swiftly toolchain
  pinning, and half-adversarial test splits. Trigger keywords: Sendable,
  actor, MainActor, typed throws, force unwrap, Package.swift, swiftly,
  sourcekit-lsp, swift-format, ARC.
license: Apache-2.0
compatibility: >
  Requires a Swift 6.2 toolchain (swift.org / swiftly) with swift-format and sourcekit-lsp. Recorded house state: no Swift toolchain is installed on primo or the sandbox as of 2026-10-17 (probed: paru packages, SDK directories, login-shell commands all absent) - the guide's validation record states this plainly rather than claiming gates it did not run. Built for Neovim with the Owner's diver config (lsp/sourcekit-lsp); usable by any coding agent that can read the guide and invoke the toolchain where one exists.
metadata:
    language: swift
    lsp: sourcekit-lsp
    formatter: swift-format
    dap: lldb-dap
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Swift

## Purpose

Apply the Owner's Tiger Style standard to Swift. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_SWIFT.md](references/TIGER_STYLE_SWIFT.md); this
file is the operational core. When the two disagree, the full guide
wins. Swift's own design already leans this way — value semantics,
exhaustive checking, memory safety by default — and Swift 6 language
mode makes the concurrency contract machine-checked. The rules below
keep the parts the compiler cannot check (bounds, policy, intent) up
to the same standard as the parts it can.

## Workflow

1. Pin the toolchain first: Swift version (house target: 6.2),
   language mode (`.swiftLanguageMode(.v6)` in Package.swift), and
   package dependencies (Package.resolved committed). swiftly is the
   toolchain manager where one is needed.
2. Design value-first: structs and enums with named cases carry the
   domain; classes appear only where identity or ARC-managed shared
   lifetime is the point, and say so in a comment.
3. State contracts in the signature: Optional means absent (not
   "maybe invalid"), typed throws names the error type, `Sendable`
   conformance is deliberate at every concurrency boundary.
4. Bound everything the types cannot: collection counts, byte
   buffers, retry and task fan-out, decode depth. Swift traps on
   integer overflow — a crash is a boundary alarm, not a bound;
   check before the arithmetic.
5. Gate on the real toolchain where one exists: `swift build`,
   `swift test` (Swift Testing and/or XCTest), swift-format check,
   zero warnings under complete strict concurrency. Where no
   toolchain exists, say so — never report an unrun gate as passed.

## Operating Rules

- **Contracts first.** Every public function answers: preconditions,
  the exact error type thrown (typed throws in Swift 6), and what a
  nil Optional means if one is returned.
- **Optional discipline.** No force-unwrap (`!`), force-try (`try!`),
  or implicitly unwrapped optionals on production paths. Absence is
  handled (`guard let`, `if let`, `??` with a named default) or
  propagated as a typed error. A force-unwrap in a test is a smell;
  in library code it is a finding.
- **Errors are typed and total.** `throws(MyError)` over bare
  `throws` for public APIs; every `catch` either handles, converts
  with context, or rethrows — never prints-and-continues past a
  failure the caller needed to know about. `Result` is for stored or
  async-delivered outcomes, not for avoiding throws in sync code.
- **Value semantics by default; ownership explicit.** Prefer struct/
  enum; a class carries a comment naming its identity/lifetime
  reason. Retain cycles are broken with `weak`/`unowned` chosen by
  lifetime proof, not habit, and closures capture deliberately
  (`[weak self]` where the owner outlives the closure).
- **Concurrency is checked, use the checking.** Actors own mutable
  shared state; `@MainActor` is for UI/main-isolated domains, not a
  global default outside app targets; non-`Sendable` values do not
  cross isolation boundaries — restructure or copy, never silence
  with `@unchecked Sendable` without a proof comment. Structured
  concurrency (task groups, `async let`) over unstructured `Task {}`
  wherever the work has a parent; cancellation is cooperative and
  checked at loop heads in long work.
- **Bound everything.** Named maxima with units for inputs, buffers,
  task-group fan-out, retry counts, and decode sizes, validated at
  the boundary before work starts (§5 of the guide). Subscripts are
  bounds claims — index arithmetic is proven or guarded.
- **Names:** Swift API Design Guidelines — clarity at the point of
  use, fluent phrases for methods, nouns for values, `is`/`has` for
  Bools, factory methods `make…`, units in names (`timeoutSeconds`).
  Types and protocols `UpperCamelCase`, everything else
  `lowerCamelCase`.
- **Formatting:** swift-format (Apple's; ships with the toolchain)
  with the project's `.swift-format` — its defaults are 2-space
  indentation and 100 columns. One formatter per project: Diver
  catalogues SwiftFormat too; mixing both is a finding.
- **Dependencies:** SwiftPM only for house packages; versions pinned
  in Package.resolved and committed; a new dependency is reviewed
  like vendored code, including its concurrency annotations.
- **Testing:** Swift Testing (`@Test`, `#expect`) for new suites;
  half validation, half adversarial (overflow inputs, empty and
  maximal collections, cancellation mid-flight, duplicate delivery).

## Output Contract

Swift you produce for the Owner must: target Swift 6 language mode, carry
typed error surfaces and no force-unwrap/force-try on production
paths, keep mutable shared state inside actors or proven-Sendable
values, validate bounds at boundaries with named limits, be
swift-format clean, and pass `swift build` with zero warnings plus
the test suite — run on a real toolchain and reported as run, or
explicitly reported as not run where no toolchain exists.

## Review Checklist

- [ ] Language mode v6 set; Package.resolved committed; toolchain pinned.
- [ ] No `!` force-unwrap, `try!`, or IUO outside test scaffolding.
- [ ] Public errors typed (`throws(E)`); no swallowed catches.
- [ ] Classes justified by identity/lifetime; captures deliberate; cycles broken deliberately.
- [ ] Mutable shared state actor-isolated; `@unchecked Sendable` absent or proof-commented.
- [ ] Fan-out, retries, buffers, and decode depth bounded by named constants.
- [ ] Integer arithmetic checked before it can overflow (Swift traps — that is not a policy).
- [ ] API names read fluently at the call site per the Design Guidelines.
- [ ] One formatter (swift-format); zero build warnings under strict concurrency.
- [ ] Tests: half validation, half adversarial; gate results reported only as actually run.
