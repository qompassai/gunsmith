# skill-card: local-hipaa-risk-assessment

Run a HIPAA Security Rule risk analysis end to end on the NIST SP 800-30 Rev. 1 method for a small cloud-only healthcare nonprofit: charter, asset inventory built from systems of record, data-flow map, threat/vulnerability analysis, the risk register with full causal chains, and the risk management plan. Use when starting, refreshing, or delta-reviewing a security risk assessment, or when a register row needs a defensible likelihood/ impact derivation. Companion to bacchetta curriculum Module 02.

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
    "skill_md_sha256": "c6372792797bef680aab2f4411b20138011e7e01e160f760d461ec869cbb8673"
  },
  "files": [
    {
      "digest": "sha256:c6372792797bef680aab2f4411b20138011e7e01e160f760d461ec869cbb8673",
      "size": 4446,
      "uri": "skill://local-hipaa-risk-assessment/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-hipaa-risk-assessment/flake.lock"
    },
    {
      "digest": "sha256:1fa59566f19f5d62477e229f197a7697ad5e9488ec3da69e28c8f8b5142d3dc8",
      "size": 961,
      "uri": "skill://local-hipaa-risk-assessment/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Run a HIPAA Security Rule risk analysis end to end on the NIST SP 800-30 Rev. 1 method for a small cloud-only healthcare nonprofit: charter, asset inventory built from systems of record, data-flow map, threat/vulnerability analysis, the risk register with full causal chains, and the risk management plan. Use when starting, refreshing, or delta-reviewing a security risk assessment, or when a register row needs a defensible likelihood/ impact derivation. Companion to bacchetta curriculum Module 02.",
    "name": "local-hipaa-risk-assessment"
  },
  "uri": "skill://local-hipaa-risk-assessment/SKILL.md"
}
```
