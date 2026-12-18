# skill-card: local-mcp-lifecycle

Take an estate MCP server from intake to a landed, probed, card-agreeing, registry-published release: enrolment and repo standard; estate-shape build; install; live probe and contract diff; Agent Card agreement; registry, catalogue, and client-config publication; landing verification. Trigger when building, landing, releasing, probing, enrolling, or bringing a new or changed MCP server into the fleet; when a server's tools, card, server.json, registry entry, or client configs disagree; or when the request is vague — "the new server needs checking", "get this MCP ready", "make the fleet see it".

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
    "skill_md_sha256": "7996bee9068f59ccbbc884d666abb6930b51426787f03187ca3cebf390292ec3"
  },
  "files": [
    {
      "digest": "sha256:7996bee9068f59ccbbc884d666abb6930b51426787f03187ca3cebf390292ec3",
      "size": 13591,
      "uri": "skill://local-mcp-lifecycle/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-lifecycle/flake.lock"
    },
    {
      "digest": "sha256:a40ce442de27a317b7e0fb83b07dd0d6c92ccde1bf1fd6edc785a00e2520e2d6",
      "size": 930,
      "uri": "skill://local-mcp-lifecycle/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Take an estate MCP server from intake to a landed, probed, card-agreeing, registry-published release: enrolment and repo standard; estate-shape build; install; live probe and contract diff; Agent Card agreement; registry, catalogue, and client-config publication; landing verification. Trigger when building, landing, releasing, probing, enrolling, or bringing a new or changed MCP server into the fleet; when a server's tools, card, server.json, registry entry, or client configs disagree; or when the request is vague — \"the new server needs checking\", \"get this MCP ready\", \"make the fleet see it\".",
    "name": "local-mcp-lifecycle"
  },
  "uri": "skill://local-mcp-lifecycle/SKILL.md"
}
```
