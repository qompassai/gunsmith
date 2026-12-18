# skill-card: local-tiger-style-toml

Write or review TOML documents and the loaders that consume them in the Owner's Tiger Style: safety-first standard treating TOML as a contract format (spec v1.0.0 baseline; v1.1.0 syntax only where every consumer is verified) with schema-first discipline, bounded parsing, and deterministic emission. Use when writing, regenerating, reviewing, or debugging TOML configuration files, Cargo and tool configuration, taplo setup, or TOML-generating pipelines. Toolchain pairing: taplo for LSP (diagnostics, schema association), taplo for formatting (taplo fmt) and validation (taplo lint); no DAP - a data format has no debugger. Covers absence-is-omission discipline (TOML has no null), dotted-key and table-definition traps, datetime kind discipline, 64-bit integer and float precision limits, and half-adversarial test splits. Trigger keywords: TOML, taplo, Cargo.toml, dotted keys, inline table, datetime, config file. See references/TIGER_STYLE_TOML.md for the full guide.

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
    "skill_md_sha256": "9ff850ec91092f185083218a515b3f59650f3a10480d22042fbc4a8c4fb1c4b2"
  },
  "files": [
    {
      "digest": "sha256:9ff850ec91092f185083218a515b3f59650f3a10480d22042fbc4a8c4fb1c4b2",
      "size": 7292,
      "uri": "skill://local-tiger-style-toml/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-toml/flake.lock"
    },
    {
      "digest": "sha256:a8f260385e12bb80e3bd72d1cdbb8416fae1d5604f57c7258bdc9b3a28945627",
      "size": 994,
      "uri": "skill://local-tiger-style-toml/flake.nix"
    },
    {
      "digest": "sha256:6e7b917a0d251ede7dde658c6c979c515b189c58d149dd8f145401788f4aadea",
      "size": 5059,
      "uri": "skill://local-tiger-style-toml/references/REFERENCE_AND_LAYOUT.md"
    },
    {
      "digest": "sha256:03a109ebd7f9f4f7059619ce2fe30532d1b38d03a6b4478a27aa5664fa938329",
      "size": 19782,
      "uri": "skill://local-tiger-style-toml/references/TIGER_STYLE_TOML.md"
    },
    {
      "digest": "sha256:0e9223325eaf780d0da68eb3280792b653876b0cda2f0ca337591c4cfffd9510",
      "size": 3315,
      "uri": "skill://local-tiger-style-toml/references/TOOLCHAIN_AND_TESTING.md"
    },
    {
      "digest": "sha256:c5414c31ba9980c52545a64a851f464261db59ee624ec04c86ee5048bc13d203",
      "size": 1189,
      "uri": "skill://local-tiger-style-toml/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review TOML documents and the loaders that consume them in the Owner's Tiger Style: safety-first standard treating TOML as a contract format (spec v1.0.0 baseline; v1.1.0 syntax only where every consumer is verified) with schema-first discipline, bounded parsing, and deterministic emission. Use when writing, regenerating, reviewing, or debugging TOML configuration files, Cargo and tool configuration, taplo setup, or TOML-generating pipelines. Toolchain pairing: taplo for LSP (diagnostics, schema association), taplo for formatting (taplo fmt) and validation (taplo lint); no DAP - a data format has no debugger. Covers absence-is-omission discipline (TOML has no null), dotted-key and table-definition traps, datetime kind discipline, 64-bit integer and float precision limits, and half-adversarial test splits. Trigger keywords: TOML, taplo, Cargo.toml, dotted keys, inline table, datetime, config file. See references/TIGER_STYLE_TOML.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-toml"
  },
  "uri": "skill://local-tiger-style-toml/SKILL.md"
}
```
