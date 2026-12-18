# skill-card: local-tiger-style-cpp

Write or review C++ code in the Owner's Tiger Style: safety-first C++ standard with explicit contracts, assertions, bounded work, and disciplined RAII ownership. Use when writing, regenerating, refactoring, reviewing, or debugging C++ - especially C++23 with std::expected, services, and performance-sensitive libraries. Toolchain pairing: clangd for LSP (diagnostics, completions, code actions), clang-format for formatting, clang-tidy for static analysis (cppcoreguidelines-*, bugprone-*, cert-*, clang-analyzer-* checks, including the Clang Static Analyzer checks), lldb-dap for DAP debugging. Covers contract-first design, error handling via std::expected, no exceptions across boundaries, bounded containers, and half-adversarial test splits. Trigger keywords: RAII, move semantics, std::expected, exception safety, templates, data race, C++23. See references/TIGER_STYLE_CPP.md for the full guide.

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
    "skill_md_sha256": "38a19ba2977b16981744e1f3d7859bbc2d495009ed6f629b7b8c3c3702c66a38"
  },
  "files": [
    {
      "digest": "sha256:38a19ba2977b16981744e1f3d7859bbc2d495009ed6f629b7b8c3c3702c66a38",
      "size": 7841,
      "uri": "skill://local-tiger-style-cpp/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-cpp/flake.lock"
    },
    {
      "digest": "sha256:c67a68987a3ffecae45a2cb358401268e68039d095d2fb9350ebb04c68cde798",
      "size": 1222,
      "uri": "skill://local-tiger-style-cpp/flake.nix"
    },
    {
      "digest": "sha256:cb8a2f07f1d264b6cb4be1096b2317831a2a6e1266c55482639700c8c95ab0c7",
      "size": 36954,
      "uri": "skill://local-tiger-style-cpp/references/TIGER_STYLE_CPP.md"
    },
    {
      "digest": "sha256:8ea21bad3a2df2d738e6dc2f2d3b2470cec8b9f358cc135093d0b4fbcad4632a",
      "size": 974,
      "uri": "skill://local-tiger-style-cpp/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review C++ code in the Owner's Tiger Style: safety-first C++ standard with explicit contracts, assertions, bounded work, and disciplined RAII ownership. Use when writing, regenerating, refactoring, reviewing, or debugging C++ - especially C++23 with std::expected, services, and performance-sensitive libraries. Toolchain pairing: clangd for LSP (diagnostics, completions, code actions), clang-format for formatting, clang-tidy for static analysis (cppcoreguidelines-*, bugprone-*, cert-*, clang-analyzer-* checks, including the Clang Static Analyzer checks), lldb-dap for DAP debugging. Covers contract-first design, error handling via std::expected, no exceptions across boundaries, bounded containers, and half-adversarial test splits. Trigger keywords: RAII, move semantics, std::expected, exception safety, templates, data race, C++23. See references/TIGER_STYLE_CPP.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-cpp"
  },
  "uri": "skill://local-tiger-style-cpp/SKILL.md"
}
```
