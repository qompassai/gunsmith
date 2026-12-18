# skill-card: local-clap

Work on clap 4.6.10 command-line interfaces in the estate shape: every CLI follows the core/surface split — a framework-free core crate holding the domain service, and a surface crate that alone depends on clap, pins clap at =4.6.10 with the derive feature, defines the CLI with the documented derive API (Parser struct, Subcommand enum), delegates every operation to the core, and is exercised headlessly in-process through CommandFactory's debug_assert() checks and Parser::try_parse_from argument vectors. Covers the derive API surface, the Error/ErrorKind model, the feature graph, and the checked procedures for creating a CLI tool from the ardor scaffold / wannier cell, adding a subcommand, and upgrading the pinned version. Use when writing or reviewing a Rust CLI, a clap Parser/Subcommand definition, or a command-line tool for any estate project. Trigger keywords: clap, derive, Parser, Subcommand, try_parse_from, debug_assert, CLI tool, command line.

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
    "skill_md_sha256": "82a96293ce1d838f0d18a72b6983363be435a877afec9a7320778da04dbd867a"
  },
  "files": [
    {
      "digest": "sha256:82a96293ce1d838f0d18a72b6983363be435a877afec9a7320778da04dbd867a",
      "size": 9364,
      "uri": "skill://local-clap/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-clap/flake.lock"
    },
    {
      "digest": "sha256:c990142dae74b2b258c9c7a2e480ede6222ef74087339edac0bf046f68fe64d9",
      "size": 1184,
      "uri": "skill://local-clap/flake.nix"
    },
    {
      "digest": "sha256:a6f37eb36510f2778978ccd9c4e24c28095f035a2732caa44afeb1e51f1bc30e",
      "size": 8327,
      "uri": "skill://local-clap/references/docs-digest.md"
    },
    {
      "digest": "sha256:49aa4f46a465e0a316e3c0af4e49ea38363d2323372cb416cbd0f203115cfa9b",
      "size": 936,
      "uri": "skill://local-clap/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on clap 4.6.10 command-line interfaces in the estate shape: every CLI follows the core/surface split — a framework-free core crate holding the domain service, and a surface crate that alone depends on clap, pins clap at =4.6.10 with the derive feature, defines the CLI with the documented derive API (Parser struct, Subcommand enum), delegates every operation to the core, and is exercised headlessly in-process through CommandFactory's debug_assert() checks and Parser::try_parse_from argument vectors. Covers the derive API surface, the Error/ErrorKind model, the feature graph, and the checked procedures for creating a CLI tool from the ardor scaffold / wannier cell, adding a subcommand, and upgrading the pinned version. Use when writing or reviewing a Rust CLI, a clap Parser/Subcommand definition, or a command-line tool for any estate project. Trigger keywords: clap, derive, Parser, Subcommand, try_parse_from, debug_assert, CLI tool, command line.",
    "name": "local-clap"
  },
  "uri": "skill://local-clap/SKILL.md"
}
```
