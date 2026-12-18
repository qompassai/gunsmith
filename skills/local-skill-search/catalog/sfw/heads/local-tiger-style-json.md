---
name: local-tiger-style-json
description: >
  Write or review JSON documents, schemas, and pipelines in the Owner's Tiger
  Style: safety-first standard treating JSON as a contract format (RFC 8259,
  I-JSON profile) with schema-first discipline, bounded parsing, and
  deterministic emission. Use when writing, regenerating, reviewing, or
  debugging JSON artifacts, JSON Schema, jq filters, NDJSON streams, config
  files, or lockfiles. Toolchain pairing: jsonls (vscode-json-language-server)
  for LSP with schema association, jq for terminal validation,
  canonicalization, and filters; no DAP - a data format has no debugger.
  Covers closed-object schemas on JSON Schema Draft 2020-12,
  missing-vs-null-vs-empty discipline, number precision limits (2^53, money as
  strings or minor units), duplicate-key rejection, JCS (RFC 8785)
  canonicalization for hashed or signed documents, parser-differential
  security, and half-adversarial test splits. Trigger keywords: JSON Schema,
  $schema, jq, canonical, JCS, NDJSON, JSONC, JSON5, duplicate keys, prototype
  pollution.
license: Apache-2.0
compatibility: >
  Requires jsonls (vscode-json-language-server, from the vscode-langservers-extracted package) for LSP and schema association, and jq 1.8+ for terminal validation, canonicalization, and filter work. Built for Neovim with the Owner's diver config (jsonls with committed schema associations; jq in the terminal); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: json
    lsp: jsonls
    formatter: jq
    dap: not-applicable
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style JSON

## Purpose

Apply the Owner's Tiger Style standard to JSON documents, schemas, and the
pipelines around them. Priority order, always: **Safety > Performance >
Developer Experience.** The full guide lives in
[references/TIGER_STYLE_JSON.md](references/TIGER_STYLE_JSON.md); this file
is the operational core. When the two disagree, the full guide wins. JSON
is a data format, so code-oriented rules from the language templates are
adapted to documents, schemas, and filters rather than copied or invented.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-json/SKILL.md (~1784 est. tokens)
- references/TIGER_STYLE_JSON.md — 50946 bytes
- skill.yaml — 1274 bytes
