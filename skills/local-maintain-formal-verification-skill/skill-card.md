# skill-card: local-maintain-formal-verification-skill

Bring a formal check back in line with code that changed without it: find the commits that touched verified code, update the model, harness, or properties from the code, rerun, prove the updated check can still fail, and say whether each failure is drift in the verification or a bug in the code. Use after merges or refactors that touched verified code, when a verify skill's sync commit is behind HEAD, or when asked whether a model is still true to the code.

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
    "skill_md_sha256": "efe919b200679c9ead24cc17b078db7ef964f09f0d801100108e2b068e22f28f"
  },
  "files": [
    {
      "digest": "sha256:efe919b200679c9ead24cc17b078db7ef964f09f0d801100108e2b068e22f28f",
      "size": 5919,
      "uri": "skill://local-maintain-formal-verification-skill/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-maintain-formal-verification-skill/flake.lock"
    },
    {
      "digest": "sha256:674220af79d4df693b4b7b91ec4b8e6908c7160890804869e5022f16e6792051",
      "size": 879,
      "uri": "skill://local-maintain-formal-verification-skill/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Bring a formal check back in line with code that changed without it: find the commits that touched verified code, update the model, harness, or properties from the code, rerun, prove the updated check can still fail, and say whether each failure is drift in the verification or a bug in the code. Use after merges or refactors that touched verified code, when a verify skill's sync commit is behind HEAD, or when asked whether a model is still true to the code.",
    "license": "MIT",
    "name": "local-maintain-formal-verification-skill"
  },
  "uri": "skill://local-maintain-formal-verification-skill/SKILL.md"
}
```
