# skill-card: local-tiger-style-soql

Write or review SOQL queries in the Owner's Tiger Style: safety-first Salesforce Object Query Language standard with declared result contracts, bounded rows, and disciplined bind-variable use. Use when writing, regenerating, refactoring, reviewing, or debugging SOQL - in Apex classes, dynamic queries, .soql files, or sf CLI scripts. Toolchain pairing: no standalone SOQL server exists in the estate - statement completion lives inside apex_ls (the Apex language server), and queries execute through the sf CLI and the org APIs. Covers contract-first query design (projection, cardinality, ordering), governor-limit budgets, selectivity and the Query Plan tool, SOQL injection defence, USER_MODE/SYSTEM_MODE discipline, relationship traversal, and half-adversarial test splits. Trigger keywords: SOQL injection, governor limits, selective query, dynamic SOQL, bind variable, relationship query, aggregate query, keyset pagination, USER_MODE.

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
    "skill_md_sha256": "eb5118d7a62924d0914872a4781560a68ad125126cda02c151dfa526bd12e1f5"
  },
  "files": [
    {
      "digest": "sha256:eb5118d7a62924d0914872a4781560a68ad125126cda02c151dfa526bd12e1f5",
      "size": 8601,
      "uri": "skill://local-tiger-style-soql/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-soql/flake.lock"
    },
    {
      "digest": "sha256:33794b36dda9e6ea19a26408827b3bffe994618fbd4c10d8dea2ee62bbfd4209",
      "size": 918,
      "uri": "skill://local-tiger-style-soql/flake.nix"
    },
    {
      "digest": "sha256:47216b91b4d55324ac6f05bcf76db926c5a717d59b7ac3522e89f53cb59fe391",
      "size": 18995,
      "uri": "skill://local-tiger-style-soql/references/TIGER_STYLE_SOQL.md"
    },
    {
      "digest": "sha256:9716763ebeba010ea4b486ddc62c7e6e1986a8c0993565fbef5272a625311b71",
      "size": 10003,
      "uri": "skill://local-tiger-style-soql/references/language-and-sosl.md"
    },
    {
      "digest": "sha256:d6a5a947b2495ebd3596115c7f305f78b7d64bbb82e84e1235ad3ca365d39229",
      "size": 11626,
      "uri": "skill://local-tiger-style-soql/references/limits-selectivity-pagination.md"
    },
    {
      "digest": "sha256:33823e6ac553bc0cc4ac907b900cfae9b3ec337c1522ba8cef64c100287b9a23",
      "size": 11623,
      "uri": "skill://local-tiger-style-soql/references/security-lifetime-tooling.md"
    },
    {
      "digest": "sha256:81e5b65ecb26edb6f94bef635e191f3127d063ccb877eda121bd2638e8bd00b7",
      "size": 10097,
      "uri": "skill://local-tiger-style-soql/references/testing-examples-sources.md"
    },
    {
      "digest": "sha256:8e9943fa5988bd5638cd286f5189623516e2cb5e196893f54df3b4dbc43e74f6",
      "size": 1251,
      "uri": "skill://local-tiger-style-soql/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review SOQL queries in the Owner's Tiger Style: safety-first Salesforce Object Query Language standard with declared result contracts, bounded rows, and disciplined bind-variable use. Use when writing, regenerating, refactoring, reviewing, or debugging SOQL - in Apex classes, dynamic queries, .soql files, or sf CLI scripts. Toolchain pairing: no standalone SOQL server exists in the estate - statement completion lives inside apex_ls (the Apex language server), and queries execute through the sf CLI and the org APIs. Covers contract-first query design (projection, cardinality, ordering), governor-limit budgets, selectivity and the Query Plan tool, SOQL injection defence, USER_MODE/SYSTEM_MODE discipline, relationship traversal, and half-adversarial test splits. Trigger keywords: SOQL injection, governor limits, selective query, dynamic SOQL, bind variable, relationship query, aggregate query, keyset pagination, USER_MODE.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-soql"
  },
  "uri": "skill://local-tiger-style-soql/SKILL.md"
}
```
