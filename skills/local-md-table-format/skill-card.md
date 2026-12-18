# skill-card: local-md-table-format

Align GitHub-flavoured markdown tables by display width in plain-text contexts: find table blocks, validate them, recompute column widths by display width (markup stripped, code-span contents kept, East-Asian wide characters counted double), and re-pad cells honouring the separator row's alignment. Stdlib-only Python, no state. Use when records or reports need aligned markdown tables, or a table renders ragged in a monospace context. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.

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
    "skill_md_sha256": "0050c2affd1c747707ef069ed5b617748de4d3956de82c775ce0e991d73ae759"
  },
  "files": [
    {
      "digest": "sha256:0050c2affd1c747707ef069ed5b617748de4d3956de82c775ce0e991d73ae759",
      "size": 2434,
      "uri": "skill://local-md-table-format/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-md-table-format/flake.lock"
    },
    {
      "digest": "sha256:fad4d1a9f1442d85edae137e564b931aa9b4013bb7abc780eea56495ae56bdbe",
      "size": 955,
      "uri": "skill://local-md-table-format/flake.nix"
    },
    {
      "digest": "sha256:6d3b26e3d91c8f57f3bb292547bc1449772db23a4d09e6c7145f3212830e5c10",
      "size": 9207,
      "uri": "skill://local-md-table-format/scripts/__pycache__/md_table_format.cpython-312.pyc"
    },
    {
      "digest": "sha256:70965042f9aed575c85e7ef336cf1607b023acf64e9dce6c7361450607697f8d",
      "size": 5023,
      "uri": "skill://local-md-table-format/scripts/md_table_format.py"
    },
    {
      "digest": "sha256:4238ce93c5b2734fddd9d3407e8149a11f2fbe9c8407fcaf869c3b69868fbab7",
      "size": 413,
      "uri": "skill://local-md-table-format/skill.yaml"
    },
    {
      "digest": "sha256:a25331fa594fcaddfd48701bb04bfb415b9c5d84667553577649bb918a02deae",
      "size": 3043,
      "uri": "skill://local-md-table-format/tests/__pycache__/test_md_table_format.cpython-312.pyc"
    },
    {
      "digest": "sha256:2d574617eae1813a28880100f444899cf6940c5f308d2c3f9cd26b10844c067d",
      "size": 2033,
      "uri": "skill://local-md-table-format/tests/test_md_table_format.py"
    }
  ],
  "frontmatter": {
    "description": "Align GitHub-flavoured markdown tables by display width in plain-text contexts: find table blocks, validate them, recompute column widths by display width (markup stripped, code-span contents kept, East-Asian wide characters counted double), and re-pad cells honouring the separator row's alignment. Stdlib-only Python, no state. Use when records or reports need aligned markdown tables, or a table renders ragged in a monospace context. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.",
    "name": "local-md-table-format"
  },
  "uri": "skill://local-md-table-format/SKILL.md"
}
```
