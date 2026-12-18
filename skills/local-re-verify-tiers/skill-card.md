# skill-card: local-re-verify-tiers

Verify a reimplementation against its original in risk-matched tiers: compared/excluded state lists written before comparing, bit-level comparison with ULP diagnosis, random draw-order diffing, checkpoint-digest determinism, fuzzing from real captured states, and real-save round trips — with compared-case counts so a test that checked nothing cannot pass. Use after any rebuilt slice (reader, mechanic, system) and before it lands. Trigger keywords: verify parity, bit-exact, bit exact, ULP, draw order, determinism check, fuzz from real states, save round trip, test tiers, compared cases.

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
    "skill_md_sha256": "dc0770d8cd29645066fe6bd0e47fe769d19c85f25dcbd81c27a4d7f1b78a0688"
  },
  "files": [
    {
      "digest": "sha256:dc0770d8cd29645066fe6bd0e47fe769d19c85f25dcbd81c27a4d7f1b78a0688",
      "size": 8293,
      "uri": "skill://local-re-verify-tiers/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-re-verify-tiers/flake.lock"
    },
    {
      "digest": "sha256:0bc1f646b71018277a9c558e7609b19273b041962f04696a27f8b90a5437587b",
      "size": 812,
      "uri": "skill://local-re-verify-tiers/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Verify a reimplementation against its original in risk-matched tiers: compared/excluded state lists written before comparing, bit-level comparison with ULP diagnosis, random draw-order diffing, checkpoint-digest determinism, fuzzing from real captured states, and real-save round trips — with compared-case counts so a test that checked nothing cannot pass. Use after any rebuilt slice (reader, mechanic, system) and before it lands. Trigger keywords: verify parity, bit-exact, bit exact, ULP, draw order, determinism check, fuzz from real states, save round trip, test tiers, compared cases.",
    "name": "local-re-verify-tiers"
  },
  "uri": "skill://local-re-verify-tiers/SKILL.md"
}
```
