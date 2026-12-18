# skill-card: local-slint

Work on Slint 1.19.1 user interfaces in the estate shape: Slint is the estate's one game face, and every Slint surface follows the core/surface split — a framework-free deterministic core crate, and a surface crate that alone depends on Slint, pins slint and slint-build at =1.19.1, compiles its .slint window through build.rs, and binds core state to the generated component through properties (core to surface) and callbacks (surface to core). Covers the .slint language essentials, the generated-code Rust API, the build integration, the Royalty-free-2.0 licence duties, and the checked procedures for creating a game shell from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Slint UI, a .slint file, a build.rs using slint-build, or a game shell for torogao, lumen, or any estate title. Trigger keywords: slint, .slint, slint-build, game shell, game face, include_modules, AboutSlint, royalty-free.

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
    "skill_md_sha256": "9a8df8af73222785d56014cbd90d6f945b0880c03e892bc4a90db0aed2d1c798"
  },
  "files": [
    {
      "digest": "sha256:9a8df8af73222785d56014cbd90d6f945b0880c03e892bc4a90db0aed2d1c798",
      "size": 10252,
      "uri": "skill://local-slint/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-slint/flake.lock"
    },
    {
      "digest": "sha256:a151e7c9aeb5695cd371af2cff13ee25aa8278612cd29c998ee25375b0db15c6",
      "size": 1184,
      "uri": "skill://local-slint/flake.nix"
    },
    {
      "digest": "sha256:85806dacf051201951623c3f418ef8840ab69dee0214d6ca2a46f7ab30220c13",
      "size": 9146,
      "uri": "skill://local-slint/references/docs-digest.md"
    },
    {
      "digest": "sha256:a39d1b66cb8e5896a6477f53dfef46e50f7acb66521da4a9990ded96859f6463",
      "size": 860,
      "uri": "skill://local-slint/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Slint 1.19.1 user interfaces in the estate shape: Slint is the estate's one game face, and every Slint surface follows the core/surface split — a framework-free deterministic core crate, and a surface crate that alone depends on Slint, pins slint and slint-build at =1.19.1, compiles its .slint window through build.rs, and binds core state to the generated component through properties (core to surface) and callbacks (surface to core). Covers the .slint language essentials, the generated-code Rust API, the build integration, the Royalty-free-2.0 licence duties, and the checked procedures for creating a game shell from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Slint UI, a .slint file, a build.rs using slint-build, or a game shell for torogao, lumen, or any estate title. Trigger keywords: slint, .slint, slint-build, game shell, game face, include_modules, AboutSlint, royalty-free.",
    "name": "local-slint"
  },
  "uri": "skill://local-slint/SKILL.md"
}
```
