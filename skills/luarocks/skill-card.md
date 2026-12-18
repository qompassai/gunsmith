# skill-card: luarocks

Upload and manage LuaRocks packages on luarocks.org using the Owner's stored API key via the custom.luarocks connector: pack, upload (moonrocks protocol), and verify public listings. Use when asked to publish, upload, or check rocks on luarocks.org.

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
    "skill_md_sha256": "9938e7593484336492edc723cbae84e92ca60679695631a71e090b06d317e01a"
  },
  "files": [
    {
      "digest": "sha256:9938e7593484336492edc723cbae84e92ca60679695631a71e090b06d317e01a",
      "size": 4555,
      "uri": "skill://luarocks/SKILL.md"
    },
    {
      "digest": "sha256:4f741537cadd71a06efa380abd9230eba41947683bc942c27fe22732281c4bc9",
      "size": 5963,
      "uri": "skill://luarocks/bin/upload.py"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://luarocks/flake.lock"
    },
    {
      "digest": "sha256:031f6a6dab2abccb3016a75d2b4291073eafe3e534cc8147318408d1ddc8754b",
      "size": 1162,
      "uri": "skill://luarocks/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Upload and manage LuaRocks packages on luarocks.org using the Owner's stored API key via the custom.luarocks connector: pack, upload (moonrocks protocol), and verify public listings. Use when asked to publish, upload, or check rocks on luarocks.org.",
    "name": "luarocks"
  },
  "uri": "skill://luarocks/SKILL.md"
}
```
