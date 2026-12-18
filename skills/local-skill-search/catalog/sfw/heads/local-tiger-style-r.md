---
name: local-tiger-style-r
description: >
  Write or review R code in the Owner's Tiger Style: safety-first R standard with explicit contracts, bounded vectorised work, and disciplined handling of NA, recycling, and lazy evaluation. Use when writing, regenerating, refactoring, reviewing, or debugging R - especially analysis scripts, data pipelines, and packages. Toolchain pairing: air for LSP and formatting (Posit's air is both the R language server and formatter; Diver's LANG_TODO names air, and Diver catalogues air plus the styler package as formatters), vscDebugger for DAP debugging (attach-only; see the guide for the honest limits), no linter is catalogued for R in Diver. Covers contract-first function design with explicit shape checks, NA/NaN/NULL absence discipline, recycling and drop traps, vapply over sapply, environment and search-path hygiene, seed discipline, and half-adversarial test splits. Trigger keywords: NA, recycling, vapply, data.frame, stopifnot, Rscript, air format, lazy evaluation. See references/TIGER_STYLE_R.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires R (4.6.1 on primo at census) and air (0.8.0 on primo) for the format gate. The vscDebugger R package and styler package are catalogued in Diver but were not installed on primo at census, so DAP and the styler formatter are recorded as unavailable there until installed. Built for Neovim with the Owner's diver config (formatters/air, dap/r); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: r
    lsp: air
    formatter: air
    dap: vscDebugger
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-r/SKILL.md (~1940 est. tokens)
- references/TIGER_STYLE_R.md — 46091 bytes
- skill.yaml — 1238 bytes
