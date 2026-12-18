# skill-card: local-polyhaven-sourcing

Source CC0 HDRIs, PBR textures, and 3D models from Poly Haven by per-asset ingest through the official API: search the catalogue for a named need (results are UNVERIFIED-CLAIM leads), then fetch ONE selected asset through a fail-closed gate that confirms the CC0 assertion on the asset's own page, downloads via dl.polyhaven.org, checks MD5 against the API and records SHA-256 in a per-item terms ledger. Use when the Owner or a lane needs environment lighting, ground/surface textures, or prop models for torogao/lumen environments or trial titles. NEVER bulk-download or mirror the catalogue — Poly Haven's site terms bar scraping/data-mining even though the assets are CC0; per-asset ingest is the only shape this skill offers.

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
    "skill_md_sha256": "a85adc9587204a2c0fe7e781e28ffcda256b1250200ac6cd8a3c384cc7d8d541"
  },
  "files": [
    {
      "digest": "sha256:a85adc9587204a2c0fe7e781e28ffcda256b1250200ac6cd8a3c384cc7d8d541",
      "size": 8066,
      "uri": "skill://local-polyhaven-sourcing/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-polyhaven-sourcing/flake.lock"
    },
    {
      "digest": "sha256:d28a9b7f5a03ef89baa6077c7da82436c7f0a664c20587993de339000406b281",
      "size": 966,
      "uri": "skill://local-polyhaven-sourcing/flake.nix"
    },
    {
      "digest": "sha256:c2d46629b77e72fd18cf0180e1f72aa5322f9d1cd08359318968a9947c254321",
      "size": 9689,
      "uri": "skill://local-polyhaven-sourcing/scripts/polyhaven_fetch.py"
    },
    {
      "digest": "sha256:e710f8ef46f7d9685bdbfb2583bb9dcf4c12be33a76395a37219a96ebe475002",
      "size": 3840,
      "uri": "skill://local-polyhaven-sourcing/scripts/polyhaven_search.py"
    }
  ],
  "frontmatter": {
    "description": "Source CC0 HDRIs, PBR textures, and 3D models from Poly Haven by per-asset ingest through the official API: search the catalogue for a named need (results are UNVERIFIED-CLAIM leads), then fetch ONE selected asset through a fail-closed gate that confirms the CC0 assertion on the asset's own page, downloads via dl.polyhaven.org, checks MD5 against the API and records SHA-256 in a per-item terms ledger. Use when the Owner or a lane needs environment lighting, ground/surface textures, or prop models for torogao/lumen environments or trial titles. NEVER bulk-download or mirror the catalogue — Poly Haven's site terms bar scraping/data-mining even though the assets are CC0; per-asset ingest is the only shape this skill offers.",
    "name": "local-polyhaven-sourcing"
  },
  "uri": "skill://local-polyhaven-sourcing/SKILL.md"
}
```
