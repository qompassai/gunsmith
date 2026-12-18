---
name: local-tiger-style-csharp
description: >
  Write or review C# code in the Owner's Tiger Style: safety-first C# standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging C# - especially engine-facing libraries and gameplay code (Unity/Godot export targets) and plain .NET tools and services. Toolchain pairing: the Roslyn language server (Microsoft.CodeAnalysis.LanguageServer) for LSP (diagnostics, completions, code actions), CSharpier for formatting, netcoredbg for DAP debugging. Covers contract-first design, nullable-reference-type discipline, bounded async work, exception policy, and half-adversarial test splits. Trigger keywords: nullable, async, ConfigureAwait, IDisposable, LINQ, record, pattern matching, Span. See references/TIGER_STYLE_CSHARP.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires the .NET 10 SDK (LTS) with the Roslyn language server (Microsoft.CodeAnalysis.LanguageServer), CSharpier pinned as a dotnet tool, and netcoredbg for full LSP, formatting, and DAP support. Built for Neovim with the Owner's diver config (lsp/roslyn_ls, formatters/csharpier, lua/dap/csharp); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    evidence:
        strength: independent
        supporting-families: 2
        maturity: corroborated
    language: csharp
    lsp: roslyn_ls
    formatter: csharpier
    dap: netcoredbg
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style C#

## Purpose

Apply the Owner's Tiger Style standard to C# code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_CSHARP.md](references/TIGER_STYLE_CSHARP.md); this
file is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the target framework, language version, and SDK up front:
   `net10.0` / C# 14 for plain .NET, an explicit `LangVersion` pin (never
   `latest` in shipped code), and a `global.json` SDK pin. Engine projects
   (Unity, Godot) take their ceiling from the engine's compiler — pin to
   what the engine accepts and say so in the project file.
2. Put shared build policy in `Directory.Build.props`, not per-project
   folklore: `<Nullable>enable</Nullable>`, `TreatWarningsAsErrors` in CI,
   `AnalysisLevel` at the current recommended level, code style enforced
   in build. A warning is a failed contract, not decoration.
3. Lay the file out top-to-bottom: usings, one file-scoped namespace, one
   primary type per file named after the file, constants and fields,
   constructors, public API, private helpers. Keep engine-generated files
   out of the style gate entirely; never hand-edit them.
4. Validate external input by throwing a precise exception
   (`ArgumentNullException.ThrowIfNull` and its siblings, or a domain
   exception); assert only programmer invariants with `Debug.Assert` —
   it is compiled out of Release, so rejection must never live there.
5. Bound everything with named constants: item counts, byte sizes,
   queue depths, retries, timeouts. Review against the checklist below
   before calling the code done.

## Operating Rules

- **Contracts first.** Every public member answers: permitted inputs
  (including whether null is a designed state), rejected inputs, max
  work, what state changes, who owns each resource, failure behavior.
  Nullable reference types are contract law: `string` means never null,
  `string?` means null is designed for; the compiler's flow analysis is
  evidence, not a runtime boundary.
- **Errors:** exceptions for contract violations; the `TryX(out ...)`
  pattern for expected failures on hot or parsing paths. Catch only what
  the layer can interpret; never an empty catch; never catch bare
  `Exception` outside a top-level boundary that logs and translates.
  `OperationCanceledException` is control flow — let it propagate.
- **Bound everything.** No unbounded LINQ materialization, task fan-out,
  or retry. A LINQ query is deferred work: materialize once, at a named
  point, with `ToArray`/`ToList` under a count bound. Retries need an
  idempotent operation, a shared deadline, and bounded backoff.
- **Async:** async all the way — never `.Result`, `.Wait()`, or
  `.GetAwaiter().GetResult()` outside a documented entry-point shim.
  Libraries apply `ConfigureAwait(false)`; application and engine code
  that must resume on its context says so deliberately. A
  `CancellationToken` flows through every async API and is honored.
