# skill-card: local-mcp-extensions

The umbrella discipline for the MCP extension domains that do not stand alone as skills: Server Cards (SEP-2127, experimental), Events in poll mode, the ext-auth shapes (Enterprise-Managed Authorization and OAuth Client Credentials with JWT-assertion shape, Stable 2026-07-28; experimental DPoP and Workload Identity Federation), MCPB packaging (.mcpb zip + manifest.json, server.type "binary" for estate Rust servers), and the experimental vocabulary notes (trust/action annotations converging with verification.tool_classes, interceptors SEP-2624, variants SEP-2053 track-only). Carries the family standing rule (adoption additive; conversion only after a recorded trial-and-compare) and the family map across local-mcp-apps, local-mcp-tasks and local-mcp-skills. Use when a lane meets one of these domains or rules whether a domain graduates to its own skill. Trigger keywords: MCP extensions, Server Card, SEP-2127, MCPB, ext-auth, tool annotations, interceptors, variants, events poll mode.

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
    "skill_md_sha256": "3304cdcb6cd7f88a45348da507edd6b280eb150ddff9762e4f4893dadb341b1f"
  },
  "files": [
    {
      "digest": "sha256:3304cdcb6cd7f88a45348da507edd6b280eb150ddff9762e4f4893dadb341b1f",
      "size": 11263,
      "uri": "skill://local-mcp-extensions/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-extensions/flake.lock"
    },
    {
      "digest": "sha256:42dd967a7fe70d71560d5b70464fc936e8c620b9c871dea99fac02f41b8b847c",
      "size": 914,
      "uri": "skill://local-mcp-extensions/flake.nix"
    },
    {
      "digest": "sha256:8129f5b9f524ae4c1f457261b1c539a15dc41c32052e57fd95bb57ca863721c0",
      "size": 3091,
      "uri": "skill://local-mcp-extensions/references/auth-shapes.md"
    },
    {
      "digest": "sha256:b9452e79cba60f1351ce887f0d5f6774ebcd507169c8600418bf08816ed05e0f",
      "size": 2005,
      "uri": "skill://local-mcp-extensions/references/events.md"
    },
    {
      "digest": "sha256:6794b0b07fabd1ef98f98625022bd2d66a49719bb153fc4bd64434b486979731",
      "size": 3293,
      "uri": "skill://local-mcp-extensions/references/experimental-vocabulary.md"
    },
    {
      "digest": "sha256:591e279cf6e91be2b70627e9ffc0dddb388638ffa98ecca57e3b33c36b8ca125",
      "size": 2021,
      "uri": "skill://local-mcp-extensions/references/mcpb-packaging.md"
    },
    {
      "digest": "sha256:b1db71b23d11e6fb89a44e8355fb32d21d5a4634b46cc72161d9b5759a83e135",
      "size": 1963,
      "uri": "skill://local-mcp-extensions/references/server-cards.md"
    },
    {
      "digest": "sha256:0e7c3d6d9509c56650f1f3ac4a80525cc466d648ff4eaae2b4a47f6b784a6e93",
      "size": 1191,
      "uri": "skill://local-mcp-extensions/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "The umbrella discipline for the MCP extension domains that do not stand alone as skills: Server Cards (SEP-2127, experimental), Events in poll mode, the ext-auth shapes (Enterprise-Managed Authorization and OAuth Client Credentials with JWT-assertion shape, Stable 2026-07-28; experimental DPoP and Workload Identity Federation), MCPB packaging (.mcpb zip + manifest.json, server.type \"binary\" for estate Rust servers), and the experimental vocabulary notes (trust/action annotations converging with verification.tool_classes, interceptors SEP-2624, variants SEP-2053 track-only). Carries the family standing rule (adoption additive; conversion only after a recorded trial-and-compare) and the family map across local-mcp-apps, local-mcp-tasks and local-mcp-skills. Use when a lane meets one of these domains or rules whether a domain graduates to its own skill. Trigger keywords: MCP extensions, Server Card, SEP-2127, MCPB, ext-auth, tool annotations, interceptors, variants, events poll mode.",
    "name": "local-mcp-extensions"
  },
  "uri": "skill://local-mcp-extensions/SKILL.md"
}
```
