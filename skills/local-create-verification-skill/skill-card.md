# skill-card: local-create-verification-skill

Generate a project-local skill that drives a real app the way a user does (launch, doctor, drive, evidence, cleanup) plus a feature map that names every user entry point and the end state that proves it works. Use when a repo has no scripted way to prove UI, CLI, TUI, MCP server, or service behaviour, or when each session re-discovers how to run and exercise the same app. Not for proving code properties; that is local-create-formal-verification-skill.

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
    "skill_md_sha256": "9b74dc73269ef9c63412687324989857133e863d31d789181c89bbf02ce8850e"
  },
  "files": [
    {
      "digest": "sha256:9b74dc73269ef9c63412687324989857133e863d31d789181c89bbf02ce8850e",
      "size": 5743,
      "uri": "skill://local-create-verification-skill/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-create-verification-skill/flake.lock"
    },
    {
      "digest": "sha256:9978a909238f49192e278a4359162a52b3f16f2774f586a27f8d45f5c88c5b88",
      "size": 842,
      "uri": "skill://local-create-verification-skill/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Generate a project-local skill that drives a real app the way a user does (launch, doctor, drive, evidence, cleanup) plus a feature map that names every user entry point and the end state that proves it works. Use when a repo has no scripted way to prove UI, CLI, TUI, MCP server, or service behaviour, or when each session re-discovers how to run and exercise the same app. Not for proving code properties; that is local-create-formal-verification-skill.",
    "license": "MIT",
    "name": "local-create-verification-skill"
  },
  "uri": "skill://local-create-verification-skill/SKILL.md"
}
```
