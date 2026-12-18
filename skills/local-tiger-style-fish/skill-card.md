# skill-card: local-tiger-style-fish

Write or review fish shell code in the Owner's Tiger Style: safety-first fish standard with explicit contracts, bounded work, and disciplined variable scope. Use when writing, regenerating, refactoring, reviewing, or debugging fish - especially kept scripts, functions, and config that must run non-interactively and fail loudly. Toolchain pairing: fish-lsp for LSP, fish_indent for formatting (ships with fish itself), and the native fish --no-execute parse check Diver wires as its fish linter; no DAP is catalogued for fish. Covers contract-first script design, list and scope discipline (local/global/universal), status-based error handling with $status and $pipestatus, quoting and expansion traps, bounded loops and reads, and half-adversarial test splits. Trigger keywords: fish shell, set -l, universal variables, fish_indent, string builtin, command substitution, $status. See references/TIGER_STYLE_FISH.md for the full guide.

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
    "skill_md_sha256": "bd61c155c1c4a9c7d484c9f11d06235986068dbfee40b232078f0fceb82a8c94"
  },
  "files": [
    {
      "digest": "sha256:bd61c155c1c4a9c7d484c9f11d06235986068dbfee40b232078f0fceb82a8c94",
      "size": 7245,
      "uri": "skill://local-tiger-style-fish/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-fish/flake.lock"
    },
    {
      "digest": "sha256:27e010be8f3dce10e7e6f6fd03a437e4a1eeb50d8e2a8481cd892905fea6e20d",
      "size": 1025,
      "uri": "skill://local-tiger-style-fish/flake.nix"
    },
    {
      "digest": "sha256:937fb9ff3fe6c1b6493fca1653eaf304ee5c9ec1401d51269ea0def09e266bc6",
      "size": 39527,
      "uri": "skill://local-tiger-style-fish/references/TIGER_STYLE_FISH.md"
    },
    {
      "digest": "sha256:50d6cb0fdf8f33989d8bd6a59bb3616a86c972b8a5a08d5429142d3d3fff4c87",
      "size": 1152,
      "uri": "skill://local-tiger-style-fish/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review fish shell code in the Owner's Tiger Style: safety-first fish standard with explicit contracts, bounded work, and disciplined variable scope. Use when writing, regenerating, refactoring, reviewing, or debugging fish - especially kept scripts, functions, and config that must run non-interactively and fail loudly. Toolchain pairing: fish-lsp for LSP, fish_indent for formatting (ships with fish itself), and the native fish --no-execute parse check Diver wires as its fish linter; no DAP is catalogued for fish. Covers contract-first script design, list and scope discipline (local/global/universal), status-based error handling with $status and $pipestatus, quoting and expansion traps, bounded loops and reads, and half-adversarial test splits. Trigger keywords: fish shell, set -l, universal variables, fish_indent, string builtin, command substitution, $status. See references/TIGER_STYLE_FISH.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-fish"
  },
  "uri": "skill://local-tiger-style-fish/SKILL.md"
}
```
