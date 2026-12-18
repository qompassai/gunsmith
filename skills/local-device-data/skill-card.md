# skill-card: local-device-data

Read cached contacts and calendar events from local storage without contacting a paired handheld or wearable, and delete that local copy on explicit request. Use when a live read is impossible, when checking sync coverage or freshness, or when the user asks to remove locally stored contacts or calendar data.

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
    "skill_md_sha256": "91e0ede5a0da82990155765d611d57d52958cf9bc2eb9a6f4c96133e86e079c5"
  },
  "files": [
    {
      "digest": "sha256:91e0ede5a0da82990155765d611d57d52958cf9bc2eb9a6f4c96133e86e079c5",
      "size": 9097,
      "uri": "skill://local-device-data/SKILL.md"
    }
  ],
  "frontmatter": {
    "description": "Read cached contacts and calendar events from local storage without contacting a paired handheld or wearable, and delete that local copy on explicit request. Use when a live read is impossible, when checking sync coverage or freshness, or when the user asks to remove locally stored contacts or calendar data.",
    "name": "local-device-data"
  },
  "uri": "skill://local-device-data/SKILL.md"
}
```
