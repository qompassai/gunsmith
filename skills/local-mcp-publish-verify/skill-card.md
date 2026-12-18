# skill-card: local-mcp-publish-verify

Verify that every published surface of an estate MCP agrees on name and version before a release is called landed, covering crates, the MCP Registry, agent cards, server.json and the installed binary.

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
    "skill_md_sha256": "4a023398076af74bffb48c29a936a3c03fa6669482a5c417b0905da9fa2fd148"
  },
  "files": [
    {
      "digest": "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
      "size": 0,
      "uri": "skill://local-mcp-publish-verify/.write-lock"
    },
    {
      "digest": "sha256:4a023398076af74bffb48c29a936a3c03fa6669482a5c417b0905da9fa2fd148",
      "size": 11355,
      "uri": "skill://local-mcp-publish-verify/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-publish-verify/flake.lock"
    },
    {
      "digest": "sha256:310d5a85ea58252104c859f79f0d7901119d970d2748d23cd6e092c9864b039e",
      "size": 1058,
      "uri": "skill://local-mcp-publish-verify/flake.nix"
    },
    {
      "digest": "sha256:420061d04033ada4233f212349b7a748289a6bc9ea4ea8ab0b30569bf6e65077",
      "size": 2664,
      "uri": "skill://local-mcp-publish-verify/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Verify that every published surface of an estate MCP agrees on name and version before a release is called landed, covering crates, the MCP Registry, agent cards, server.json and the installed binary.",
    "name": "local-mcp-publish-verify"
  },
  "uri": "skill://local-mcp-publish-verify/SKILL.md"
}
```
