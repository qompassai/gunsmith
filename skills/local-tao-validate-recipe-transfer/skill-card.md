# skill-card: local-tao-validate-recipe-transfer

Validate that a training recipe, config, or tuned setup transferred from one model, dataset, or machine still means what it meant at the source — reproduce the source checkpoint's behaviour first, check split leakage by perceptual hash, and report the domain gap before training anything. Use whenever a recipe is ported across models, datasets, or hardware in estate training work.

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
    "skill_md_sha256": "c61f0b35c2cbcc044b4fce422614a5b647bd1e78c8c0e4d6a26a3b356e6ce050"
  },
  "files": [
    {
      "digest": "sha256:c61f0b35c2cbcc044b4fce422614a5b647bd1e78c8c0e4d6a26a3b356e6ce050",
      "size": 2346,
      "uri": "skill://local-tao-validate-recipe-transfer/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Validate that a training recipe, config, or tuned setup transferred from one model, dataset, or machine still means what it meant at the source — reproduce the source checkpoint's behaviour first, check split leakage by perceptual hash, and report the domain gap before training anything. Use whenever a recipe is ported across models, datasets, or hardware in estate training work.",
    "name": "local-tao-validate-recipe-transfer"
  },
  "uri": "skill://local-tao-validate-recipe-transfer/SKILL.md"
}
```
