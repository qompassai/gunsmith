---
name: local-tiger-style-ron
description: >
  Write or review RON (Rusty Object Notation) documents and their Rust loaders
  in the Owner's Tiger Style: safety-first standard treating RON as a typed
  contract format for the Serde data model, with schema-first discipline,
  bounded parsing, and deterministic emission. Use when writing, regenerating,
  reviewing, or debugging .ron configuration files, game/engine data,
  fixtures, or the Rust code that loads them. Toolchain pairing: ron-lsp for
  LSP (diagnostics, hover, completion); no formatter is catalogued in Diver
  for RON - canonical formatting is the ron crate's PrettyConfig output; no
  DAP - a data format has no debugger. Covers explicit struct names and field
  names over positional guessing, missing-vs-None-vs-default discipline,
  extension flags (implicit_some, unwrap_newtypes) as named contract
  decisions, duplicate-key and trailing-content rejection, bounded input sizes
  and nesting depth, and half-adversarial test splits. Trigger keywords: RON,
  Rusty Object Notation, ron crate, PrettyConfig, implicit_some.
license: Apache-2.0
compatibility: >
  Requires ron-lsp (cargo install ron-lsp) for LSP support and a Rust toolchain with the ron crate (0.12) and serde for loader work. Built for Neovim with the Owner's diver config (lsp/ron_ls); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: ron
    lsp: ron-lsp
    formatter: not-configured
    dap: not-applicable
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style RON

## Purpose

Apply the Owner's Tiger Style standard to RON documents and the Rust code
that loads them. Priority order, always: **Safety > Performance >
Developer Experience.** The full guide lives in
[references/TIGER_STYLE_RON.md](references/TIGER_STYLE_RON.md); this
file is the operational core. When the two disagree, the full guide
wins. RON is a data format, so code-oriented rules from the language
templates are adapted to documents and their typed loaders rather than
copied or invented.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-ron/SKILL.md (~1863 est. tokens)
- references/TIGER_STYLE_RON.md — 42490 bytes
- skill.yaml — 1353 bytes
