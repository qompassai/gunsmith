---
name: local-tiger-style-graphql
description: >
  Write or review GraphQL schemas and operations in the Owner's Tiger Style:
  safety-first standard treating the schema as the contract (GraphQL
  specification, October 2021) with schema-first discipline, bounded
  execution, and deliberate nullability. Use when writing, regenerating,
  reviewing, or debugging GraphQL SDL, executable documents (queries,
  mutations, subscriptions), persisted operations, or client-generated types.
  Toolchain pairing: graphql-lsp (graphql-language-service-server) for LSP
  with .graphqlrc schema association, prettier for formatting; no DAP - a
  schema language has no debugger. Covers non-null-by-meaning nullability,
  bounded pagination with enforced page-size ceilings, depth and complexity
  limits at the server, input objects over argument sprawl, deprecation over
  deletion, error payloads as data, introspection policy, and half-adversarial
  test splits. Trigger keywords: SDL, schema, resolver, nullability,
  pagination, persisted query, introspection, federation, codegen,
  @deprecated.
license: Apache-2.0
compatibility: >
  Requires graphql-lsp (the graphql-language-service-server package, invoked as `graphql-lsp server -m stream` in Diver's lsp/graphql_ls.lua) for LSP and prettier or prettierd for formatting. Built for Neovim with the Owner's diver config (lsp/graphql_ls.lua; formatters/init.lua maps the graphql filetype to prettierd then prettier); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: graphql
    lsp: graphql
    formatter: prettier
    dap: not-applicable
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style GraphQL

## Purpose

Apply the Owner's Tiger Style standard to GraphQL schemas, executable
documents, and the servers and clients around them. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_GRAPHQL.md](references/TIGER_STYLE_GRAPHQL.md);
this file is the operational core. When the two disagree, the full guide
wins. GraphQL is a specification with many implementations; rules here
bind the schema and documents, which are the contract every
implementation must honour.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-graphql/SKILL.md (~1758 est. tokens)
- references/TIGER_STYLE_GRAPHQL.md — 55527 bytes
- skill.yaml — 1362 bytes
