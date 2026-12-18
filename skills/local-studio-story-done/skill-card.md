# skill-card: local-studio-story-done

Close a completed studio story. Runs the closure checks (artifacts-out exist and parse, tests and build results on record, evidence present for visual stories, writes stayed inside the domain grant), collects any outstanding gate verdicts, stamps the story record with its evidence, updates the state file, and writes the decision log entries. Use when a dev-story run hands off for closure, or when the Owner says "close story <id>" or "is this story done". Do NOT use to close a story whose work is incomplete or whose deterministic checks fail — those return to local-studio-dev-story, and this skill will say so.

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
    "skill_md_sha256": "ff8576f0a70338fd11254bf8f54154a01d37fcbbfae7741346497cb6309e5f22"
  },
  "files": [
    {
      "digest": "sha256:ff8576f0a70338fd11254bf8f54154a01d37fcbbfae7741346497cb6309e5f22",
      "size": 4442,
      "uri": "skill://local-studio-story-done/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-studio-story-done/flake.lock"
    },
    {
      "digest": "sha256:b95867437ea4a2d4cdc1feb9b5910fe6091d953fb04d00891c67ce1b32ef0be4",
      "size": 818,
      "uri": "skill://local-studio-story-done/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Close a completed studio story. Runs the closure checks (artifacts-out exist and parse, tests and build results on record, evidence present for visual stories, writes stayed inside the domain grant), collects any outstanding gate verdicts, stamps the story record with its evidence, updates the state file, and writes the decision log entries. Use when a dev-story run hands off for closure, or when the Owner says \"close story <id>\" or \"is this story done\". Do NOT use to close a story whose work is incomplete or whose deterministic checks fail — those return to local-studio-dev-story, and this skill will say so.",
    "name": "local-studio-story-done"
  },
  "uri": "skill://local-studio-story-done/SKILL.md"
}
```
