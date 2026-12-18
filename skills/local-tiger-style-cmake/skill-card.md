# skill-card: local-tiger-style-cmake

Write or review CMake build definitions in the Owner's Tiger Style: safety-first CMake standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging CMake - especially C/C++ project builds, native dependency wiring, and cross-platform shipping. Toolchain pairing: neocmakelsp for LSP (diagnostics, completions, definitions), cmake-format for formatting, CMake's built-in debugger (cmake --debugger, 3.27+) for DAP script debugging. Covers target-based discipline with usage requirements as contracts, presets as the reproducible entry point, a pinned per-class dependency policy, install/export rules, and half-adversarial build testing. Trigger keywords: CMakeLists, target_link_libraries, FetchContent, CMakePresets, toolchain file, CTest, generator expression, file sets. See references/TIGER_STYLE_CMAKE.md for the full guide.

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
    "skill_md_sha256": "be5e29e077cda85ed35bd0dd700057f4ceac99fe24675f7a4f5a4107d46549ff"
  },
  "files": [
    {
      "digest": "sha256:be5e29e077cda85ed35bd0dd700057f4ceac99fe24675f7a4f5a4107d46549ff",
      "size": 8004,
      "uri": "skill://local-tiger-style-cmake/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-cmake/flake.lock"
    },
    {
      "digest": "sha256:83859ce207e6d1c8b06d1548e632504707cf40c62e928748b69b66c19cf38b52",
      "size": 1287,
      "uri": "skill://local-tiger-style-cmake/flake.nix"
    },
    {
      "digest": "sha256:8234370943ef0cef8a1442e8be72563ed4e0b1c787c5f973aefbb0cf68e354c3",
      "size": 19960,
      "uri": "skill://local-tiger-style-cmake/references/TIGER_STYLE_CMAKE.md"
    },
    {
      "digest": "sha256:005efad034317c13e5b12f1fc98c6d41ee3d6eaf7e131c38359c20b6dc513238",
      "size": 6058,
      "uri": "skill://local-tiger-style-cmake/references/documentation-and-models.md"
    },
    {
      "digest": "sha256:cf99879c559323c689950967d8ee5a172dac78d15cb9bb10a227987279f4bbd5",
      "size": 9216,
      "uri": "skill://local-tiger-style-cmake/references/reference-project.md"
    },
    {
      "digest": "sha256:03fb2dcc1ce2080f12caa448b5172e09071253b8f7d73899258adf96612220af",
      "size": 2824,
      "uri": "skill://local-tiger-style-cmake/references/sources.md"
    },
    {
      "digest": "sha256:8b9ce75310031261ff5b7ff0dc37b224a0afb96f1b98a515c669bf496332ec51",
      "size": 4147,
      "uri": "skill://local-tiger-style-cmake/references/testing-the-build.md"
    },
    {
      "digest": "sha256:b4891aa4c00c2e84af3512ba91e3c5e71eadd4b1344adaa771e0fe2ff3e9241f",
      "size": 1143,
      "uri": "skill://local-tiger-style-cmake/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review CMake build definitions in the Owner's Tiger Style: safety-first CMake standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging CMake - especially C/C++ project builds, native dependency wiring, and cross-platform shipping. Toolchain pairing: neocmakelsp for LSP (diagnostics, completions, definitions), cmake-format for formatting, CMake's built-in debugger (cmake --debugger, 3.27+) for DAP script debugging. Covers target-based discipline with usage requirements as contracts, presets as the reproducible entry point, a pinned per-class dependency policy, install/export rules, and half-adversarial build testing. Trigger keywords: CMakeLists, target_link_libraries, FetchContent, CMakePresets, toolchain file, CTest, generator expression, file sets. See references/TIGER_STYLE_CMAKE.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-cmake"
  },
  "uri": "skill://local-tiger-style-cmake/SKILL.md"
}
```
