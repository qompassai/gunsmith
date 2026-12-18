# skill-card: local-openverse-sourcing

Source openly licensed media (images and audio) through Openverse with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and an item becomes usable only when openverse_verify.py confirms the licence on the work's own page at the source provider and writes a per-item terms ledger entry. Use when the Owner wants reference photos, textures, trailer stills, or affirmatively licensed SFX/music discovered beside torori. Openverse does NOT verify licensing itself — never ship, download into a title tree, or catalogue anything on an Openverse claim alone. No video exists in Openverse; audio is thin (Wikimedia Commons, Jamendo, Freesound only).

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
    "skill_md_sha256": "3266cf9db2f82ef24b9bb06549822e8a72a63376c1ad5286d7c2db52413d3f6a"
  },
  "files": [
    {
      "digest": "sha256:3266cf9db2f82ef24b9bb06549822e8a72a63376c1ad5286d7c2db52413d3f6a",
      "size": 9138,
      "uri": "skill://local-openverse-sourcing/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-openverse-sourcing/flake.lock"
    },
    {
      "digest": "sha256:5022b84952ac449f04e27d00bd4e58becc913270044b122310ca8a2f1048d552",
      "size": 966,
      "uri": "skill://local-openverse-sourcing/flake.nix"
    },
    {
      "digest": "sha256:5e4794f02407b4b14a1346855e7ed5c4940b61148d1336956b044393ded386e4",
      "size": 5508,
      "uri": "skill://local-openverse-sourcing/scripts/openverse_search.py"
    },
    {
      "digest": "sha256:1b2c316e94b3f8d2c449ea1935bf7e6ab4f7271367e80d53c6eb380bee1996d3",
      "size": 7530,
      "uri": "skill://local-openverse-sourcing/scripts/openverse_verify.py"
    }
  ],
  "frontmatter": {
    "description": "Source openly licensed media (images and audio) through Openverse with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and an item becomes usable only when openverse_verify.py confirms the licence on the work's own page at the source provider and writes a per-item terms ledger entry. Use when the Owner wants reference photos, textures, trailer stills, or affirmatively licensed SFX/music discovered beside torori. Openverse does NOT verify licensing itself — never ship, download into a title tree, or catalogue anything on an Openverse claim alone. No video exists in Openverse; audio is thin (Wikimedia Commons, Jamendo, Freesound only).",
    "name": "local-openverse-sourcing"
  },
  "uri": "skill://local-openverse-sourcing/SKILL.md"
}
```
