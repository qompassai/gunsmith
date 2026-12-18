---
name: local-tiger-style-nix
description: >
  Write or review Nix expressions in the Owner's Tiger Style: safety-first Nix standard with explicit contracts, assertions, bounded work, and disciplined ownership. Applies whenever Nix expressions are written, regenerated, refactored, reviewed, or debugged - from flake.nix and packages to NixOS and Home Manager modules and dev shells. Toolchain pairing: nil and nixd for LSP (diagnostics, completions), nixfmt for formatting (the RFC 166 official formatter), nix-debug-adapter for DAP debugging. Covers pure evaluation discipline, explicit inputs, pinned sources, and half-adversarial test splits. See references/TIGER_STYLE_NIX.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Nix with nil or nixd for LSP, nixfmt for formatting, and nix-debug-adapter for DAP debugging. Built for Neovim with the Owner's diver config (lsp/nil_ls, lsp/nixd_ls, formatters/nixfmt, lua/dap/nix); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    evidence:
        strength: independent
        supporting-families: 1
        maturity: provisional
    language: nix
    lsp: nil,nixd
    formatter: nixfmt
    dap: nix-debug-adapter
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Nix

## Purpose

Apply the Owner's Tiger Style standard to Nix expressions. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_NIX.md](references/TIGER_STYLE_NIX.md); this file is
the operational core. When the two disagree, the full guide wins.
Rules the Lua template covers but Nix lacks (async callbacks, OS handles)
are omitted rather than invented.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-nix/SKILL.md (~1950 est. tokens)
- references/TIGER_STYLE_NIX.md — 34934 bytes
- skill.yaml — 848 bytes
