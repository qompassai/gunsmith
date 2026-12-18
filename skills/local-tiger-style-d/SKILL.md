---
name: local-tiger-style-d
description: "DRAFT — Write or review D code in the Owner's Tiger Style: safety-first D standard with explicit contracts, @safe discipline, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, or reviewing D — especially dub/LDC projects and editor tooling code. See references/TIGER_STYLE_D.md for the full guide. DRAFT status: census facts verified 2026-10-26 (see the guide's toolchain section); the skill graduates when the primo per-file gates and a first full project pass land."
license: Apache-2.0
compatibility: >
  Requires the D toolchain with LDC (ldc2) as the estate reference compiler and dub for builds; serve-d (LSP), dfmt (formatting), D-Scanner (linting), and lldb-dap (DAP) where installed - a missing tool is reported, never silently skipped (see the guide). DRAFT status as stated in the description.
metadata:
    language: d
    lsp: serve-d
    formatter: dfmt
    dap: lldb-dap
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style D (DRAFT)

## Purpose

Apply the Owner's Tiger Style standard to D code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_D.md](references/TIGER_STYLE_D.md); this file
is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Pin the compiler in the project's own files (dub.json
   `versions`/toolchain notes + the build docs), not only in editor
   config. The estate reference toolchain is LDC (ldc2) — record the
   exact version when terminal, editor, and CI disagree.
2. Lay the module out top-to-bottom: module doc/purpose, public
   contract (types, constructors, key functions), then private
   machinery. Imports grouped and alphabetical.
3. Validate external input with ordinary control flow returning a
   typed result or throwing a dedicated exception at the boundary;
   assert facts a correct implementation already established
   (`assert` for invariants, `in`/`out`/`invariant` contracts where
   they state the contract better than a comment).
4. Bound everything with named constants carrying units: input
   bytes, iterations, retries, memory, output, deadlines.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every substantial operation answers: accepted
  and rejected inputs, trust boundary, max work/memory/output/time,
  owner of every allocation/handle/subprocess, failure behavior,
  cleanup obligations (`scope(exit)` / `scope(failure)` are the
  cleanup idiom — use them, don't hand-roll try/finally chains).
- **@safe discipline.** Default to `@safe`. `@trusted` is a small,
  audited wrapper around a named unsafe operation, never a scope-wide
  blanket (D-Scanner checks this; so does review). `@system` stays at
  FFI and pointer boundaries, behind a `@trusted` face. Mark
  `pure` and `nothrow` where the contract honestly allows; treat a
  function that cannot be `pure` because of one logging call as a
  design smell, not a fact of life.
- **Memory.** Slices are bounds-checked in `@safe` code — keep the
  checks. `-boundscheck=off` belongs only in a named, measured hot
  path with a gate proving the bounds by construction. Prefer
  stack/`scope` buffers and `std.experimental.allocator` discipline
  over GC reliance in bounded paths; where the GC is used, say so —
  hidden allocation is a contract violation. Structs with RAII
  destructors own resources; `RefCounted`/`Scoped` over hand-counted
  references.
- **const/immutable.** `immutable` for shared constants and data
  crossing threads; `const` on parameters that are read-only views.
  Never cast away `const`/`immutable` outside a named `@trusted`
  wrapper that documents why the underlying data is in fact mutable
  and uniquely owned.
- **Ranges.** Advertise the weakest range contract actually honored
  (input < forward < bidirectional < random-access) and static-assert
  it at API boundaries (`isInputRange` etc.). Algorithms state their
  required range kind in the template constraint, not in prose.
  Lazy ranges over eager copies; materialize once, at the owner.
- **Errors vs assertions.** Invalid input/config/protocol data →
  dedicated exception types at the boundary (`std.exception.enforce`
  or a project `Result`-style return where the caller must branch on
  failure as data). Corrupt internal relationship → `assert`.
  Asserts compile out under `-release`: never put required validation
  or required mutation inside an assert. `Throwable` is never caught
  bare; catch the narrowest exception type that owns recovery.
- **Bound everything.** No unbounded loops, retries, template
  recursion, or mixin expansion. Name limits with units
  (`input_bytes_max`, `retry_count`, `deadline_ms`). Template and
  CTFE work is compile-time budget: state it, and prefer `static if`
  ladders with a failing `else static assert` over silent fallbacks.
- **Dub discipline.** Dependencies pinned in `dub.selections.json`
  and committed; no floating version ranges in kept projects.
  `dub.json` fields alphabetical where the format allows. Build
  types are contracts: `debug` (asserts + bounds checks on),
  `release` (measured flags named in the file, not in shell
  history). Tests are built-in `unittest` blocks run by `dub test`;
  DUnit is acceptable for large suites but never required for a
  gate to count.
- **Toolchain pairing.** serve-d for LSP (diagnostics, completions,
  code actions), dfmt for formatting (the mechanical authority —
  stdin/stdout funnel, no style knobs in editor config), D-Scanner
  (`dscanner -S`) for linting, DCD as serve-d's completion engine,
  lldb-dap for DAP debugging of `ldc2 -g` binaries (no D-specific
  debug adapter exists; see the guide). A missing tool returns an
  unavailable result, never a fabricated pass.
- **Names carry domain meaning and units:** `camelCase` for
  functions/variables, `PascalCase` for types, template parameters
  single-purpose and named for the concept they constrain. No `tmp2`,
  `data2`, `stuff`.
- **Determinism:** sort associative-array keys before serializing;
  never depend on AA iteration order; make float-tolerance decisions
  explicit with units and a reason.
- **Comments explain why**, not what. DDoc (`///`, `/** */`) on
  public items states contract, bounds, and failure behavior.

## Output Contract

D you produce for the Owner must: compile under the pinned LDC with
warnings as errors for project code, carry DDoc on public items
stating contract and bounds, keep `@safe` the default with every
`@trusted` wrapper named and narrow, validate at boundaries with
typed failures, assert internal invariants, bound all
work/retries/memory, be dfmt-clean, D-Scanner-clean (or carry a
named, dated suppression in dscanner.ini), and pass the review
checklist.

## Review Checklist

- [ ] External input validated before allocation, indexing, and mutation.
- [ ] `@safe` is the default; every `@trusted` is narrow, named, and justified.
- [ ] No `const`/`immutable` cast-away outside an audited wrapper.
- [ ] Work, memory, output, retries, CTFE, and time have explicit budgets.
- [ ] Errors preserve failure and cause; asserts enforce established invariants only.
- [ ] Every resource (allocation, handle, subprocess) has one owner and a `scope` cleanup path.
- [ ] Range contracts are the weakest honestly honored and static-asserted at boundaries.
- [ ] Bounds checks intact except in named, measured, gate-proven hot paths.
- [ ] Dependencies pinned in dub.selections.json; build-type flags live in dub.json, not shell history.
- [ ] Half the tests are adversarial: malformed input, boundary sizes, hostile ranges, failing I/O.
- [ ] Toolchain and gate results recorded with versions (compiler, serve-d, dfmt, D-Scanner).
