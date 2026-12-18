# skill-card: local-studio-gate-check

Run one named gate from the studio gate registry against an artifact, story, or phase transition. Always runs the deterministic layer first (existence, parsing, required sections, registry integrity, tests, evidence, domain grant, build) and only then the judgment layer, where a seated reviewer role reads the gate definition in its own context and returns a verdict in the fixed vocabulary. Use whenever any studio skill or the Owner calls for a gate by id ("run the pillars gate", "gate-check the phase transition", "is this story ready"), or at a phase transition under the project's process weight. Do NOT use to invent ad-hoc reviews — a review that matters becomes a registry gate first.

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
    "skill_md_sha256": "1600d51ae17ec395bf54bd6920459074a990942bebe77febf7124e583dd8c2ae"
  },
  "files": [
    {
      "digest": "sha256:1600d51ae17ec395bf54bd6920459074a990942bebe77febf7124e583dd8c2ae",
      "size": 5079,
      "uri": "skill://local-studio-gate-check/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-studio-gate-check/flake.lock"
    },
    {
      "digest": "sha256:e5d005fbd5ac811549921f2769065ff4e6296e4b8bc2c03b43afb849583bacb6",
      "size": 818,
      "uri": "skill://local-studio-gate-check/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Run one named gate from the studio gate registry against an artifact, story, or phase transition. Always runs the deterministic layer first (existence, parsing, required sections, registry integrity, tests, evidence, domain grant, build) and only then the judgment layer, where a seated reviewer role reads the gate definition in its own context and returns a verdict in the fixed vocabulary. Use whenever any studio skill or the Owner calls for a gate by id (\"run the pillars gate\", \"gate-check the phase transition\", \"is this story ready\"), or at a phase transition under the project's process weight. Do NOT use to invent ad-hoc reviews — a review that matters becomes a registry gate first.",
    "name": "local-studio-gate-check"
  },
  "uri": "skill://local-studio-gate-check/SKILL.md"
}
```
