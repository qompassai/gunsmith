---
name: local-tiger-style-awk
description: >
  Write or review AWK code in the Owner's Tiger Style: safety-first AWK standard with explicit contracts, bounded record processing, and disciplined field handling. Use when writing, regenerating, refactoring, reviewing, or debugging AWK - especially one-pass log filters, report generators, and text pipelines that must behave identically under gawk and portable awks. Toolchain pairing: awk-language-server for LSP, gawk --lint (Diver's catalogued linter) for diagnostics; no formatter is catalogued in Diver for AWK and no DAP exists. Covers contract-first pattern-action design, FS/RS discipline, numeric-string conversion traps, bounded getline and record counts, deterministic output ordering, and half-adversarial test splits. Trigger keywords: gawk, mawk, pattern-action, FS, RS, getline, OFMT, sorted_in, --lint. See references/TIGER_STYLE_AWK.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires an AWK implementation (gawk 5.4 reference; portable subset checked under mawk) and awk-language-server for LSP support. Built for Neovim with the Owner's diver config (lsp/awk_ls.lua, linters/gawk.lua); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: awk
    lsp: awk-language-server
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style AWK

## Purpose

Apply the Owner's Tiger Style standard to AWK. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_AWK.md](references/TIGER_STYLE_AWK.md); this file is
the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-awk/SKILL.md (~1713 est. tokens)
- references/TIGER_STYLE_AWK.md — 40055 bytes
- skill.yaml — 1088 bytes
