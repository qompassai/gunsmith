# skill-card: local-particle-dissolve

A surface breaks into grains around a brush point and reassembles when the brush leaves: area-weighted surface sampling (cumulative area table, barycentric placement, stable per-grain seeds) and ONE erosion function evaluated at rest positions, shared by the solid pass and the point pass, so the solid clips and the grains fade over the same threshold; picking always against the intact mesh. Estate form replaces the pointer with the engine's picking (cursor, gaze, timeline driver) and the live loop with a frozen exposure parameter. Use for inspect/specimen surfaces in 3D scene authoring, reveal and examination interactions, or any surface that should shed and regrow material. Trigger keywords: particle dissolve, surface sampling, erosion function, grains, specimen inspect, brush dissolve.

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
    "skill_md_sha256": "6360fee22a7f9a4882710c65716e794128d18b4eadaa6de6366bbd57912e1fda"
  },
  "files": [
    {
      "digest": "sha256:6360fee22a7f9a4882710c65716e794128d18b4eadaa6de6366bbd57912e1fda",
      "size": 6734,
      "uri": "skill://local-particle-dissolve/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-particle-dissolve/flake.lock"
    },
    {
      "digest": "sha256:c6e669da0a3fa297792811a94f2010958ce3c4f96d34d8adc605c5fec5263779",
      "size": 818,
      "uri": "skill://local-particle-dissolve/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "A surface breaks into grains around a brush point and reassembles when the brush leaves: area-weighted surface sampling (cumulative area table, barycentric placement, stable per-grain seeds) and ONE erosion function evaluated at rest positions, shared by the solid pass and the point pass, so the solid clips and the grains fade over the same threshold; picking always against the intact mesh. Estate form replaces the pointer with the engine's picking (cursor, gaze, timeline driver) and the live loop with a frozen exposure parameter. Use for inspect/specimen surfaces in 3D scene authoring, reveal and examination interactions, or any surface that should shed and regrow material. Trigger keywords: particle dissolve, surface sampling, erosion function, grains, specimen inspect, brush dissolve.",
    "name": "local-particle-dissolve"
  },
  "uri": "skill://local-particle-dissolve/SKILL.md"
}
```
