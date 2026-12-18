---
name: local-tiger-style-soql
description: >
  Write or review SOQL queries in the Owner's Tiger Style: safety-first Salesforce
  Object Query Language standard with declared result contracts, bounded rows,
  and disciplined bind-variable use. Use when writing, regenerating,
  refactoring, reviewing, or debugging SOQL - in Apex classes, dynamic
  queries, .soql files, or sf CLI scripts. Toolchain pairing: no standalone
  SOQL server exists in the estate - statement completion lives inside apex_ls
  (the Apex language server), and queries execute through the sf CLI and the
  org APIs. Covers contract-first query design (projection, cardinality,
  ordering), governor-limit budgets, selectivity and the Query Plan tool, SOQL
  injection defence, USER_MODE/SYSTEM_MODE discipline, relationship traversal,
  and half-adversarial test splits. Trigger keywords: SOQL injection, governor
  limits, selective query, dynamic SOQL, bind variable, relationship query,
  aggregate query, keyset pagination, USER_MODE.
license: Apache-2.0
compatibility: >
  Requires a Salesforce org (declare its API version; version-sensitive rules name their floor) and the sf CLI for execution from the terminal. SOQL tooling is embedded, not standalone: completion lives inside apex_ls in the Owner's diver config, there is no standalone SOQL language server, formatter, or debugger in the estate, and Apex-side execution follows the Apex guide's toolchain. Usable by any coding agent that can read the guide and run sf.
content_label: sfw
metadata:
    language: soql
    lsp: apex_ls (embedded SOQL completion; no standalone server)
    formatter: none (guide conventions, section 22)
    dap: none (no SOQL debugger; Apex debugging is the Apex guide's)
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style SOQL

## Purpose

Apply the Owner's Tiger Style standard to SOQL. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_SOQL.md](references/TIGER_STYLE_SOQL.md); this
file is the operational core. When the two disagree, the full guide wins.
SOQL is a standalone subject here, not an appendix to Apex: Apex is the
main host language, and host-language rules (class structure, DML,
exceptions as a mechanism) belong to the Tiger Style Apex guide. This
guide owns the query itself - its contract, bounds, security mode, and
cost - wherever the query runs: Apex, the APIs, or the sf CLI.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-soql/SKILL.md (~2150 est. tokens)
- references/TIGER_STYLE_SOQL.md — 66588 bytes
- skill.yaml — 1251 bytes
