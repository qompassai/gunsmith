---
name: local-tiger-style-apex
description: >
  Write or review Salesforce Apex code in the Owner's Tiger Style: safety-first
  Apex standard with explicit contracts, assertions, bounded work, and
  disciplined ownership. Use when writing, regenerating, refactoring,
  reviewing, or debugging Apex - especially triggers, bulk data services,
  integrations, and asynchronous processing. Toolchain pairing: apex_ls (the
  Jorje-based Apex Language Server) for LSP; apexfmt for formatting;
  Salesforce Code Analyzer v5 (PMD plus the SFGE graph engine for data-flow
  analysis) and lightning-flow-scanner, both driven through the sf CLI, for
  static analysis; the Salesforce Apex debugger adapters for DAP debugging.
  Covers governor-limit budgeting with headroom, bulkification as law,
  one-trigger-per-object handler architecture, user-mode CRUD/FLS enforcement
  and sharing discipline, and half-adversarial test splits. Trigger keywords:
  governor limits, bulkify, trigger handler, Queueable, Batchable, with
  sharing, USER_MODE, SOQL injection, Named Credentials, Test.startTest.
license: Apache-2.0
compatibility: >
  Requires Salesforce CLI (sf) with the Code Analyzer plugin, a JDK for the Apex Language Server jar (apex-jorje-lsp), and apexfmt for formatting. Built for Neovim with the Owner's diver config (lsp/apex_ls, lua/dap/apex); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: apex
    lsp: apex_ls
    formatter: apexfmt
    dap: salesforcedx-apex-debugger
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Apex

## Purpose

Apply the Owner's Tiger Style standard to Apex code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_APEX.md](references/TIGER_STYLE_APEX.md); this
file is the operational core. When the two disagree, the full guide wins.

Apex has one fact that shapes everything else: your code runs in someone
else's multitenant runtime, inside a transaction with hard budgets, in
system mode by default. A breached governor limit throws a
`LimitException` that **cannot be caught** — you do not handle limit
failures, you design so they never happen.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-apex/SKILL.md (~2404 est. tokens)
- references/TIGER_STYLE_APEX.md — 77061 bytes
- skill.yaml — 1376 bytes
