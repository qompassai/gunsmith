# skill-card: local-tiger-style-ruby

Write or review Ruby code in the Owner's Tiger Style: safety-first Ruby standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Ruby - especially scripts, CLIs, services, Rake tasks, and Chef cookbooks. Toolchain pairing: ruby-lsp for LSP (diagnostics, completion, code actions, RuboCop integration), RuboCop for linting and autocorrect formatting (rubyfmt and standardrb also catalogued in Diver), rdbg (the debug gem) for DAP debugging. Covers frozen string literals everywhere, exception discipline (never rescue Exception), nil-vs-false absence semantics, pattern matching without fallthrough surprises, bounded I/O and retries, GVL-aware concurrency, and half-adversarial test splits. Trigger keywords: frozen_string_literal, RuboCop, rescue, GVL, Ractor, pattern matching, Data.define, Prism. See references/TIGER_STYLE_RUBY.md for the full guide.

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
    "skill_md_sha256": "2422ae1f576c15075a9d5325328658581ea9e0adbf7f68b0f4b2ddbdd7c48645"
  },
  "files": [
    {
      "digest": "sha256:2422ae1f576c15075a9d5325328658581ea9e0adbf7f68b0f4b2ddbdd7c48645",
      "size": 7811,
      "uri": "skill://local-tiger-style-ruby/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-ruby/flake.lock"
    },
    {
      "digest": "sha256:4f36fdd90c00b61def32034a8d855310d95cf75e06a2a5fe3c6eae9d3b5b514e",
      "size": 1114,
      "uri": "skill://local-tiger-style-ruby/flake.nix"
    },
    {
      "digest": "sha256:bf81f003c6ff87b5a8b1587b71b27c1dc83933ffe07a00852a4af72b05d77821",
      "size": 19938,
      "uri": "skill://local-tiger-style-ruby/references/TIGER_STYLE_RUBY.md"
    },
    {
      "digest": "sha256:7bf083eca31980f4da3d63051fef5d75d4c82ef39fc099735c09484999b95f9a",
      "size": 3417,
      "uri": "skill://local-tiger-style-ruby/references/reference-module.md"
    },
    {
      "digest": "sha256:d6844e042f4b9e4c8c401ebcd172a0b9d9db406f30b4cc7f1a2f7bbf8579b838",
      "size": 1806,
      "uri": "skill://local-tiger-style-ruby/references/review-checklist.md"
    },
    {
      "digest": "sha256:575fac73b6e41cc8444cbe131467e775123388a2cd7196b8ed4619f3183b3512",
      "size": 5025,
      "uri": "skill://local-tiger-style-ruby/references/toolchain-layout-sources.md"
    },
    {
      "digest": "sha256:76f4a3e88b6e7a4c92a67e0d22e12e1ca5d53fd663099494b6a07f4eedc09c27",
      "size": 1169,
      "uri": "skill://local-tiger-style-ruby/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Ruby code in the Owner's Tiger Style: safety-first Ruby standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Ruby - especially scripts, CLIs, services, Rake tasks, and Chef cookbooks. Toolchain pairing: ruby-lsp for LSP (diagnostics, completion, code actions, RuboCop integration), RuboCop for linting and autocorrect formatting (rubyfmt and standardrb also catalogued in Diver), rdbg (the debug gem) for DAP debugging. Covers frozen string literals everywhere, exception discipline (never rescue Exception), nil-vs-false absence semantics, pattern matching without fallthrough surprises, bounded I/O and retries, GVL-aware concurrency, and half-adversarial test splits. Trigger keywords: frozen_string_literal, RuboCop, rescue, GVL, Ractor, pattern matching, Data.define, Prism. See references/TIGER_STYLE_RUBY.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-ruby"
  },
  "uri": "skill://local-tiger-style-ruby/SKILL.md"
}
```
