# skill-card: local-edge-llm-benchmark-accuracy

Gate a model or serving change on accuracy with a statistical no-regression rule — a change passes only if the measured drop is within two standard errors of the baseline on a frozen eval set. Use when quantising, swapping, or re-serving a model whose quality must not silently regress.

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
    "skill_md_sha256": "c406bd49c964039b1bd2fcdc8e5fd74ae991d35c23869a90c79d2b8979d19c03"
  },
  "files": [
    {
      "digest": "sha256:c406bd49c964039b1bd2fcdc8e5fd74ae991d35c23869a90c79d2b8979d19c03",
      "size": 2263,
      "uri": "skill://local-edge-llm-benchmark-accuracy/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Gate a model or serving change on accuracy with a statistical no-regression rule — a change passes only if the measured drop is within two standard errors of the baseline on a frozen eval set. Use when quantising, swapping, or re-serving a model whose quality must not silently regress.",
    "name": "local-edge-llm-benchmark-accuracy"
  },
  "uri": "skill://local-edge-llm-benchmark-accuracy/SKILL.md"
}
```
