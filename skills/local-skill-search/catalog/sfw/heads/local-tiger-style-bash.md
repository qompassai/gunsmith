---
name: local-tiger-style-bash
description: >
  Write or review Bash scripts in the Owner's Tiger Style: safety-first shell standard with explicit contracts, strict mode, bounded work, and disciplined quoting. Use when writing, regenerating, refactoring, reviewing, or debugging shell scripts - especially installers, CI scripts, git hooks, and system automation. Toolchain pairing: bash-language-server for LSP, shfmt for formatting, shellcheck (zero warnings) for linting, bashdb for DAP debugging, bats for testing. Covers contract-first design, strict-mode discipline, quoting rules, temp-file hygiene, explicit error handling, and half-adversarial test splits. Trigger keywords: shebang, pipefail, shellcheck, shfmt, mktemp, trap, bats, bashdb, quoting, glob. See references/TIGER_STYLE_BASH.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Bash 4.4+ (5.3 preferred) with bash-language-server (LSP), shfmt (formatting), shellcheck (linting), bashdb (DAP), and bats (testing). Built for Neovim with the Owner's diver config (lsp/bash_ls, formatters/shfmt, linters/shellcheck, lua/dap/bash); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: bash
    lsp: bash-language-server
    formatter: shfmt
    dap: bashdb
    scip_indexer: not-configured
    evidence:
      strength: reviewer
      supporting-families: 1
      maturity: provisional
allowed-tools: Read Edit Bash
---


# Tiger Style Bash

## Purpose

Apply the Owner's Tiger Style standard to Bash scripts. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_BASH.md](references/TIGER_STYLE_BASH.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-bash/SKILL.md (~1828 est. tokens)
- references/TIGER_STYLE_BASH.md — 27086 bytes
- skill.yaml — 987 bytes
