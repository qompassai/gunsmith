# skill-card: local-kenney-sourcing

Source Kenney game-asset kits (kenney.nl — 2D sprites, 3D kits, UI, audio) with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and a kit becomes usable only when kenney_fetch.py confirms the CC0 assertion on that kit's OWN page, downloads that one kit through the site's own free-download flow, cross-checks the zip's bundled licence file, and writes a per-item terms ledger entry with the SHA-256. Use when the Owner wants coherent shippable kits for build-ahead trial titles (torogao/lumen/ardor) or meister example content. Kenney also hosts/sells non-CC0 content (the paid All-in-1 bundle, the Kenney logo) — never ship, download into a title tree, or catalogue a kit on the site-wide CC0 position alone.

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
    "skill_md_sha256": "9d646f66fa5a8e6c2ed8670685806ad1eeafecf007da92096701a61db1571355"
  },
  "files": [
    {
      "digest": "sha256:9d646f66fa5a8e6c2ed8670685806ad1eeafecf007da92096701a61db1571355",
      "size": 8123,
      "uri": "skill://local-kenney-sourcing/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-kenney-sourcing/flake.lock"
    },
    {
      "digest": "sha256:19ea0555bacffa2da6771495156a94fb76ddb97da8540ba504282a943d1c3538",
      "size": 957,
      "uri": "skill://local-kenney-sourcing/flake.nix"
    },
    {
      "digest": "sha256:c60a71042d3d8cf63c2b36adb8f2c8ea1a5dd7b0a233031610766355b4562d36",
      "size": 16827,
      "uri": "skill://local-kenney-sourcing/scripts/__pycache__/kenney_fetch.cpython-312.pyc"
    },
    {
      "digest": "sha256:3f429af7489b0a43a462d60700473ceff627a9dbac8fa3e811d9bb2b3d1b1af8",
      "size": 8601,
      "uri": "skill://local-kenney-sourcing/scripts/__pycache__/kenney_search.cpython-312.pyc"
    },
    {
      "digest": "sha256:5ddd95674da1beecb2c2c1bcc811c58ba449e67b7b33513acd5eaf181437f29a",
      "size": 14537,
      "uri": "skill://local-kenney-sourcing/scripts/kenney_fetch.py"
    },
    {
      "digest": "sha256:8b2c1dea894efbaa3b0a4aca42762c880021fe146a1d3136c15ab8cab5915acd",
      "size": 5869,
      "uri": "skill://local-kenney-sourcing/scripts/kenney_search.py"
    }
  ],
  "frontmatter": {
    "description": "Source Kenney game-asset kits (kenney.nl — 2D sprites, 3D kits, UI, audio) with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and a kit becomes usable only when kenney_fetch.py confirms the CC0 assertion on that kit's OWN page, downloads that one kit through the site's own free-download flow, cross-checks the zip's bundled licence file, and writes a per-item terms ledger entry with the SHA-256. Use when the Owner wants coherent shippable kits for build-ahead trial titles (torogao/lumen/ardor) or meister example content. Kenney also hosts/sells non-CC0 content (the paid All-in-1 bundle, the Kenney logo) — never ship, download into a title tree, or catalogue a kit on the site-wide CC0 position alone.",
    "name": "local-kenney-sourcing"
  },
  "uri": "skill://local-kenney-sourcing/SKILL.md"
}
```
