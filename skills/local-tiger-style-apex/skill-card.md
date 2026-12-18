# skill-card: local-tiger-style-apex

Write or review Salesforce Apex code in the Owner's Tiger Style: safety-first Apex standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Apex - especially triggers, bulk data services, integrations, and asynchronous processing. Toolchain pairing: apex_ls (the Jorje-based Apex Language Server) for LSP; apexfmt for formatting; Salesforce Code Analyzer v5 (PMD plus the SFGE graph engine for data-flow analysis) and lightning-flow-scanner, both driven through the sf CLI, for static analysis; the Salesforce Apex debugger adapters for DAP debugging. Covers governor-limit budgeting with headroom, bulkification as law, one-trigger-per-object handler architecture, user-mode CRUD/FLS enforcement and sharing discipline, and half-adversarial test splits. Trigger keywords: governor limits, bulkify, trigger handler, Queueable, Batchable, with sharing, USER_MODE, SOQL injection, Named Credentials, Test.startTest.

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
    "skill_md_sha256": "f4968fa856f7f6f0d35cedd9607016a9e7b1d666adda3054d3a4f1115ae1aaa9"
  },
  "files": [
    {
      "digest": "sha256:f4968fa856f7f6f0d35cedd9607016a9e7b1d666adda3054d3a4f1115ae1aaa9",
      "size": 9655,
      "uri": "skill://local-tiger-style-apex/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-apex/flake.lock"
    },
    {
      "digest": "sha256:a46fb8c779ab89bcb1fb9fedd77f293ba87474d838f6bed23e27b7f096a8e8d8",
      "size": 1149,
      "uri": "skill://local-tiger-style-apex/flake.nix"
    },
    {
      "digest": "sha256:376d515c94304c58adcb263dd6233954a5ef91b2c069d3040f7bc37d80b82757",
      "size": 4379,
      "uri": "skill://local-tiger-style-apex/references/DOCUMENTATION_AND_MODELS.md"
    },
    {
      "digest": "sha256:598295656b8d65394d285df1b63a28e1e0f5940cdbb1f7cc194b176074a47cb7",
      "size": 6959,
      "uri": "skill://local-tiger-style-apex/references/EXAMPLES_AND_ANTI_PATTERNS.md"
    },
    {
      "digest": "sha256:aed52a8ec4f5bbfeeed082ce619b62818d8e486f87924b61a1fa623ac9f4d0e3",
      "size": 19991,
      "uri": "skill://local-tiger-style-apex/references/TIGER_STYLE_APEX.md"
    },
    {
      "digest": "sha256:eee12b798a30dd3e8ccc0971005ead37535f454b0877f8d1de47cfea241a92c1",
      "size": 7291,
      "uri": "skill://local-tiger-style-apex/references/TOOLCHAIN_LAYOUT_SOURCES.md"
    },
    {
      "digest": "sha256:7d2a92885202b06daf1e880e1f1f6a1922848de591620680842e3f3a4eaeb2f6",
      "size": 1376,
      "uri": "skill://local-tiger-style-apex/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Salesforce Apex code in the Owner's Tiger Style: safety-first Apex standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Apex - especially triggers, bulk data services, integrations, and asynchronous processing. Toolchain pairing: apex_ls (the Jorje-based Apex Language Server) for LSP; apexfmt for formatting; Salesforce Code Analyzer v5 (PMD plus the SFGE graph engine for data-flow analysis) and lightning-flow-scanner, both driven through the sf CLI, for static analysis; the Salesforce Apex debugger adapters for DAP debugging. Covers governor-limit budgeting with headroom, bulkification as law, one-trigger-per-object handler architecture, user-mode CRUD/FLS enforcement and sharing discipline, and half-adversarial test splits. Trigger keywords: governor limits, bulkify, trigger handler, Queueable, Batchable, with sharing, USER_MODE, SOQL injection, Named Credentials, Test.startTest.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-apex"
  },
  "uri": "skill://local-tiger-style-apex/SKILL.md"
}
```
