---
name: local-tiger-style-c
description: >
  Write or review C code in the Owner's Tiger Style: safety-first C standard with explicit contracts, assertions, bounded work, and disciplined manual memory ownership. Applies whenever C code is written, regenerated, refactored, reviewed, or debugged - from systems libraries and POSIX/Linux adapters to embedded targets. Toolchain pairing: clangd for LSP (diagnostics, completions, code actions), clang-format for formatting, clang-tidy for static analysis (bugprone-*, cert-*, clang-analyzer-*, concurrency-* checks, including the Clang Static Analyzer checks), lldb-dap for DAP debugging. Covers contract-first design, error-code discipline, no hidden allocation, bounded loops and buffers, and half-adversarial test splits. Hardens against buffer overflows, use-after-free, and integer overflow. See references/TIGER_STYLE_C.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires a C toolchain with clangd and clang-format for full LSP and formatting support, plus lldb-dap for DAP debugging. Built for Neovim with the Owner's diver config (lsp/clangd_ls, formatters/clang_format, lua/dap/lldb-dap); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: c
    lsp: clangd
    formatter: clang-format
    linter: clang-tidy
    dap: lldb-dap
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style C

## Purpose

Apply the Owner's Tiger Style standard to C code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_C.md](references/TIGER_STYLE_C.md); this file is
the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-c/SKILL.md (~2212 est. tokens)
- references/TIGER_STYLE_C.md — 34913 bytes
- skill.yaml — 923 bytes
