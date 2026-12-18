# skill-card: local-tao-validate-dataset-format

Treat a dataset's validator as the specification of its format — write the validator first, version it with the dataset, and let no producer claim conformance it hasn't passed. Use when creating, converting, or accepting a dataset for estate training or evaluation.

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
      "flake": "absent",
      "lock": "absent",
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
    "skill_md_sha256": "919ef75adca83d3e12524270ad1c6f19ae5aa304f25204a261fa7b5691130f48"
  },
  "files": [
    {
      "digest": "sha256:919ef75adca83d3e12524270ad1c6f19ae5aa304f25204a261fa7b5691130f48",
      "size": 2229,
      "uri": "skill://local-tao-validate-dataset-format/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Treat a dataset's validator as the specification of its format — write the validator first, version it with the dataset, and let no producer claim conformance it hasn't passed. Use when creating, converting, or accepting a dataset for estate training or evaluation.",
    "name": "local-tao-validate-dataset-format"
  },
  "uri": "skill://local-tao-validate-dataset-format/SKILL.md"
}
```
