# skill-card: local-tiger-style-sql

Write or review SQL in the Owner's Tiger Style: safety-first SQL standard with explicit result contracts, constraints as the schema-level assertion system, bounded queries, and disciplined transaction and migration ownership. Use when writing, regenerating, refactoring, reviewing, or debugging SQL - schema DDL, migrations, queries, and PL/pgSQL - with PostgreSQL as the house dialect. Toolchain pairing: postgres-language-server for LSP (schema-aware completion, EXPLAIN-backed type checking, safety linting), sqruff for linting and formatting (plus its connection-free LSP), psql for the terminal workflow. Covers contract-first query design, parameterization as the injection boundary, NULL three-valued-logic discipline, money-as-numeric typing, deterministic ordering, and half-adversarial test splits. Trigger keywords: migration, constraint, NULL, injection, EXPLAIN, transaction, index, upsert, search_path. See references/TIGER_STYLE_SQL.md for the full guide.

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "13406324c4d3425a5a92b98bb7b411785e79c5ac7e237b402584fbe3af97b465"
  },
  "files": [
    {
      "digest": "sha256:13406324c4d3425a5a92b98bb7b411785e79c5ac7e237b402584fbe3af97b465",
      "size": 8251,
      "uri": "skill://local-tiger-style-sql/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-sql/flake.lock"
    },
    {
      "digest": "sha256:5e6241bf0617bf7e2b22db618b736cb48d342136a2dbb57c7cd92e453d1b536d",
      "size": 1432,
      "uri": "skill://local-tiger-style-sql/flake.nix"
    },
    {
      "digest": "sha256:87691896e58c90b74a0f1dc0559d2c9f743624ccd612cf0e55ad832a6e230934",
      "size": 4100,
      "uri": "skill://local-tiger-style-sql/references/DOCUMENTATION_AND_LAYOUT.md"
    },
    {
      "digest": "sha256:419da215f65f54a9eb121a67aee558554d7dcb28562de5579c7bca3e16a23b73",
      "size": 14728,
      "uri": "skill://local-tiger-style-sql/references/OPERATIONS_AND_FEATURES.md"
    },
    {
      "digest": "sha256:f5a02954f3c64f8d2d2aa9d4cd4cf2234644a4c6a0dae17556beaee28a6872c6",
      "size": 10624,
      "uri": "skill://local-tiger-style-sql/references/REFERENCE_MODULE.md"
    },
    {
      "digest": "sha256:e2cacd640039ef7b0d7283ef6a0cb371bde6869c38e015009b20f617f2dba2d0",
      "size": 4087,
      "uri": "skill://local-tiger-style-sql/references/SOURCES_AND_TOOLCHAIN_NOTES.md"
    },
    {
      "digest": "sha256:54934b61a9541c3028afa0d80eddcf97ccfe540c0b9849cd962bfde2485be198",
      "size": 20089,
      "uri": "skill://local-tiger-style-sql/references/TIGER_STYLE_SQL.md"
    },
    {
      "digest": "sha256:2fc994dbd004ef7f65ef6b53064bf9c3253c62f906bab6731e42304891c86201",
      "size": 1184,
      "uri": "skill://local-tiger-style-sql/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review SQL in the Owner's Tiger Style: safety-first SQL standard with explicit result contracts, constraints as the schema-level assertion system, bounded queries, and disciplined transaction and migration ownership. Use when writing, regenerating, refactoring, reviewing, or debugging SQL - schema DDL, migrations, queries, and PL/pgSQL - with PostgreSQL as the house dialect. Toolchain pairing: postgres-language-server for LSP (schema-aware completion, EXPLAIN-backed type checking, safety linting), sqruff for linting and formatting (plus its connection-free LSP), psql for the terminal workflow. Covers contract-first query design, parameterization as the injection boundary, NULL three-valued-logic discipline, money-as-numeric typing, deterministic ordering, and half-adversarial test splits. Trigger keywords: migration, constraint, NULL, injection, EXPLAIN, transaction, index, upsert, search_path. See references/TIGER_STYLE_SQL.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-sql"
  },
  "uri": "skill://local-tiger-style-sql/SKILL.md"
}
```
