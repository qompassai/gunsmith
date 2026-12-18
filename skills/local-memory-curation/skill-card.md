# skill-card: local-memory-curation

Curate the estate's durable memory: decide what earns long-term storage, promote validated findings from daily notes and inbox files into the curated record, propagate corrections so superseded claims stop being cited, and keep provenance on every promoted fact. Use when a work session produced decisions or findings worth keeping, when a correction lands, when daily notes are reviewed for promotion, or when a stored claim is challenged. Do NOT use to store secrets, transient status, or anything the user has asked to forget.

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
    "skill_md_sha256": "cc7f901d2de28b5566c2255410e7cf82c897ab394a2761065e42a27095ca689e"
  },
  "files": [
    {
      "digest": "sha256:cc7f901d2de28b5566c2255410e7cf82c897ab394a2761065e42a27095ca689e",
      "size": 5666,
      "uri": "skill://local-memory-curation/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-memory-curation/flake.lock"
    },
    {
      "digest": "sha256:e3cabd2273635fa7fc0b1bab8cd687716eddffbc8dd40366190f865f1e0948e1",
      "size": 812,
      "uri": "skill://local-memory-curation/flake.nix"
    },
    {
      "digest": "sha256:aa0cdc5fb2d9df054a7945f62d936729e2b5034fbd4f10ca97db810e173c5e8a",
      "size": 3760,
      "uri": "skill://local-memory-curation/references/TWO-PASS-REVIEW.md"
    }
  ],
  "frontmatter": {
    "description": "Curate the estate's durable memory: decide what earns long-term storage, promote validated findings from daily notes and inbox files into the curated record, propagate corrections so superseded claims stop being cited, and keep provenance on every promoted fact. Use when a work session produced decisions or findings worth keeping, when a correction lands, when daily notes are reviewed for promotion, or when a stored claim is challenged. Do NOT use to store secrets, transient status, or anything the user has asked to forget.",
    "name": "local-memory-curation"
  },
  "uri": "skill://local-memory-curation/SKILL.md"
}
```
