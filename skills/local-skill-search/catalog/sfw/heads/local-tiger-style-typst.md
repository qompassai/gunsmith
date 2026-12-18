---
name: local-tiger-style-typst
description: >
  Write or review Typst documents and templates in the Owner's Tiger Style: safety-first typesetting standard with explicit contracts, bounded computation, and deterministic output. Use when writing, regenerating, reviewing, or debugging Typst documents, templates, packages, or document-generation pipelines - especially records, reports, and papers produced from data. Toolchain pairing: tinymist for LSP (diagnostics, preview, export), typstyle for formatting (Diver also catalogues typstfmt; one formatter per project), no DAP is catalogued - a typesetting language has no step debugger, the compile is the gate. Covers set/show rule discipline, assert-driven contracts in functions, unit-typed values (lengths, angles, ratios), state and counter discipline, package pinning in the @preview namespace, and half-adversarial test splits via compile and typst-eval gates. Trigger keywords: Typst, .typ, tinymist, set rule, show rule, context, @preview, template. See references/TIGER_STYLE_TYPST.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Typst 0.15+ (verified against Typst 0.15.1, typstyle 0.15.2, and typstfmt 0.2.9 on the reference machine, 2026-10-17) with tinymist available for full LSP support. Built for Neovim with the Owner's diver config (lsp/tinymist_ls, formatters/typstyle with --column 100, formatters/typstfmt); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: typst
    lsp: tinymist
    formatter: typstyle
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Typst

## Purpose

Apply the Owner's Tiger Style standard to Typst documents, templates, and
packages. Priority order, always: **Safety > Performance > Developer
Experience.** The full guide lives in
[references/TIGER_STYLE_TYPST.md](references/TIGER_STYLE_TYPST.md);
this file is the operational core. When the two disagree, the full
guide wins. A Typst document is a program whose output is a page, so
the language rules bind both the prose and the code that lays it out.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-typst/SKILL.md (~1853 est. tokens)
- references/TIGER_STYLE_TYPST.md — 42810 bytes
- skill.yaml — 1235 bytes
