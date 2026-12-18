# skill-card: local-mcp-contract-testing

Validate an MCP server's tool surface as a contract: probe the live server, diff its tools/list against the declared surface (server.json, registry record, census entry), check declared-vs-detected access, and grade the release on a stated basis. Use when a server is built, released, published, or suspected of drift; when the conformance census is updated; or when a downstream failure smells like a schema problem. Do NOT use for general code review or for probing third-party servers we do not operate.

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
    "skill_md_sha256": "674418ff78325d0aa9ed5156b579a3e0a43c84c002f973779a455adf5972a0df"
  },
  "files": [
    {
      "digest": "sha256:674418ff78325d0aa9ed5156b579a3e0a43c84c002f973779a455adf5972a0df",
      "size": 5459,
      "uri": "skill://local-mcp-contract-testing/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-contract-testing/flake.lock"
    },
    {
      "digest": "sha256:cd4cd54413383c8220cf1c65a463e2ddc88b85ba92886ae293ab4e9311443516",
      "size": 827,
      "uri": "skill://local-mcp-contract-testing/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Validate an MCP server's tool surface as a contract: probe the live server, diff its tools/list against the declared surface (server.json, registry record, census entry), check declared-vs-detected access, and grade the release on a stated basis. Use when a server is built, released, published, or suspected of drift; when the conformance census is updated; or when a downstream failure smells like a schema problem. Do NOT use for general code review or for probing third-party servers we do not operate.",
    "name": "local-mcp-contract-testing"
  },
  "uri": "skill://local-mcp-contract-testing/SKILL.md"
}
```
