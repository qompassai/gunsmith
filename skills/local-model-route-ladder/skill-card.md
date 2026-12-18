# skill-card: local-model-route-ladder

Reach a pinned model and effort exactly, or report the pin unserved: an ordered route ladder with a written failure definition per route, proof from the model id echoed in the actual response, and no silent downgrade. Use when a task pins a specific model plus parameters (a reviewer that must be one named model, a coder contract pinned to a named local model, a phlow role, a school shard model), when a pinned lane dies or errors, or when a report must prove which model actually served. Do NOT use for unpinned work where any competent model serves.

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
    "skill_md_sha256": "e431a40079f726ee7316797ee409566d5be278be897979c93d31489797c3b71e"
  },
  "files": [
    {
      "digest": "sha256:e431a40079f726ee7316797ee409566d5be278be897979c93d31489797c3b71e",
      "size": 7593,
      "uri": "skill://local-model-route-ladder/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-model-route-ladder/flake.lock"
    },
    {
      "digest": "sha256:07c192700f44d558aafa251819afe332b7faa3d7f7103db6b00f88b66e90b938",
      "size": 821,
      "uri": "skill://local-model-route-ladder/flake.nix"
    },
    {
      "digest": "sha256:24c2cbe1347d801f5203f687f24652a41eabfe3d6609d82a326c732799dfe900",
      "size": 2572,
      "uri": "skill://local-model-route-ladder/references/ATTEMPT-LOG.md"
    },
    {
      "digest": "sha256:295284f781987a1592d6dc350757579db696e54e0ff4cbeeec43f742526fb0d4",
      "size": 7897,
      "uri": "skill://local-model-route-ladder/references/ESTATE-ROUTES.md"
    }
  ],
  "frontmatter": {
    "description": "Reach a pinned model and effort exactly, or report the pin unserved: an ordered route ladder with a written failure definition per route, proof from the model id echoed in the actual response, and no silent downgrade. Use when a task pins a specific model plus parameters (a reviewer that must be one named model, a coder contract pinned to a named local model, a phlow role, a school shard model), when a pinned lane dies or errors, or when a report must prove which model actually served. Do NOT use for unpinned work where any competent model serves.",
    "name": "local-model-route-ladder"
  },
  "uri": "skill://local-model-route-ladder/SKILL.md"
}
```
