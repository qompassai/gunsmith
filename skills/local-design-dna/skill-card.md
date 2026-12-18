# skill-card: local-design-dna

Quantified design identity for estate surfaces: capture a reference design as a three-layer JSON profile (measurable tokens, qualitative style, special-rendering effects), measure its colours deterministically instead of estimating them by eye, generate against the profile, and close the loop with a numeric verify gate (per-colour delta E, coverage-weighted mean, coverage drift) that passes or fails the build before any human eye is asked to judge fidelity. Use when a bespoke or lumen surface must match a reference design, when a style must be carried across surfaces as data, or when "does it look right" needs a number. Trigger keywords: design DNA, design profile JSON, measured palette, delta E verify, colour fidelity gate, tokens from reference.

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
    "skill_md_sha256": "a2dd878c60ab9828830f4526fd11e43288f78a465ed5f95c56814dec06dbe91d"
  },
  "files": [
    {
      "digest": "sha256:a2dd878c60ab9828830f4526fd11e43288f78a465ed5f95c56814dec06dbe91d",
      "size": 10912,
      "uri": "skill://local-design-dna/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-design-dna/flake.lock"
    },
    {
      "digest": "sha256:6242812bbffe2b4ed24e84d39103429e4cd1c866cc2f27bc8e4f79ed8a59d9b6",
      "size": 797,
      "uri": "skill://local-design-dna/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Quantified design identity for estate surfaces: capture a reference design as a three-layer JSON profile (measurable tokens, qualitative style, special-rendering effects), measure its colours deterministically instead of estimating them by eye, generate against the profile, and close the loop with a numeric verify gate (per-colour delta E, coverage-weighted mean, coverage drift) that passes or fails the build before any human eye is asked to judge fidelity. Use when a bespoke or lumen surface must match a reference design, when a style must be carried across surfaces as data, or when \"does it look right\" needs a number. Trigger keywords: design DNA, design profile JSON, measured palette, delta E verify, colour fidelity gate, tokens from reference.",
    "name": "local-design-dna"
  },
  "uri": "skill://local-design-dna/SKILL.md"
}
```
