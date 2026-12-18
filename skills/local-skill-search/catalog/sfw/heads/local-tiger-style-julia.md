---
name: local-tiger-style-julia
description: >
  Write or review Julia code in the Owner's Tiger Style: safety-first Julia standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Julia - especially numerical code, data pipelines, and packages. Toolchain pairing: LanguageServer.jl for LSP (launched through the julia binary in Diver's config), JuliaFormatter.jl's jlfmt for formatting, no DAP adapter catalogued (DebugAdapter.jl is an opt-in candidate only). Covers contract-first design, type stability as the performance contract, multiple-dispatch discipline (no type piracy), nothing/missing/NaN three-way absence, bounds-checked indexing with axes, bounded tasks and channels, Project/Manifest and [compat] discipline, and half-adversarial test splits. Trigger keywords: Julia, type stability, multiple dispatch, @assert, @inbounds, missing, JuliaFormatter, LanguageServer, Pkg, compat. See references/TIGER_STYLE_JULIA.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Julia (guide target: 1.13; LTS 1.10 is the compatibility floor) with LanguageServer.jl available to the editor and jlfmt (JuliaFormatter.jl's CLI) for formatting. Built for Neovim with the Owner's diver config (lsp/julia_ls.lua; formatters/julia_formatter.lua); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: julia
    lsp: julia
    formatter: jlfmt
    dap: not-configured
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-julia/SKILL.md (~1911 est. tokens)
- references/TIGER_STYLE_JULIA.md — 50450 bytes
- skill.yaml — 1218 bytes
