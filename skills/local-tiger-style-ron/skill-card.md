# skill-card: local-tiger-style-ron

Write or review RON (Rusty Object Notation) documents and their Rust loaders in the Owner's Tiger Style: safety-first standard treating RON as a typed contract format for the Serde data model, with schema-first discipline, bounded parsing, and deterministic emission. Use when writing, regenerating, reviewing, or debugging .ron configuration files, game/engine data, fixtures, or the Rust code that loads them. Toolchain pairing: ron-lsp for LSP (diagnostics, hover, completion); no formatter is catalogued in Diver for RON - canonical formatting is the ron crate's PrettyConfig output; no DAP - a data format has no debugger. Covers explicit struct names and field names over positional guessing, missing-vs-None-vs-default discipline, extension flags (implicit_some, unwrap_newtypes) as named contract decisions, duplicate-key and trailing-content rejection, bounded input sizes and nesting depth, and half-adversarial test splits. Trigger keywords: RON, Rusty Object Notation, ron crate, PrettyConfig, implicit_some.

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
    "skill_md_sha256": "82155e9a081b3defcc8fa15221767fa22b7151f32c16899f558b03b57c62d23c"
  },
  "files": [
    {
      "digest": "sha256:82155e9a081b3defcc8fa15221767fa22b7151f32c16899f558b03b57c62d23c",
      "size": 7470,
      "uri": "skill://local-tiger-style-ron/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-ron/flake.lock"
    },
    {
      "digest": "sha256:d34f0167ed4f8158402debae18e04ce7d01b2ced2ec7acf1e24133a1b28725c3",
      "size": 1319,
      "uri": "skill://local-tiger-style-ron/flake.nix"
    },
    {
      "digest": "sha256:61b2a71587dbfb270a5629e68ca9e5bd99e943e32ea05f46fc66796deacfa235",
      "size": 20102,
      "uri": "skill://local-tiger-style-ron/references/TIGER_STYLE_RON.md"
    },
    {
      "digest": "sha256:60aed9d19c94abe4ab629591ea266ef31b6d344ae2f34d6941274add62838020",
      "size": 7149,
      "uri": "skill://local-tiger-style-ron/references/loader-operations.md"
    },
    {
      "digest": "sha256:8e80d2bf955e1458eadc29827085a0eaab83c71f57a75522f0a47c9075069f7c",
      "size": 3167,
      "uri": "skill://local-tiger-style-ron/references/reference-module.md"
    },
    {
      "digest": "sha256:8b447f12093a0cf4aad9618ccde145e909d1b340d5a69ec13e5190cc4c4ea948",
      "size": 3212,
      "uri": "skill://local-tiger-style-ron/references/serde-model-and-traps.md"
    },
    {
      "digest": "sha256:e80a399c4f691146478c882e5306c94797dd75f1cc8a2fd426938cfcc5a15523",
      "size": 1353,
      "uri": "skill://local-tiger-style-ron/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review RON (Rusty Object Notation) documents and their Rust loaders in the Owner's Tiger Style: safety-first standard treating RON as a typed contract format for the Serde data model, with schema-first discipline, bounded parsing, and deterministic emission. Use when writing, regenerating, reviewing, or debugging .ron configuration files, game/engine data, fixtures, or the Rust code that loads them. Toolchain pairing: ron-lsp for LSP (diagnostics, hover, completion); no formatter is catalogued in Diver for RON - canonical formatting is the ron crate's PrettyConfig output; no DAP - a data format has no debugger. Covers explicit struct names and field names over positional guessing, missing-vs-None-vs-default discipline, extension flags (implicit_some, unwrap_newtypes) as named contract decisions, duplicate-key and trailing-content rejection, bounded input sizes and nesting depth, and half-adversarial test splits. Trigger keywords: RON, Rusty Object Notation, ron crate, PrettyConfig, implicit_some.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-ron"
  },
  "uri": "skill://local-tiger-style-ron/SKILL.md"
}
```
