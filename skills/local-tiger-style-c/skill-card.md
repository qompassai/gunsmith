# skill-card: local-tiger-style-c

Write or review C code in the Owner's Tiger Style: safety-first C standard with explicit contracts, assertions, bounded work, and disciplined manual memory ownership. Applies whenever C code is written, regenerated, refactored, reviewed, or debugged - from systems libraries and POSIX/Linux adapters to embedded targets. Toolchain pairing: clangd for LSP (diagnostics, completions, code actions), clang-format for formatting, clang-tidy for static analysis (bugprone-*, cert-*, clang-analyzer-*, concurrency-* checks, including the Clang Static Analyzer checks), lldb-dap for DAP debugging. Covers contract-first design, error-code discipline, no hidden allocation, bounded loops and buffers, and half-adversarial test splits. Hardens against buffer overflows, use-after-free, and integer overflow. See references/TIGER_STYLE_C.md for the full guide.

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
    "skill_md_sha256": "fab9cfc447cc4ffb2c4e04b802150f0be40fc3bdad112f92db51f3dffc6cce0b"
  },
  "files": [
    {
      "digest": "sha256:fab9cfc447cc4ffb2c4e04b802150f0be40fc3bdad112f92db51f3dffc6cce0b",
      "size": 8965,
      "uri": "skill://local-tiger-style-c/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-c/flake.lock"
    },
    {
      "digest": "sha256:9d9e793b38d268a56a1052367f96bb6d5a69155515f7446233c775c347e92926",
      "size": 1207,
      "uri": "skill://local-tiger-style-c/flake.nix"
    },
    {
      "digest": "sha256:16ad172f303f7a780ffde620adbb8fc1ff596efce0383e93028a5e3948bad13c",
      "size": 34913,
      "uri": "skill://local-tiger-style-c/references/TIGER_STYLE_C.md"
    },
    {
      "digest": "sha256:f7e27ffceb87db7bf3d03057b8383cb2e1970f8ee4c54f80de110a431a53169b",
      "size": 923,
      "uri": "skill://local-tiger-style-c/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review C code in the Owner's Tiger Style: safety-first C standard with explicit contracts, assertions, bounded work, and disciplined manual memory ownership. Applies whenever C code is written, regenerated, refactored, reviewed, or debugged - from systems libraries and POSIX/Linux adapters to embedded targets. Toolchain pairing: clangd for LSP (diagnostics, completions, code actions), clang-format for formatting, clang-tidy for static analysis (bugprone-*, cert-*, clang-analyzer-*, concurrency-* checks, including the Clang Static Analyzer checks), lldb-dap for DAP debugging. Covers contract-first design, error-code discipline, no hidden allocation, bounded loops and buffers, and half-adversarial test splits. Hardens against buffer overflows, use-after-free, and integer overflow. See references/TIGER_STYLE_C.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-c"
  },
  "uri": "skill://local-tiger-style-c/SKILL.md"
}
```
