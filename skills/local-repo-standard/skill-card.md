# skill-card: local-repo-standard

Apply the estate repo standard (adopted 2026-12-08): tiered per-repo file requirements — AGENTS.md and the Bloch .agents/ memory tree (base), server.json + .well-known/agent-card.json for MCP servers, the ACP agent/ tree kept separate, CITATION.cff as version home, and the derivation clause that keeps discovery metadata generated, never hand-rotted. Use when creating a repo, sweeping a repo for standard conformance, adding an agent card or server.json, seeding .agents/, or deciding whether an absence is drift or correct. Trigger keywords: repo standard, agent card, server.json, .well-known, .agents seed, bloch shape, tier, derivation clause, conformance sweep.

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
    "skill_md_sha256": "f16c82133a20d36558b0ac739d9e41c847045380f7dd486f3bf84650f56ac4af"
  },
  "files": [
    {
      "digest": "sha256:f16c82133a20d36558b0ac739d9e41c847045380f7dd486f3bf84650f56ac4af",
      "size": 5884,
      "uri": "skill://local-repo-standard/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-repo-standard/flake.lock"
    },
    {
      "digest": "sha256:27ceadf0b571d80cf9ac6bcc347b46c225c2ed6f8e573ca6b4b89db662eafb33",
      "size": 806,
      "uri": "skill://local-repo-standard/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Apply the estate repo standard (adopted 2026-12-08): tiered per-repo file requirements — AGENTS.md and the Bloch .agents/ memory tree (base), server.json + .well-known/agent-card.json for MCP servers, the ACP agent/ tree kept separate, CITATION.cff as version home, and the derivation clause that keeps discovery metadata generated, never hand-rotted. Use when creating a repo, sweeping a repo for standard conformance, adding an agent card or server.json, seeding .agents/, or deciding whether an absence is drift or correct. Trigger keywords: repo standard, agent card, server.json, .well-known, .agents seed, bloch shape, tier, derivation clause, conformance sweep.",
    "name": "local-repo-standard"
  },
  "uri": "skill://local-repo-standard/SKILL.md"
}
```
