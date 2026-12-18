# skill-card: local-tackle

Operate tackle, the live game-editor broker MCP: a running Unity editor connects to tackle's local bridge (ws://127.0.0.1:9770/editor) and tackle exposes its scene and objects over stdio — U1 read core, U2 write core. Use when an agent needs to inspect or modify a live Unity scene through the broker instead of batchmode, or when checking tackle's standardization state. Trigger keywords: tackle, live editor broker, U1 read core, U2 write core, editor bridge, 9770.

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
    "skill_md_sha256": "7a6f25090933a446731e5a3b54faedddf2dae93c22ec87f4216e1a5c4ac90cc4"
  },
  "files": [
    {
      "digest": "sha256:7a6f25090933a446731e5a3b54faedddf2dae93c22ec87f4216e1a5c4ac90cc4",
      "size": 2856,
      "uri": "skill://local-tackle/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tackle/flake.lock"
    },
    {
      "digest": "sha256:b6bc7a1d71ee72ea3b61287edb799215e22fcd88ac3300a1fcde8045cd88ffd3",
      "size": 913,
      "uri": "skill://local-tackle/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Operate tackle, the live game-editor broker MCP: a running Unity editor connects to tackle's local bridge (ws://127.0.0.1:9770/editor) and tackle exposes its scene and objects over stdio — U1 read core, U2 write core. Use when an agent needs to inspect or modify a live Unity scene through the broker instead of batchmode, or when checking tackle's standardization state. Trigger keywords: tackle, live editor broker, U1 read core, U2 write core, editor bridge, 9770.",
    "name": "local-tackle"
  },
  "uri": "skill://local-tackle/SKILL.md"
}
```
