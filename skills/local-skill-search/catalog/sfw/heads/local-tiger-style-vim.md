---
name: local-tiger-style-vim
description: >
  Write or review Vim script in the Owner's Tiger Style: safety-first standard for Vim 9 and legacy dialects with explicit contracts, bounded work, and disciplined side effects. Use when writing, regenerating, refactoring, reviewing, or debugging Vim script - plugins, autoload libraries, commands, mappings, or editor automation - for Vim itself or for files that must also load in Neovim. Toolchain pairing: vim-language-server for LSP (diagnostics, completion), vint for linting; no formatter is catalogued for Vim script in Diver - the editor's own indent files and this guide's layout rules are the format. No DAP is catalogued for Vim script. Covers the Vim9-vs-legacy dialect decision (Neovim does not run Vim9), function! abort discipline, scope prefixes, ==# and is comparison discipline, autoload contracts, and half-adversarial test splits with Vim's assert_* functions. Trigger keywords: Vim script, Vim9, vim9script, autoload, plugin, function!, abort, vint, .vim. See references/TIGER_STYLE_VIM.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Vim 9.2 for the Vim9 dialect (verified: Vim 9.2, patches 1-1178, and vint 0.3.21 on the reference machine, 2026-10-17) and vim-language-server for LSP support where installed. Neovim (0.13 on the reference machine) loads the legacy dialect only. Built for Neovim with the Owner's diver config (lsp/vim_ls, linters/vint with --enable-neovim); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: vim
    lsp: vim-language-server
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Vim

## Purpose

Apply the Owner's Tiger Style standard to Vim script. Priority order,
always: **Safety > Performance > Developer Experience.** The full
guide lives in
[references/TIGER_STYLE_VIM.md](references/TIGER_STYLE_VIM.md); this
file is the operational core. When the two disagree, the full guide
wins. Vim script configures and extends the editor its user is
sitting in, so a script's failure is never remote: contracts and
bounds are what stand between a helper and a broken editing session.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-vim/SKILL.md (~1852 est. tokens)
- references/TIGER_STYLE_VIM.md — 43932 bytes
- skill.yaml — 1246 bytes
