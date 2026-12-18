---
name: local-tiger-style-r
description: >
  Write or review R code in the Owner's Tiger Style: safety-first R standard with explicit contracts, bounded vectorised work, and disciplined handling of NA, recycling, and lazy evaluation. Use when writing, regenerating, refactoring, reviewing, or debugging R - especially analysis scripts, data pipelines, and packages. Toolchain pairing: air for LSP and formatting (Posit's air is both the R language server and formatter; Diver's LANG_TODO names air, and Diver catalogues air plus the styler package as formatters), vscDebugger for DAP debugging (attach-only), no linter is catalogued for R in Diver. Covers contract-first function design with explicit shape checks, NA/NaN/NULL absence discipline, recycling and drop traps, vapply over sapply, environment and search-path hygiene, seed discipline, and half-adversarial test splits. Trigger keywords: NA, recycling, vapply, data.frame, stopifnot, Rscript, air format, lazy evaluation. See references/TIGER_STYLE_R.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires R (4.6.1 on primo at census) and air (0.8.0 on primo) for the format gate. The vscDebugger R package and styler package are catalogued in Diver but were not installed on primo at census, so DAP and the styler formatter are recorded as unavailable there until installed. Built for Neovim with the Owner's diver config (formatters/air, dap/r); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: r
    lsp: air
    formatter: air
    dap: vscDebugger
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style R

## Purpose

Apply the Owner's Tiger Style standard to R code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_R.md](references/TIGER_STYLE_R.md); this file is
the operational core. When the two disagree, the full guide wins. R will
happily recycle a short vector, propagate an NA through a pipeline, and
return a differently-typed result from `sapply` on a bad day — quietly.
The Tiger Style answer is contracts at function boundaries, shape checks
before computation, and tests that include the inputs R forgives most.

## Workflow

1. Declare the runtime up front: R version (4.6.1 at census), whether
   the code is a script (run by `Rscript`) or a package (checked by
   `R CMD check`), and the packages it depends on with versions.
   Session-dependent state (`options()`, attached packages, the working
   directory) is never part of a function's hidden contract.
2. Lay the file out top-to-bottom: purpose comment, constants,
   validation helpers, leaf functions, orchestration, and — for
   scripts — a `main()`-style entry guarded so sourcing the file only
   defines functions.
3. Validate external input with explicit checks that `stop()` with a
   precise message; use `stopifnot` only for programmer invariants,
   and remember warnings in R are not errors unless the caller made
   them so — the boundary does not rely on them.
4. Bound everything with named constants in the language's own units:
   vector lengths, row counts, file bytes, retry counts, connection
   counts. A pipeline stage that cannot state its maximum input cannot
   be reviewed.
5. Review against the checklist below before calling the code done,
   and run the gates: `Rscript` parse, the reference checks, and
   `air format --check`.

## Operating Rules

- **Contracts first.** Every function answers: permitted input types
  and shapes, what NA/NaN/Inf mean inside it, max length, what it
  returns (type and shape, exactly), and failure behavior. R's dynamic
  typing makes the written contract the only one there is.
- **Absence discipline:** `NULL`, `NA`, `NaN`, and length-0 are four
  different states; handle each deliberately. Test with `is.null()`,
  `is.na()`, `length() == 0L` — never with truthiness on vectors.
- **Recycling is a bug until proven a feature.** Binary operations on
  vectors of different lengths recycle silently unless the longer is
  not a multiple. Validate equal lengths before arithmetic, or use the
  one deliberate scalar-extension case and say so.
- **Shape discipline:** `vapply` with an explicit `FUN.VALUE`, never
  bare `sapply` in production paths; `[` on data frames gets
  `drop = FALSE` where a one-column result would collapse to a vector;
  generate sequences with `seq_len`/`seq_along`, never `1:length(x)`
  (which counts down from 1 on empty input).
- **Names:** `snake_case` for functions and variables (dots in names
  are legacy S3 syntax sugar — avoid minting new ones), units in names
  (`timeout_ms`, `size_bytes`), and `UPPER_SNAKE_CASE` for constants,
  matching the rest of the Tiger Style family even where community R
  style would not distinguish them.
- **Errors:** `stop()` with a message that names the violated contract
  and the offending property (never the secret value). Catch with
  `tryCatch` only what the layer can interpret; `suppressWarnings` and
  blanket `try()` are findings, not tools.
- **Resources:** one owner per connection, device, and file handle;
  register cleanup with `on.exit()` at acquisition, close in the owner,
  and never rely on garbage collection timing for correctness.
- **Search path hygiene:** production code calls `pkg::fun`, not bare
  names that depend on `library()` attach order. Scripts attach once,
  at the top, and say why; masking is reported, not discovered later.
- **Determinism:** set the seed in the caller, once, and pass it down;
  sort character data with a stated method/locale where output is
  persisted (`sort(..., method = "radix")` for byte-stable order);
  record `sessionInfo()` facts in test output where they matter.
- **Security:** never `eval(parse(text = ...))` on external text,
  never `source()` an unreviewed file, never `readRDS()` untrusted
  bytes (§18 of the guide), and quote shell arguments with `shQuote`
  or avoid the shell entirely with `system2`.
- **Formatting:** air is the formatter (`air format`, configured by
  `air.toml`); two-space indentation, its line width (80 by default).
  One formatter — a project that also runs styler picks one per tree.
- **Comments explain why**, doc comments (roxygen2 `#')` on exported
  functions in packages) carry the public contract: types, shapes,
  units, NA policy, and side effects.

## Output Contract

R you produce for the Owner must: parse under `Rscript`, carry an explicit
contract per public function, validate types/shapes/lengths before
computation, handle NULL/NA/NaN/empty as distinct states, bound every
input with named constants, avoid `sapply` and `1:length(x)`, close
every resource via its owner with `on.exit` cleanup, be `air format`
clean, and pass the review checklist.

## Review Checklist

- [ ] Runtime and package versions declared; script vs package stated.
- [ ] External input validated by explicit `stop()` paths; invariants in
      `stopifnot` only.
- [ ] NULL vs NA vs NaN vs empty handled as distinct, tested states.
- [ ] Lengths checked before vector arithmetic; recycling deliberate or absent.
- [ ] `vapply` with `FUN.VALUE`; `drop = FALSE` where collapse is a trap;
      `seq_len`/`seq_along` for sequences.
- [ ] All lengths, rows, bytes, and retries bounded by named constants.
- [ ] Connections/devices have one owner; `on.exit` cleanup registered.
- [ ] `pkg::fun` in production paths; seed set once by the caller.
- [ ] No `eval(parse())`, no untrusted `readRDS`/`source`, shell args quoted.
- [ ] `air format --check` clean; checks run green under `Rscript`,
      including with warnings promoted (`options(warn = 2)` in tests).
