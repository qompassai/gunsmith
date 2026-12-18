---
name: local-tiger-style-cpp
description: >
  Write or review C++ code in the Owner's Tiger Style: safety-first C++ standard with explicit contracts, assertions, bounded work, and disciplined RAII ownership. Use when writing, regenerating, refactoring, reviewing, or debugging C++ - especially C++23 with std::expected, services, and performance-sensitive libraries. Toolchain pairing: clangd for LSP (diagnostics, completions, code actions), clang-format for formatting, clang-tidy for static analysis (cppcoreguidelines-*, bugprone-*, cert-*, clang-analyzer-* checks, including the Clang Static Analyzer checks), lldb-dap for DAP debugging. Covers contract-first design, error handling via std::expected, no exceptions across boundaries, bounded containers, and half-adversarial test splits. Trigger keywords: RAII, move semantics, std::expected, exception safety, templates, data race, C++23. See references/TIGER_STYLE_CPP.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires a C++ toolchain (C++23-capable) with clangd and clang-format for full LSP and formatting support, plus lldb-dap for DAP debugging. Built for Neovim with the Owner's diver config (lsp/clangd_ls, formatters/clang_format, lua/dap/lldb-dap); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    evidence:
        strength: independent
        supporting-families: 1
        maturity: provisional
    language: cpp
    lsp: clangd
    formatter: clang-format
    linter: clang-tidy
    dap: lldb-dap
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style C++

## Purpose

Apply the Owner's Tiger Style standard to C++. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_CPP.md](references/TIGER_STYLE_CPP.md); this file is
the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-cpp/SKILL.md (~1955 est. tokens)
- references/TIGER_STYLE_CPP.md — 36954 bytes
- skill.yaml — 974 bytes
