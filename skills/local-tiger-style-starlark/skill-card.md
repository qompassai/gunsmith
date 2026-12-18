# skill-card: local-tiger-style-starlark

Write or review Starlark (.bzl, BUILD, WORKSPACE, MODULE.bazel) in the Owner's Tiger Style: safety-first standard for a deterministic, hermetic configuration language - explicit load graphs, bounded evaluation, and fail-fast contracts. Use when writing, regenerating, refactoring, reviewing, or debugging Starlark - especially Bazel build logic, macros, and rules. Toolchain pairing: bzl and starlark language servers (both catalogued in Diver) for LSP, buildifier for formatting and linting; no DAP applies - Starlark is an evaluation language, not a debuggable process. Covers spec-vs-Bazel dialect discipline (32-bit ints, no floats, no recursion), frozen globals and load-time mutation rules, fail() as the only error channel, depset/provider layering as Bazel API (not language), deterministic evaluation, and half-adversarial tests (buildifier lint-clean plus starlark-rust eval smoke with negative cases). Trigger keywords: buildifier, bazel, depset, fail(), load(), frozen, MODULE.bazel, .bzl macro, hermetic.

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
    "skill_md_sha256": "57e07ef4f8d4d9b7d24bfb95a15641d2fb8bd19b3413f0efd0ae285c83a2bcb2"
  },
  "files": [
    {
      "digest": "sha256:57e07ef4f8d4d9b7d24bfb95a15641d2fb8bd19b3413f0efd0ae285c83a2bcb2",
      "size": 7388,
      "uri": "skill://local-tiger-style-starlark/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-starlark/flake.lock"
    },
    {
      "digest": "sha256:b92bc08e87a3c2c2e873d60d6edbd0e066036f7bf56376065ffc3760a082c4d5",
      "size": 1161,
      "uri": "skill://local-tiger-style-starlark/flake.nix"
    },
    {
      "digest": "sha256:0e903a63bcec87b39491f885f8b69d21d3f9c846f512fd5a1c2ee364537416b1",
      "size": 19948,
      "uri": "skill://local-tiger-style-starlark/references/TIGER_STYLE_STARLARK.md"
    },
    {
      "digest": "sha256:c2990e33575e5a16e69a853f7858f2a5fa235e8bd4574e69823d06e401b31cc9",
      "size": 6610,
      "uri": "skill://local-tiger-style-starlark/references/host-layer-and-craft.md"
    },
    {
      "digest": "sha256:687dec0fb74cefed14ae6e9698f8e65a4fb51894d825370ac9056d7ab607b26b",
      "size": 3369,
      "uri": "skill://local-tiger-style-starlark/references/reference-module.md"
    },
    {
      "digest": "sha256:658129fe1f5d0990cbfcaf2f70bf9e6b3ea4c0d61719120180469afa3ec862b2",
      "size": 6500,
      "uri": "skill://local-tiger-style-starlark/references/toolchain-testing-and-sources.md"
    },
    {
      "digest": "sha256:557b34b5cd399b5d3a96aef0b75f0025d533096071680368d4d1e8dbfdefbfa0",
      "size": 1392,
      "uri": "skill://local-tiger-style-starlark/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Starlark (.bzl, BUILD, WORKSPACE, MODULE.bazel) in the Owner's Tiger Style: safety-first standard for a deterministic, hermetic configuration language - explicit load graphs, bounded evaluation, and fail-fast contracts. Use when writing, regenerating, refactoring, reviewing, or debugging Starlark - especially Bazel build logic, macros, and rules. Toolchain pairing: bzl and starlark language servers (both catalogued in Diver) for LSP, buildifier for formatting and linting; no DAP applies - Starlark is an evaluation language, not a debuggable process. Covers spec-vs-Bazel dialect discipline (32-bit ints, no floats, no recursion), frozen globals and load-time mutation rules, fail() as the only error channel, depset/provider layering as Bazel API (not language), deterministic evaluation, and half-adversarial tests (buildifier lint-clean plus starlark-rust eval smoke with negative cases). Trigger keywords: buildifier, bazel, depset, fail(), load(), frozen, MODULE.bazel, .bzl macro, hermetic.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-starlark"
  },
  "uri": "skill://local-tiger-style-starlark/SKILL.md"
}
```
