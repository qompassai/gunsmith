---
name: local-tiger-style-scala
description: >
  Write or review Scala code in the Owner's Tiger Style: safety-first Scala standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Scala - especially services, data pipelines, and functional-core/imperative-shell designs. Toolchain pairing: Metals for LSP (diagnostics, completions, code actions) and its DAP debug adapter, scalafmt for formatting. Covers contract-first design, effect discipline, total functions, bounded collections and concurrency, and half-adversarial test splits. Trigger keywords: given/using, effect discipline, pattern exhaustivity, Futures, total functions. See references/TIGER_STYLE_SCALA.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires a Scala toolchain (sbt or scala-cli) with Metals for LSP and DAP debugging, plus scalafmt for formatting. Built for Neovim with the Owner's diver config (lsp/metals_ls, formatters/scalafmt, lua/dap/scala); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: scala
    lsp: metals
    formatter: scalafmt
    dap: metals
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Scala

## Purpose

Apply the Owner's Tiger Style standard to Scala 3 code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_SCALA.md](references/TIGER_STYLE_SCALA.md); this file
is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-scala/SKILL.md (~1816 est. tokens)
- references/TIGER_STYLE_SCALA.md — 34838 bytes
- skill.yaml — 956 bytes
