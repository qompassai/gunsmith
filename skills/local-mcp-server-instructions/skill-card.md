# skill-card: local-mcp-server-instructions

Author and wire the MCP server `instructions` string on estate MCP servers: front-load the single most important rule into a self-sufficient first line of at most 250 chars, keep the whole string at or under the 2,048-char client truncation ceiling, plain prose for purpose and short imperative lines for rules, call rules paired with skip rules, embed the text with include_str! from src/instructions.md and set it in get_info, and ship the limits test (non-empty / total ≤2,048 / first line ≤250 / no nonexistent tool names). Use when wiring MCP instructions, drafting or redrafting a server's instructions string, fixing an over-limit or single-line instructions string, or reviewing a capability doc's §1 draft. Trigger keywords: MCP instructions, server instructions, get_info instructions, wire MCP instructions, instructions.md, include_str!, 2048 chars, first line 250, Context7, deferred server.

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
    "skill_md_sha256": "6aee1f3831bb2d26e254e21d5fd07462bd4d50468e72307806ec34b7b397b30f"
  },
  "files": [
    {
      "digest": "sha256:6aee1f3831bb2d26e254e21d5fd07462bd4d50468e72307806ec34b7b397b30f",
      "size": 10277,
      "uri": "skill://local-mcp-server-instructions/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-server-instructions/flake.lock"
    },
    {
      "digest": "sha256:989bced1f04eee17b465178c774491b7d610aeea9e85b906ad8ec09d9a9db518",
      "size": 836,
      "uri": "skill://local-mcp-server-instructions/flake.nix"
    },
    {
      "digest": "sha256:1b687afe071647d62630d6c8362474417e1e160f5bff034793e883194d59b119",
      "size": 4450,
      "uri": "skill://local-mcp-server-instructions/references/shipped-limits-test.md"
    },
    {
      "digest": "sha256:8384d8e136caa49a8af1f72f3f1892bd1dc7c0bed67f893f353abb85f28e8c87",
      "size": 3513,
      "uri": "skill://local-mcp-server-instructions/references/survey-evidence.md"
    },
    {
      "digest": "sha256:3a719a1649440505842e454625ea12ce7cd1564eefc82f270d02c1b87bcdb50e",
      "size": 874,
      "uri": "skill://local-mcp-server-instructions/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Author and wire the MCP server `instructions` string on estate MCP servers: front-load the single most important rule into a self-sufficient first line of at most 250 chars, keep the whole string at or under the 2,048-char client truncation ceiling, plain prose for purpose and short imperative lines for rules, call rules paired with skip rules, embed the text with include_str! from src/instructions.md and set it in get_info, and ship the limits test (non-empty / total ≤2,048 / first line ≤250 / no nonexistent tool names). Use when wiring MCP instructions, drafting or redrafting a server's instructions string, fixing an over-limit or single-line instructions string, or reviewing a capability doc's §1 draft. Trigger keywords: MCP instructions, server instructions, get_info instructions, wire MCP instructions, instructions.md, include_str!, 2048 chars, first line 250, Context7, deferred server.",
    "license": "Apache-2.0",
    "name": "local-mcp-server-instructions"
  },
  "uri": "skill://local-mcp-server-instructions/SKILL.md"
}
```
