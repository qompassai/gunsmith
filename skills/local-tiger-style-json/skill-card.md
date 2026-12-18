# skill-card: local-tiger-style-json

Write or review JSON documents, schemas, and pipelines in the Owner's Tiger Style: safety-first standard treating JSON as a contract format (RFC 8259, I-JSON profile) with schema-first discipline, bounded parsing, and deterministic emission. Use when writing, regenerating, reviewing, or debugging JSON artifacts, JSON Schema, jq filters, NDJSON streams, config files, or lockfiles. Toolchain pairing: jsonls (vscode-json-language-server) for LSP with schema association, jq for terminal validation, canonicalization, and filters; no DAP - a data format has no debugger. Covers closed-object schemas on JSON Schema Draft 2020-12, missing-vs-null-vs-empty discipline, number precision limits (2^53, money as strings or minor units), duplicate-key rejection, JCS (RFC 8785) canonicalization for hashed or signed documents, parser-differential security, and half-adversarial test splits. Trigger keywords: JSON Schema, $schema, jq, canonical, JCS, NDJSON, JSONC, JSON5, duplicate keys, prototype pollution.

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
    "skill_md_sha256": "64641afed61d8e423071befa8d2ff40f322fdf865b30de3edee13246056dba85"
  },
  "files": [
    {
      "digest": "sha256:64641afed61d8e423071befa8d2ff40f322fdf865b30de3edee13246056dba85",
      "size": 7157,
      "uri": "skill://local-tiger-style-json/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-json/flake.lock"
    },
    {
      "digest": "sha256:ad7d8167d474061d976b66633f008e32bce2845f9cf6a11df60f28d076b46a83",
      "size": 1309,
      "uri": "skill://local-tiger-style-json/flake.nix"
    },
    {
      "digest": "sha256:040c724f8a511c0b89237c78829be0bec25a32be44fa810bf20daa0fab64051d",
      "size": 2931,
      "uri": "skill://local-tiger-style-json/references/DIALECTS_AND_STREAMS.md"
    },
    {
      "digest": "sha256:70f4ebf05567f3a6d8aab3b0453c16b8618408213c5282c2e4b3c38da5abb595",
      "size": 9255,
      "uri": "skill://local-tiger-style-json/references/OPERATIONS.md"
    },
    {
      "digest": "sha256:7c80ac17af4923e4ffab6f00f8ad7f545c918fdfcc6d5707ffc2b300c468f9d8",
      "size": 2932,
      "uri": "skill://local-tiger-style-json/references/REFERENCE_CONTRACT.md"
    },
    {
      "digest": "sha256:f57c979e3bb5e6d6cf18df75d474504191efe86866bcf3bbcbdd131906c5e506",
      "size": 2741,
      "uri": "skill://local-tiger-style-json/references/SOURCES.md"
    },
    {
      "digest": "sha256:814d3d461812ca435405bca7dc30a551dc721a9bf3c7fcd2181006cd23386fd2",
      "size": 19990,
      "uri": "skill://local-tiger-style-json/references/TIGER_STYLE_JSON.md"
    },
    {
      "digest": "sha256:c853432bc76abdc9c3237cd231c30cc3e890e5c2ad99a8d330ef7b28e515c341",
      "size": 4064,
      "uri": "skill://local-tiger-style-json/references/TOOLCHAIN_AND_TESTING.md"
    },
    {
      "digest": "sha256:8fa19bbc341fe7e6e1b457be3309ed4771f4d0c58d3f0754263bce65ba5c4efd",
      "size": 1274,
      "uri": "skill://local-tiger-style-json/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review JSON documents, schemas, and pipelines in the Owner's Tiger Style: safety-first standard treating JSON as a contract format (RFC 8259, I-JSON profile) with schema-first discipline, bounded parsing, and deterministic emission. Use when writing, regenerating, reviewing, or debugging JSON artifacts, JSON Schema, jq filters, NDJSON streams, config files, or lockfiles. Toolchain pairing: jsonls (vscode-json-language-server) for LSP with schema association, jq for terminal validation, canonicalization, and filters; no DAP - a data format has no debugger. Covers closed-object schemas on JSON Schema Draft 2020-12, missing-vs-null-vs-empty discipline, number precision limits (2^53, money as strings or minor units), duplicate-key rejection, JCS (RFC 8785) canonicalization for hashed or signed documents, parser-differential security, and half-adversarial test splits. Trigger keywords: JSON Schema, $schema, jq, canonical, JCS, NDJSON, JSONC, JSON5, duplicate keys, prototype pollution.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-json"
  },
  "uri": "skill://local-tiger-style-json/SKILL.md"
}
```
