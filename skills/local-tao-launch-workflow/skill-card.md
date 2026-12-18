# skill-card: local-tao-launch-workflow

Launch a long-running job (training, batch processing, benchmark campaign) only after a written pre-launch gate passes and the launch record exists — record first, launch second, and classify every failure as infrastructure or program before any retry. Use for any estate job expected to run longer than a few minutes or consume scarce GPU.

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
    "skill_md_sha256": "4d247dcb19277a97eae4f6c9efe487de72acdbd77e2c9e4180a78d524b4aac4f"
  },
  "files": [
    {
      "digest": "sha256:4d247dcb19277a97eae4f6c9efe487de72acdbd77e2c9e4180a78d524b4aac4f",
      "size": 2539,
      "uri": "skill://local-tao-launch-workflow/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Launch a long-running job (training, batch processing, benchmark campaign) only after a written pre-launch gate passes and the launch record exists — record first, launch second, and classify every failure as infrastructure or program before any retry. Use for any estate job expected to run longer than a few minutes or consume scarce GPU.",
    "name": "local-tao-launch-workflow"
  },
  "uri": "skill://local-tao-launch-workflow/SKILL.md"
}
```
