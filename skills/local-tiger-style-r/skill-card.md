# skill-card: local-tiger-style-r

Write or review R code in the Owner's Tiger Style: safety-first R standard with explicit contracts, bounded vectorised work, and disciplined handling of NA, recycling, and lazy evaluation. Use when writing, regenerating, refactoring, reviewing, or debugging R - especially analysis scripts, data pipelines, and packages. Toolchain pairing: air for LSP and formatting (Posit's air is both the R language server and formatter; Diver's LANG_TODO names air, and Diver catalogues air plus the styler package as formatters), vscDebugger for DAP debugging (attach-only), no linter is catalogued for R in Diver. Covers contract-first function design with explicit shape checks, NA/NaN/NULL absence discipline, recycling and drop traps, vapply over sapply, environment and search-path hygiene, seed discipline, and half-adversarial test splits. Trigger keywords: NA, recycling, vapply, data.frame, stopifnot, Rscript, air format, lazy evaluation. See references/TIGER_STYLE_R.md for the full guide.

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
    "skill_md_sha256": "31eda1f31d54a1992e8350281f4afe0c982a5247884218604940b20660c33c3f"
  },
  "files": [
    {
      "digest": "sha256:31eda1f31d54a1992e8350281f4afe0c982a5247884218604940b20660c33c3f",
      "size": 7741,
      "uri": "skill://local-tiger-style-r/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-r/flake.lock"
    },
    {
      "digest": "sha256:0f3ab5c29320389deec3d050366c00cab6077eaf2362741111aa8b9b290bb46f",
      "size": 1103,
      "uri": "skill://local-tiger-style-r/flake.nix"
    },
    {
      "digest": "sha256:2cd5866ff4abfbbd457ccabf50dd295a7906d04bfc57aa161a25ff934f319aa1",
      "size": 20189,
      "uri": "skill://local-tiger-style-r/references/TIGER_STYLE_R.md"
    },
    {
      "digest": "sha256:2b5a931337d5e6de637f6ee008086cca7b7dac0c74b499a87ebfcdf88af5f952",
      "size": 5142,
      "uri": "skill://local-tiger-style-r/references/toolchain-packages-and-sources.md"
    },
    {
      "digest": "sha256:1753a29015cb94b57373074a9d60d9ba29ef8a9f543cca548c9bea0bce0b2290",
      "size": 6708,
      "uri": "skill://local-tiger-style-r/references/worked-traps-and-reference-module.md"
    },
    {
      "digest": "sha256:a51d2203ae5277fdba0a1dc5c881403a313dd98c0bdb349793e806363f587097",
      "size": 1238,
      "uri": "skill://local-tiger-style-r/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review R code in the Owner's Tiger Style: safety-first R standard with explicit contracts, bounded vectorised work, and disciplined handling of NA, recycling, and lazy evaluation. Use when writing, regenerating, refactoring, reviewing, or debugging R - especially analysis scripts, data pipelines, and packages. Toolchain pairing: air for LSP and formatting (Posit's air is both the R language server and formatter; Diver's LANG_TODO names air, and Diver catalogues air plus the styler package as formatters), vscDebugger for DAP debugging (attach-only), no linter is catalogued for R in Diver. Covers contract-first function design with explicit shape checks, NA/NaN/NULL absence discipline, recycling and drop traps, vapply over sapply, environment and search-path hygiene, seed discipline, and half-adversarial test splits. Trigger keywords: NA, recycling, vapply, data.frame, stopifnot, Rscript, air format, lazy evaluation. See references/TIGER_STYLE_R.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-r"
  },
  "uri": "skill://local-tiger-style-r/SKILL.md"
}
```
