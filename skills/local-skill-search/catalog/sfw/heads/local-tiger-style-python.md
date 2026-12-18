---
name: local-tiger-style-python
description: >
  Write or review Python code in the Owner's Tiger Style: safety-first Python standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Python - especially scripts, CLIs, and services. Toolchain pairing: ruff for LSP (lint diagnostics, code actions), ruff-format for formatting, debugpy for DAP debugging. Covers contract-first design, typed signatures, exception discipline, bounded I/O and retries, and half-adversarial test splits. Trigger keywords: type hints, exception chaining, asyncio, import cycle, packaging, GIL. See references/TIGER_STYLE_PYTHON.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Python 3 with ruff (LSP), ruff-format, and debugpy for full LSP, formatting, and DAP support. Built for Neovim with the Owner's diver config (lsp/ruff, formatters/ruff, lua/dap/python); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    evidence:
        strength: independent
        supporting-families: 10
        maturity: established
    language: python
    lsp: ruff
    formatter: ruff
    dap: debugpy
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Python

## Purpose

Apply the Owner's Tiger Style standard to Python code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_PYTHON.md](references/TIGER_STYLE_PYTHON.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-python/SKILL.md (~2121 est. tokens)
- references/PEP723_PEP735.md — 2806 bytes
- references/TIGER_STYLE_PYTHON.md — 36221 bytes
- skill.yaml — 906 bytes
