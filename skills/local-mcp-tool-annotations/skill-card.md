# skill-card: local-mcp-tool-annotations

Profile and cure MCP tool annotations on estate MCP servers: the four hints (readOnlyHint, destructiveHint, idempotentHint, openWorldHint) with their spec meanings and defaults when omitted (readOnly false, destructive true, idempotent false, openWorld true — so an unannotated pure read presents as a destructive open-world write), deriving each tool's true profile from its handler (filesystem writes and overwrites, network reach, repeat-call effects), the fleet failure shapes (blanket write profiles marking deletes non-destructive, posture formulas whose idempotent rule degenerates, read-only tools that write), and the standing caveat that annotations are hints, never guarantees. Use when annotating MCP tools, auditing or curing a server's annotation profile, writing a capability doc's §3 table, or reviewing tools/list annotation output. Trigger keywords: annotate MCP tools, tool annotations, readOnlyHint, destructiveHint, idempotentHint, openWorldHint, ToolAnnotations, annotation profile, spec defaults.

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
    "skill_md_sha256": "9fca5e901629ef9a9f10bd51093168198d919c48893f7db5d3aca86485a9d92c"
  },
  "files": [
    {
      "digest": "sha256:9fca5e901629ef9a9f10bd51093168198d919c48893f7db5d3aca86485a9d92c",
      "size": 12986,
      "uri": "skill://local-mcp-tool-annotations/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-tool-annotations/flake.lock"
    },
    {
      "digest": "sha256:e92515c0e44f624af0f69751db9ece360b81395cde4afc5303e98633a622a215",
      "size": 827,
      "uri": "skill://local-mcp-tool-annotations/flake.nix"
    },
    {
      "digest": "sha256:2081e61414af7e845edd7fd99bcdc41ada8cb8bff1e1a636708e924c78e8a1c7",
      "size": 5215,
      "uri": "skill://local-mcp-tool-annotations/references/fleet-failure-shapes.md"
    },
    {
      "digest": "sha256:c3f4c8772ade1da8ebf991b2e39436827d74de097948776b5158cd8569860cf2",
      "size": 939,
      "uri": "skill://local-mcp-tool-annotations/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Profile and cure MCP tool annotations on estate MCP servers: the four hints (readOnlyHint, destructiveHint, idempotentHint, openWorldHint) with their spec meanings and defaults when omitted (readOnly false, destructive true, idempotent false, openWorld true — so an unannotated pure read presents as a destructive open-world write), deriving each tool's true profile from its handler (filesystem writes and overwrites, network reach, repeat-call effects), the fleet failure shapes (blanket write profiles marking deletes non-destructive, posture formulas whose idempotent rule degenerates, read-only tools that write), and the standing caveat that annotations are hints, never guarantees. Use when annotating MCP tools, auditing or curing a server's annotation profile, writing a capability doc's §3 table, or reviewing tools/list annotation output. Trigger keywords: annotate MCP tools, tool annotations, readOnlyHint, destructiveHint, idempotentHint, openWorldHint, ToolAnnotations, annotation profile, spec defaults.",
    "license": "Apache-2.0",
    "name": "local-mcp-tool-annotations"
  },
  "uri": "skill://local-mcp-tool-annotations/SKILL.md"
}
```