- **Control flow:** guard clauses and early returns; switch expressions
  for shape dispatch, with a throwing discard arm when the switched value
  crosses a trust boundary. Pattern matching over if-chains for type and
  property shapes.
- **Absence discipline:** null, empty, and missing are three different
  states — pick one per contract and name it. Never use the
  null-forgiving `!` to silence a warning you have not proven; each
  surviving `!` carries a comment naming the proof.
- **Names:** framework conventions are the baseline — `PascalCase` for
  types, methods, properties, and constants; `camelCase` for locals and
  parameters; `_camelCase` for private instance fields; `I` prefix for
  interfaces; `Async` suffix for public async methods. Units in names
  (`PayloadSizeBytes`) or in types (`TimeSpan`, never a bare `int`
  timeout).
- **Formatting:** 4-space indent, 100 columns, one formatter —
  CSharpier, pinned in `.config/dotnet-tools.json`, print width set
  explicitly in `.csharpierrc.json`. `dotnet format` verifies style in
  CI; it never reformats whitespace here. Two formatters in sequence is
  a process bug.
- **Functions:** ordinary methods stay near or below 70 lines. No
  boolean flag parameters that switch behavior — split the method.
  Separate decoding, validation, computation, and I/O; return a stable
  shape for similar errors.
- **Resources:** `IDisposable` is disposed by its creator via `using`;
  `IAsyncDisposable` via `await using`. Ownership transfer is stated in
  the documentation. One long-lived `HttpClient` (or the factory), never
  one per call. Engine objects are not `IDisposable` — the engine's
  destroy discipline stays separate from .NET disposal.
- **Security:** never `BinaryFormatter` or string-interpolated SQL.
  Parameterized commands, `ProcessStartInfo.ArgumentList` (no shell
  strings), regex timeouts on untrusted input, canonicalized paths with
  a real containment check. Deserialization, reflection, and engine
  callbacks can all lie to nullable analysis — validate at the boundary.
- **Concurrency:** shared mutable state has one owner and one stated
  lock discipline, or is confined to one thread. `Task.Run` is only for
  measured CPU-bound offload, named as such. Mutable statics are hidden
  globals: guilty until proven innocent.
- **Determinism:** sort before serializing persisted output; machine
  strings compare with `StringComparison.Ordinal`; human text names its
  `CultureInfo` — ambient culture is a bug source. Inject clocks
  (`TimeProvider`) and randomness; `RandomNumberGenerator` for tokens.
- **Comments explain why**, not what. XML doc comments on public APIs
  carry the contract: units, nullability meaning, exceptions thrown,
  thread safety, disposal ownership.

## Output Contract

C# you produce for the Owner must: build warning-free under the house policy
(nullable enabled, warnings as errors in CI), state its TFM and
`LangVersion` pins, throw precise exceptions on expected boundary
failures, assert only internal invariants, bound all input, loops,
retries, queues, and materializations with named constants, dispose
every resource it creates on every path, keep async work async all the
way with cancellation honored, stay within 100 columns and ~70 lines per
method, and pass the review checklist.

## Review Checklist

- [ ] TFM, `LangVersion`, and SDK pins explicit; nullable context on.
- [ ] External input rejected by explicit throw; invariants asserted
      (and rejection survives Release, where `Debug.Assert` is gone).
- [ ] All sizes, loops, retries, queues, and LINQ materializations
      bounded by named constants.
- [ ] Null vs empty vs missing deliberate; no unproven `!`.
- [ ] Async all the way; no `.Result`/`.Wait()`; cancellation tokens
      flow and are honored; library awaits use `ConfigureAwait(false)`.
- [ ] Every `IDisposable` has one owner and a disposal path on success,
      failure, and cancellation.
- [ ] No `BinaryFormatter`, no interpolated SQL, no shell-string
      process launches; paths canonicalized and contained.
- [ ] Names follow framework conventions with units; one formatter
      (CSharpier) and its check passes.
- [ ] Methods ≤ ~70 lines, lines ≤ 100 cols, public API documented.
