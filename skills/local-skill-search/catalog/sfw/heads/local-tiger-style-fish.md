---
name: local-tiger-style-fish
description: >
  Write or review fish shell code in the Owner's Tiger Style: safety-first fish standard with explicit contracts, bounded work, and disciplined variable scope. Use when writing, regenerating, refactoring, reviewing, or debugging fish - especially kept scripts, functions, and config that must run non-interactively and fail loudly. Toolchain pairing: fish-lsp for LSP, fish_indent for formatting (ships with fish itself), and the native fish --no-execute parse check Diver wires as its fish linter; no DAP is catalogued for fish. Covers contract-first script design, list and scope discipline (local/global/universal), status-based error handling with $status and $pipestatus, quoting and expansion traps, bounded loops and reads, and half-adversarial test splits. Trigger keywords: fish shell, set -l, universal variables, fish_indent, string builtin, command substitution, $status. See references/TIGER_STYLE_FISH.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires fish 4 (reference: 4.9.3) with fish_indent, and fish-lsp for LSP support. Built for Neovim with the Owner's diver config (lsp/fish_ls.lua, formatters/fish_indent.lua, linters/fish.lua); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: fish
    lsp: fish-lsp
    formatter: fish_indent
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Fish

## Purpose

Apply the Owner's Tiger Style standard to fish. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_FISH.md](references/TIGER_STYLE_FISH.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-fish/SKILL.md (~1808 est. tokens)
- references/TIGER_STYLE_FISH.md — 39527 bytes
- skill.yaml — 1152 bytes
