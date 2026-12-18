# skill-card: local-maintain-verification-skill

Upkeep pass for an app verification skill and its feature map: read every mapped feature from source, drive every feature live at least once, then fix only proven drift in the skill, the map, or its harness. Use when asked to audit a verify skill, when an app changed after its feature map was written, or when a verify skill's steps stopped working.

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
    "skill_md_sha256": "1acc959c17519c1bbf17fed1750c93903cc00b3d1b248c09204dccb26c1ee4c6"
  },
  "files": [
    {
      "digest": "sha256:1acc959c17519c1bbf17fed1750c93903cc00b3d1b248c09204dccb26c1ee4c6",
      "size": 4299,
      "uri": "skill://local-maintain-verification-skill/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-maintain-verification-skill/flake.lock"
    },
    {
      "digest": "sha256:cbc22ee929f5da3b5192376e7a106f344a81ea8f8306188b656a0d3377f5eb9d",
      "size": 858,
      "uri": "skill://local-maintain-verification-skill/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Upkeep pass for an app verification skill and its feature map: read every mapped feature from source, drive every feature live at least once, then fix only proven drift in the skill, the map, or its harness. Use when asked to audit a verify skill, when an app changed after its feature map was written, or when a verify skill's steps stopped working.",
    "license": "MIT",
    "name": "local-maintain-verification-skill"
  },
  "uri": "skill://local-maintain-verification-skill/SKILL.md"
}
```
