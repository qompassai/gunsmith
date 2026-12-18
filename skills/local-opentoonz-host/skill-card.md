# skill-card: local-opentoonz-host

Run OpenToonz as a hosted engine for the estate: the host driver of record renders on the DISPLAY route by default (driver-managed private Xvfb, QT_QPA_PLATFORM=xcb, flock-serialised), with the legacy offscreen route only behind an explicit flag. Use when rendering a .tnz scene through the hosted route, when a hosted OpenToonz render comes back empty or segfaults, when landing a driver change, or when scoping an OpenToonz adaptation item. Trigger keywords: OpenToonz host, toonz_driver, tcomposer hosted render, offscreen segfault, Xvfb xcb render route, opentoonz adaptation.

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
    "skill_md_sha256": "339dfa8639ba5f8bad2be21ffa7a523f164ebda13800296dfa3bbbc65f2cd464"
  },
  "files": [
    {
      "digest": "sha256:339dfa8639ba5f8bad2be21ffa7a523f164ebda13800296dfa3bbbc65f2cd464",
      "size": 9192,
      "uri": "skill://local-opentoonz-host/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-opentoonz-host/flake.lock"
    },
    {
      "digest": "sha256:3bc1534812b3a7818a506b7d7b9d3016f38866134d2f5cd810bc40cea46b688f",
      "size": 936,
      "uri": "skill://local-opentoonz-host/flake.nix"
    },
    {
      "digest": "sha256:7550a186d95f46a1372a2959a5e869a63e2af19d136bf9b5e090f929f9ce72df",
      "size": 1092,
      "uri": "skill://local-opentoonz-host/references/SOURCES.md"
    }
  ],
  "frontmatter": {
    "description": "Run OpenToonz as a hosted engine for the estate: the host driver of record renders on the DISPLAY route by default (driver-managed private Xvfb, QT_QPA_PLATFORM=xcb, flock-serialised), with the legacy offscreen route only behind an explicit flag. Use when rendering a .tnz scene through the hosted route, when a hosted OpenToonz render comes back empty or segfaults, when landing a driver change, or when scoping an OpenToonz adaptation item. Trigger keywords: OpenToonz host, toonz_driver, tcomposer hosted render, offscreen segfault, Xvfb xcb render route, opentoonz adaptation.",
    "name": "local-opentoonz-host"
  },
  "uri": "skill://local-opentoonz-host/SKILL.md"
}
```
