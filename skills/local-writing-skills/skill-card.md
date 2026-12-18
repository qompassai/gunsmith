# skill-card: local-writing-skills

Writing, creating, or editing an estate skill — a new custom skill under ~/workspace/custom-skills/, a material revision to an existing one, or a wording change meant to change agent behaviour — or verifying that a skill works before it is deployed or relied on. Use when a skill is about to be authored, revised, or shipped on review alone, without observed agent behaviour with and without it.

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
    "skill_md_sha256": "7b39696c18acb71b3ea6ae5c9b53e7e5a0d10081ddf4a931d0f05bb7ed10990e"
  },
  "files": [
    {
      "digest": "sha256:7b39696c18acb71b3ea6ae5c9b53e7e5a0d10081ddf4a931d0f05bb7ed10990e",
      "size": 20140,
      "uri": "skill://local-writing-skills/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-writing-skills/flake.lock"
    },
    {
      "digest": "sha256:7f02c74c69268bbc6a1ef5e037ab48a90762ef018118db21cfb2f62ba7e83132",
      "size": 936,
      "uri": "skill://local-writing-skills/flake.nix"
    },
    {
      "digest": "sha256:cc8b299e426979f51ba624a666b2e2b4562d838abf09a3c5f578cc4d75682753",
      "size": 18797,
      "uri": "skill://local-writing-skills/references/testing-skills-with-subagents.md"
    }
  ],
  "frontmatter": {
    "description": "Writing, creating, or editing an estate skill — a new custom skill under ~/workspace/custom-skills/, a material revision to an existing one, or a wording change meant to change agent behaviour — or verifying that a skill works before it is deployed or relied on. Use when a skill is about to be authored, revised, or shipped on review alone, without observed agent behaviour with and without it.",
    "license": "MIT",
    "name": "local-writing-skills"
  },
  "uri": "skill://local-writing-skills/SKILL.md"
}
```
