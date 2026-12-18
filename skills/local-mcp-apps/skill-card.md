# skill-card: local-mcp-apps

Author MCP Apps surfaces (the io.modelcontextprotocol/ui extension, SEP-1865) on estate MCP servers, following the gunsmith pilot pattern of record: advertise the extension with mimeTypes ["text/html;profile=mcp-app"], enable resources, serve ONE ui:// surface per server rendered at read time from live data, link it from the backing tool's _meta.ui.resourceUri, keep the tool's text result byte-identical with or without the extension (structural degradation), CSP with no external origins and no host permissions, the modern-era guard fix for resources methods, and the two-session protocol proof as the acceptance gate. Reconciled 2026-12-09 against the primary sources (ext-apps Stable specification 2026-01-26 and the eleven sibling MCP repositories); see references/primary-sources.md. Use when adding, reviewing, or ruling fit for an Apps surface on any fleet MCP server, or when running a Phase-2 rollout lane. Trigger keywords: MCP Apps, SEP-1865, io.modelcontextprotocol/ui, ui://, mcp-app, census dashboard.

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
    "skill_md_sha256": "79db6ff3121204c1cc8d99b0e0626665a4c3b2de373efe4a770c8d363aebe6cb"
  },
  "files": [
    {
      "digest": "sha256:79db6ff3121204c1cc8d99b0e0626665a4c3b2de373efe4a770c8d363aebe6cb",
      "size": 23915,
      "uri": "skill://local-mcp-apps/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-apps/flake.lock"
    },
    {
      "digest": "sha256:1c15725336427de4d9f940502c99805ce7e4f34cf94978ad43d8e771f5dc7f06",
      "size": 1151,
      "uri": "skill://local-mcp-apps/flake.nix"
    },
    {
      "digest": "sha256:fde8f043e4689df73dd946a986e32d6505432ec3fe8cf7ea0bafb7782f168139",
      "size": 7412,
      "uri": "skill://local-mcp-apps/references/pilot-pattern.md"
    },
    {
      "digest": "sha256:cbe30e664b2956a5ba9ca9830281d1189656fe4b175604d94400c98ac29d63df",
      "size": 17165,
      "uri": "skill://local-mcp-apps/references/primary-sources.md"
    },
    {
      "digest": "sha256:b0ca3448a8b372f352f77654d39e13841b259180cf24f43a63471d9ca0070de2",
      "size": 4659,
      "uri": "skill://local-mcp-apps/references/protocol-proof.md"
    },
    {
      "digest": "sha256:c478d51a543a3c0340c39d87803295505ffb32a98560ad2ba976966f9a9212b7",
      "size": 852,
      "uri": "skill://local-mcp-apps/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Author MCP Apps surfaces (the io.modelcontextprotocol/ui extension, SEP-1865) on estate MCP servers, following the gunsmith pilot pattern of record: advertise the extension with mimeTypes [\"text/html;profile=mcp-app\"], enable resources, serve ONE ui:// surface per server rendered at read time from live data, link it from the backing tool's _meta.ui.resourceUri, keep the tool's text result byte-identical with or without the extension (structural degradation), CSP with no external origins and no host permissions, the modern-era guard fix for resources methods, and the two-session protocol proof as the acceptance gate. Reconciled 2026-12-09 against the primary sources (ext-apps Stable specification 2026-01-26 and the eleven sibling MCP repositories); see references/primary-sources.md. Use when adding, reviewing, or ruling fit for an Apps surface on any fleet MCP server, or when running a Phase-2 rollout lane. Trigger keywords: MCP Apps, SEP-1865, io.modelcontextprotocol/ui, ui://, mcp-app, census dashboard.",
    "name": "local-mcp-apps"
  },
  "uri": "skill://local-mcp-apps/SKILL.md"
}
```
