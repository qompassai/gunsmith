---
name: local-tiger-style-julia
description: >
  Write or review Julia code in the Owner's Tiger Style: safety-first Julia standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Julia - especially numerical code, data pipelines, and packages. Toolchain pairing: LanguageServer.jl for LSP (launched through the julia binary in Diver's config), JuliaFormatter.jl's jlfmt for formatting, no DAP adapter catalogued (DebugAdapter.jl is an opt-in candidate only). Covers contract-first design, type stability as the performance contract, multiple-dispatch discipline (no type piracy), nothing/missing/NaN three-way absence, bounds-checked indexing with axes, bounded tasks and channels, Project/Manifest and [compat] discipline, and half-adversarial test splits. Trigger keywords: Julia, type stability, multiple dispatch, @assert, @inbounds, missing, JuliaFormatter, LanguageServer, Pkg, compat. See references/TIGER_STYLE_JULIA.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Julia (guide target: 1.13; LTS 1.10 is the compatibility floor) with LanguageServer.jl available to the editor and jlfmt (JuliaFormatter.jl's CLI) for formatting. Built for Neovim with the Owner's diver config (lsp/julia_ls.lua; formatters/julia_formatter.lua); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: julia
    lsp: julia
    formatter: jlfmt
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Julia

## Purpose

Apply the Owner's Tiger Style standard to Julia code. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_JULIA.md](references/TIGER_STYLE_JULIA.md);
this file is the operational core. When the two disagree, the full guide
wins. Julia's contract is unusual: the same code is the prototype and
the production path, so the discipline that keeps it fast (type
stability) is the discipline that keeps it correct.

## Workflow

1. Declare the runtime up front: Julia version (1.13 current; 1.10 LTS
   is the floor a package's `[compat]` may claim), the project
   environment (`Project.toml` is mandatory — no code runs against the
   shared default environment in shipped work), and whether the code
   is a package, an application/script, or a notebook export.
2. Lay the code out top-to-bottom: module declaration, constants,
   types, constructors, public functions, private helpers, and an
   explicit entry point for scripts (`main()` called at the bottom;
   top-level executable statements in a package are a finding).
3. Validate external input by throwing a precise exception type
   (`ArgumentError`, or a domain exception); `@assert` states
   programmer invariants only. Julia's `@assert` is never stripped —
   which is a reason to use it for invariants, not a licence to use it
   for input rejection.
4. Bound everything with named constants: input bytes, element counts,
   iteration counts, task counts, channel sizes, output sizes.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every function answers: permitted inputs (with
  types), rejected inputs, max work, what state changes, who owns each
  resource, failure behaviour. Type annotations on arguments are the
  contract's first line — broad `Any`/`AbstractArray` parameters at a
  boundary are narrowed deliberately inside.
- **Type stability is correctness infrastructure.** A function whose
  return type the compiler cannot infer is a defect in library code:
  no type-changing branches on values, no abstractly-typed struct
  fields, no untyped containers of mixed element types on hot paths.
  `@code_warntype` (and `@inferred` in tests) is the gate.
- **Dispatch discipline:** extend your own functions on your own types
  freely; extending someone else's function on someone else's type
  (type piracy) is forbidden in shipped packages. Methods are added
  for the types the function owns or the function is the project's.
- **Errors:** throw specific types with messages that name the bound
  or the contract; catch narrowly (`catch` with a type filter) at the
  layer that can interpret the failure. Never `catch` and return a
  sentinel; never let a `try` swallow an interrupt.
- **Absence is three-way:** `nothing` (no value), `missing` (a value
  that is unknown — it propagates through arithmetic), and `NaN` (a
  numeric result) are distinct states with distinct handling. A
  function documents which it accepts and which it returns;
  `coalesce`/`ismissing` checks are explicit, never truthiness —
  Julia has no truthiness coercion for these, and code must not fake
  one with `==` shortcuts.
- **Bounds and indexing:** loops run over `axes(x)`, `eachindex`, or a
  `pairs` iterator — never `1:length(x)` (wrong for offset arrays,
  the classic). `@inbounds` appears only where a proof or a checked
  precondition makes the access safe, and the proof is in the comment.
  Strings are UTF-8 and indexed by bytes: iterate with `eachindex(s)`
  / `nextind`, never `s[i+1]` arithmetic on character positions.
- **Names:** `snake_case` functions/variables, `PascalCase` types,
  `UPPER_SNAKE_CASE` constants, units in names (`timeout_s`,
  `size_bytes`). Mutating functions end in `!` — and only mutating
  functions do; the `!` is a contract, not decoration.
- **Formatting:** one formatter — JuliaFormatter via `jlfmt` (Diver's
  pairing), configured by the project's `.JuliaFormatter.toml`. No
  hand-formatting against it.
- **Resources:** files, sockets, and tasks have one owner; `open(...) do`
  blocks and `try/finally` close deterministically; `Channel`s are
  bounded and their producer's failure is propagated, not stranded.
- **Concurrency:** tasks and threads are bounded (no unbounded
  `@spawn` fan-out); shared mutable state is locked or confined;
  `@threads` loops touch disjoint indices or use per-thread
  accumulation. Randomness takes an explicit RNG argument; library
  code never touches the global RNG.
- **Determinism:** sorted output where the consumer diffs it;
  dictionary iteration order (insertion order in Julia — a language
  guarantee) may be relied on only where stated; seeds are parameters,
  not constants buried in code.

## Output Contract

Julia you produce for the Owner must: run in a named project environment,
carry argument types on public functions, be type-stable on its hot
paths (`@inferred` clean), validate external input with explicit
throws, bound all input/loops/tasks/channels with named constants,
respect the `!` naming contract and the no-piracy rule, and pass the
review checklist.

## Review Checklist

- [ ] Julia version + `[compat]` floor declared; project environment committed (Project/Manifest policy stated).
- [ ] External input rejected by explicit throw; `@assert` only for invariants.
- [ ] Public functions type-annotated; hot paths `@code_warntype`/`@inferred` clean.
- [ ] No type piracy; dispatch extensions own their types or their function.
- [ ] `nothing` vs `missing` vs `NaN` handled as the documented states.
- [ ] Indexing via `axes`/`eachindex`; `@inbounds` only with a stated proof.
- [ ] All input sizes, loops, tasks, channels bounded by named constants.
- [ ] Mutating functions end in `!`; pure functions do not mutate hidden state.
- [ ] Resources closed deterministically; channel producers propagate failure.
- [ ] Randomness takes an explicit RNG; no global-RNG use in library code.
