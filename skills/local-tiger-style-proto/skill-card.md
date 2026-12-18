# skill-card: local-tiger-style-proto

Write or review Protocol Buffers schemas in the Owner's Tiger Style: safety-first standard treating .proto files as wire contracts with explicit presence semantics, reserved-number discipline, and bounded message shapes. Use when writing, regenerating, reviewing, or debugging .proto schemas, buf workspaces, or generated-code boundaries. Toolchain pairing: proto for LSP (per Diver's LANG_TODO tracker; server support for proto is young, so the compiler is the gate), buf format for formatting (clang-format also catalogued in Diver), buf lint and protolint for linting; no DAP - a schema language has no debugger. Covers proto3 house dialect with editions awareness, field-number allocation and reservation, implicit vs explicit presence, packed repeated fields, map and oneof discipline, breaking-change gates with buf breaking, and half-adversarial test splits. Trigger keywords: proto3, editions, field number, reserved, oneof, buf lint, buf breaking, protoc, wire compatibility.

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
    "skill_md_sha256": "b97d03dd30921d87d3e60768adc460e6b0f92b588b1c0c65478dff2d0857b397"
  },
  "files": [
    {
      "digest": "sha256:b97d03dd30921d87d3e60768adc460e6b0f92b588b1c0c65478dff2d0857b397",
      "size": 7296,
      "uri": "skill://local-tiger-style-proto/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-proto/flake.lock"
    },
    {
      "digest": "sha256:d5ea1ea48ba1952acebffe188e341186ffd263d4cf143860709abc48b7fd772d",
      "size": 1071,
      "uri": "skill://local-tiger-style-proto/flake.nix"
    },
    {
      "digest": "sha256:a63d3c529ecbcccf381dea9fe6b4382dffbb15a0e44ec4b670b7d2fe2ba1741a",
      "size": 9019,
      "uri": "skill://local-tiger-style-proto/references/OPERATIONS.md"
    },
    {
      "digest": "sha256:0f71004ebe2b2962a17e13eee60693d1172e4aa0480b0c9a235f27ba4020fe8f",
      "size": 6626,
      "uri": "skill://local-tiger-style-proto/references/TESTING_AND_REFERENCE.md"
    },
    {
      "digest": "sha256:46e889bbd8b78ae3daf7bdc1a1fbc6e5253b8d67500a1139b3a637aae14ac934",
      "size": 20051,
      "uri": "skill://local-tiger-style-proto/references/TIGER_STYLE_PROTO.md"
    },
    {
      "digest": "sha256:4cacd74fff2120e9b41754241917b7dcdf6dffce8204f78d1bb816fc54ba5d31",
      "size": 1259,
      "uri": "skill://local-tiger-style-proto/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Protocol Buffers schemas in the Owner's Tiger Style: safety-first standard treating .proto files as wire contracts with explicit presence semantics, reserved-number discipline, and bounded message shapes. Use when writing, regenerating, reviewing, or debugging .proto schemas, buf workspaces, or generated-code boundaries. Toolchain pairing: proto for LSP (per Diver's LANG_TODO tracker; server support for proto is young, so the compiler is the gate), buf format for formatting (clang-format also catalogued in Diver), buf lint and protolint for linting; no DAP - a schema language has no debugger. Covers proto3 house dialect with editions awareness, field-number allocation and reservation, implicit vs explicit presence, packed repeated fields, map and oneof discipline, breaking-change gates with buf breaking, and half-adversarial test splits. Trigger keywords: proto3, editions, field number, reserved, oneof, buf lint, buf breaking, protoc, wire compatibility.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-proto"
  },
  "uri": "skill://local-tiger-style-proto/SKILL.md"
}
```
