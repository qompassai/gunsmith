---
name: local-tiger-style-sql
description: >
  Write or review SQL in the Owner's Tiger Style: safety-first SQL standard with explicit result contracts, constraints as the schema-level assertion system, bounded queries, and disciplined transaction and migration ownership. Use when writing, regenerating, refactoring, reviewing, or debugging SQL - schema DDL, migrations, queries, and PL/pgSQL - with PostgreSQL as the house dialect. Toolchain pairing: postgres-language-server for LSP (schema-aware completion, EXPLAIN-backed type checking, safety linting), sqruff for linting and formatting (plus its connection-free LSP), psql for the terminal workflow. Covers contract-first query design, parameterization as the injection boundary, NULL three-valued-logic discipline, money-as-numeric typing, deterministic ordering, and half-adversarial test splits. Trigger keywords: migration, constraint, NULL, injection, EXPLAIN, transaction, index, upsert, search_path. See references/TIGER_STYLE_SQL.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires PostgreSQL 18 (17 supported) with postgres-language-server and sqruff for full LSP, lint, and formatting support; psql ships with PostgreSQL. Built for Neovim with the Owner's diver config (lsp/postgres_ls, lsp/sqruff_ls, formatters/sqruff, lua/dap/postgres); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: sql
    lsp: postgres-language-server,sqruff
    formatter: sqruff
    dap: pldebugger
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style SQL

## Purpose

Apply the Owner's Tiger Style standard to SQL. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_SQL.md](references/TIGER_STYLE_SQL.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-sql/SKILL.md (~2058 est. tokens)
- references/TIGER_STYLE_SQL.md — 69742 bytes
- skill.yaml — 1184 bytes
