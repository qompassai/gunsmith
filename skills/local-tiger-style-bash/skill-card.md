# skill-card: local-tiger-style-bash

Write or review Bash scripts in the Owner's Tiger Style: safety-first shell standard with explicit contracts, strict mode, bounded work, and disciplined quoting. Use when writing, regenerating, refactoring, reviewing, or debugging shell scripts - especially installers, CI scripts, git hooks, and system automation. Toolchain pairing: bash-language-server for LSP, shfmt for formatting, shellcheck (zero warnings) for linting, bashdb for DAP debugging, bats for testing. Covers contract-first design, strict-mode discipline, quoting rules, temp-file hygiene, explicit error handling, and half-adversarial test splits. Trigger keywords: shebang, pipefail, shellcheck, shfmt, mktemp, trap, bats, bashdb, quoting, glob. See references/TIGER_STYLE_BASH.md for the full guide.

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
    "skill_md_sha256": "3df0696bc4a8b3a99231355d458f2da111f780651a7210400aa60bc2b4854e74"
  },
  "files": [
    {
      "digest": "sha256:3df0696bc4a8b3a99231355d458f2da111f780651a7210400aa60bc2b4854e74",
      "size": 7330,
      "uri": "skill://local-tiger-style-bash/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-bash/flake.lock"
    },
    {
      "digest": "sha256:f044b533cc5473c77e98e14845defb68f36fdd6685ce96a34e767009d22debf0",
      "size": 1468,
      "uri": "skill://local-tiger-style-bash/flake.nix"
    },
    {
      "digest": "sha256:21a1323ae4d6473152994d4e15a1181a018105fd75153d4618e1a8ff3fcb84f2",
      "size": 27086,
      "uri": "skill://local-tiger-style-bash/references/TIGER_STYLE_BASH.md"
    },
    {
      "digest": "sha256:4a9b56432be2de838e5d7f98f924dcd6b2bc6568f74edddb89b6c7099c7a19c1",
      "size": 987,
      "uri": "skill://local-tiger-style-bash/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Bash scripts in the Owner's Tiger Style: safety-first shell standard with explicit contracts, strict mode, bounded work, and disciplined quoting. Use when writing, regenerating, refactoring, reviewing, or debugging shell scripts - especially installers, CI scripts, git hooks, and system automation. Toolchain pairing: bash-language-server for LSP, shfmt for formatting, shellcheck (zero warnings) for linting, bashdb for DAP debugging, bats for testing. Covers contract-first design, strict-mode discipline, quoting rules, temp-file hygiene, explicit error handling, and half-adversarial test splits. Trigger keywords: shebang, pipefail, shellcheck, shfmt, mktemp, trap, bats, bashdb, quoting, glob. See references/TIGER_STYLE_BASH.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-bash"
  },
  "uri": "skill://local-tiger-style-bash/SKILL.md"
}
```
