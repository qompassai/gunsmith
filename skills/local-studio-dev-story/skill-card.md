# skill-card: local-studio-dev-story

Execute one ready studio story end to end. Seats the role named in the story, works only inside that role's domain grant, runs validation (tests, build) before any review gate, and for visual stories captures run-and-observe evidence from the launched game before handoff. Use when the Owner says "dev this story", "work story <id>", or when running the production loop on a story whose story-ready verdict is on record. Do NOT use on a story that has not passed story-ready (route it to local-studio-create-stories or local-studio-gate-check), and do not close the story here — closure is local-studio-story-done.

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
    "skill_md_sha256": "dda1267405712a895503f0d99e06dd0f23837de20ab7967c465c712b81bb8f5d"
  },
  "files": [
    {
      "digest": "sha256:dda1267405712a895503f0d99e06dd0f23837de20ab7967c465c712b81bb8f5d",
      "size": 5420,
      "uri": "skill://local-studio-dev-story/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-studio-dev-story/flake.lock"
    },
    {
      "digest": "sha256:cde146a210338a2f819d050cb703e6b94e9acfb554194dc3f32290a2a4e6a5bd",
      "size": 815,
      "uri": "skill://local-studio-dev-story/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Execute one ready studio story end to end. Seats the role named in the story, works only inside that role's domain grant, runs validation (tests, build) before any review gate, and for visual stories captures run-and-observe evidence from the launched game before handoff. Use when the Owner says \"dev this story\", \"work story <id>\", or when running the production loop on a story whose story-ready verdict is on record. Do NOT use on a story that has not passed story-ready (route it to local-studio-create-stories or local-studio-gate-check), and do not close the story here — closure is local-studio-story-done.",
    "name": "local-studio-dev-story"
  },
  "uri": "skill://local-studio-dev-story/SKILL.md"
}
```
