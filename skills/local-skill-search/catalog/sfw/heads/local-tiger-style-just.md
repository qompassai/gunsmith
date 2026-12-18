---
name: local-tiger-style-just
description: >
  Write or review justfiles in the Owner's Tiger Style: safety-first standard for the just command runner with explicit contracts, guards, bounded work, and disciplined side effects. Use when writing, regenerating, reviewing, or debugging justfiles and just recipes. Toolchain pairing: just-lsp for LSP, just's own formatter (`just --fmt --unstable`, as Diver invokes it) for formatting; no DAP - a command runner has no debugger. Covers settings discipline (explicit shell, no ambient dotenv), parameters and variables as the input contract, guard assertions with failure messages, dependency and module structure, quoting and injection discipline, destructive-recipe confirmation, working-directory semantics, and half-adversarial test splits. Trigger keywords: just, justfile, recipe, just --fmt, just-lsp, set shell, mod, import, confirm, dry-run. See references/TIGER_STYLE_JUST.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires just (guide target: 1.58) and just-lsp for LSP support. Built for Neovim with the Owner's diver config (lsp/just_ls.lua; formatters/just_fmt.lua runs `just --fmt --unstable --justfile -` over stdin); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: just
    lsp: just
    formatter: just
    dap: not-applicable
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Just

## Purpose

Apply the Owner's Tiger Style standard to justfiles. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_JUST.md](references/TIGER_STYLE_JUST.md);
this file is the operational core. When the two disagree, the full guide
wins. A justfile is a project's command surface: every recipe is a small
public API that runs shell with the user's authority, so contracts,
guards, and quoting are the whole game.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-just/SKILL.md (~1723 est. tokens)
- references/TIGER_STYLE_JUST.md — 47951 bytes
- skill.yaml — 1121 bytes
