# skill-card: local-create-formal-verification-skill

Generate a project-local skill that formally verifies the code where a bug costs the most and tests reach the least, in any language, with whichever verification tool fits. Use when asked to model-check a race, prove an invariant, formally verify a state machine, parser, retry/concurrency logic, or unsafe code, or when tests cannot reach the case that breaks a promise the code makes.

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
    "skill_md_sha256": "3d7a240f35b8784af40d66f0d4edb8906737a6545a3ab8371cca2a8b8fb6887a"
  },
  "files": [
    {
      "digest": "sha256:3d7a240f35b8784af40d66f0d4edb8906737a6545a3ab8371cca2a8b8fb6887a",
      "size": 11176,
      "uri": "skill://local-create-formal-verification-skill/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-create-formal-verification-skill/flake.lock"
    },
    {
      "digest": "sha256:e33623f509c6997d5469b7f500aff7e23e832652d3a24a734e5c0e02d36ecdf4",
      "size": 1012,
      "uri": "skill://local-create-formal-verification-skill/flake.nix"
    },
    {
      "digest": "sha256:341c5010f3d26c9c1dddfef27bef27c86899907639efa4514b9ca5f7f2912fbc",
      "size": 2916,
      "uri": "skill://local-create-formal-verification-skill/references/tool-selection.md"
    }
  ],
  "frontmatter": {
    "description": "Generate a project-local skill that formally verifies the code where a bug costs the most and tests reach the least, in any language, with whichever verification tool fits. Use when asked to model-check a race, prove an invariant, formally verify a state machine, parser, retry/concurrency logic, or unsafe code, or when tests cannot reach the case that breaks a promise the code makes.",
    "license": "Apache-2.0",
    "name": "local-create-formal-verification-skill"
  },
  "uri": "skill://local-create-formal-verification-skill/SKILL.md"
}
```
