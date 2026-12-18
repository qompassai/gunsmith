# skill-card: local-mcp-skills

Serve Agent Skills over MCP (the io.modelcontextprotocol/skills extension, SEP-2640, Final SEP at Beta lifecycle stage): skills as resources under skill:// URIs, enumeration via skills/list, fetch via skills/get, optional directory reads via resources/directory/read, per-file SHA-256 digests in sha256:{hex} form, verbatim-frontmatter manifest entries, and the identity rule that a served skill is identified by the pair server-identity + URI, never the URI alone. This is the authoring skill for the registry T2 serving build. Use when building, reviewing, or ruling fit for skills-serving on any fleet MCP server. Trigger keywords: Skills over MCP, SEP-2640, io.modelcontextprotocol/skills, skill://, skills/list, skills/get, serve skills, registry T2.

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
    "skill_md_sha256": "00724e2b7dfbb27db710ede3fcc49ed9e7e3ec7f7d6c70d763a5a992f8fb343c"
  },
  "files": [
    {
      "digest": "sha256:00724e2b7dfbb27db710ede3fcc49ed9e7e3ec7f7d6c70d763a5a992f8fb343c",
      "size": 14470,
      "uri": "skill://local-mcp-skills/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-skills/flake.lock"
    },
    {
      "digest": "sha256:894ce6c51819b8bf35ad37d70a8afc51ceeb2602663b47e0936d59412b41c92d",
      "size": 1051,
      "uri": "skill://local-mcp-skills/flake.nix"
    },
    {
      "digest": "sha256:9cb978f82f6b57fdb89980cfcf55a6ae0d587d9dba9890d3a128a6ee4061cef6",
      "size": 3085,
      "uri": "skill://local-mcp-skills/references/conformance-skills.md"
    },
    {
      "digest": "sha256:e395b0e74bd408305ac09d39120b624177dfa373c239eb371334ab04f03841ff",
      "size": 2915,
      "uri": "skill://local-mcp-skills/references/serving-pattern.md"
    },
    {
      "digest": "sha256:779da867d2b8bdd8ade72cf81643e9ac9fc93b6293d70d02e69df8c124e31d9f",
      "size": 889,
      "uri": "skill://local-mcp-skills/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Serve Agent Skills over MCP (the io.modelcontextprotocol/skills extension, SEP-2640, Final SEP at Beta lifecycle stage): skills as resources under skill:// URIs, enumeration via skills/list, fetch via skills/get, optional directory reads via resources/directory/read, per-file SHA-256 digests in sha256:{hex} form, verbatim-frontmatter manifest entries, and the identity rule that a served skill is identified by the pair server-identity + URI, never the URI alone. This is the authoring skill for the registry T2 serving build. Use when building, reviewing, or ruling fit for skills-serving on any fleet MCP server. Trigger keywords: Skills over MCP, SEP-2640, io.modelcontextprotocol/skills, skill://, skills/list, skills/get, serve skills, registry T2.",
    "name": "local-mcp-skills"
  },
  "uri": "skill://local-mcp-skills/SKILL.md"
}
```
