# skill-card: local-cli-for-agents

Design or review a command-line tool so an agent can run it without getting stuck: flags before prompts, layered --help with real examples, errors that show the correct command, safe retries, a dry run before destructive acts, and machine-readable results. Use when building an estate CLI or adding a subcommand, when writing --help text, or when a tool hangs, prompts, or mis-parses --help under an agent.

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
    "skill_md_sha256": "0ff2ac544a13bb6d79bea9134a116c706504986e329b44f84ad9aa93b1c94dcf"
  },
  "files": [
    {
      "digest": "sha256:0ff2ac544a13bb6d79bea9134a116c706504986e329b44f84ad9aa93b1c94dcf",
      "size": 3929,
      "uri": "skill://local-cli-for-agents/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-cli-for-agents/flake.lock"
    },
    {
      "digest": "sha256:7f3c3f869fad867b64d271968f8213c0fbf76dc5eefefcaf85ba40a9ffcef252",
      "size": 929,
      "uri": "skill://local-cli-for-agents/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Design or review a command-line tool so an agent can run it without getting stuck: flags before prompts, layered --help with real examples, errors that show the correct command, safe retries, a dry run before destructive acts, and machine-readable results. Use when building an estate CLI or adding a subcommand, when writing --help text, or when a tool hangs, prompts, or mis-parses --help under an agent.",
    "license": "MIT",
    "name": "local-cli-for-agents"
  },
  "uri": "skill://local-cli-for-agents/SKILL.md"
}
```
