# skill-card: local-tiger-style-go

Write or review Go code in the Owner's Tiger Style: safety-first Go standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Go - especially CLIs, services, and tooling. Toolchain pairing: gopls for LSP (diagnostics, completions, code actions), gofmt and goimports for formatting, delve (dlv) for DAP debugging. Covers contract-first design, errors-as-values with %w wrapping, bounded goroutines and retries, and half-adversarial test splits. Trigger keywords: goroutine leak, data race, error wrapping, nil map, context cancellation, cgo. See references/TIGER_STYLE_GO.md for the full guide.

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
    "skill_md_sha256": "a27f66eac9cf3728ef6eef65717d9745b95e20e9bffa1455e9fdb6a9d7d20224"
  },
  "files": [
    {
      "digest": "sha256:a27f66eac9cf3728ef6eef65717d9745b95e20e9bffa1455e9fdb6a9d7d20224",
      "size": 6808,
      "uri": "skill://local-tiger-style-go/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-go/flake.lock"
    },
    {
      "digest": "sha256:cde1e881a7c9b9ee2ace12ac9b07ab6a8dee0c300107d0b14c008b5140403cf2",
      "size": 1187,
      "uri": "skill://local-tiger-style-go/flake.nix"
    },
    {
      "digest": "sha256:76478c362458feea568f2398802464850d3be76a02c3133f7a77550ae0fd325a",
      "size": 33439,
      "uri": "skill://local-tiger-style-go/references/TIGER_STYLE_GO.md"
    },
    {
      "digest": "sha256:d847a6acd83ed0baba01d0d53945137e4574e8fd298db3fba7914321b8259b3e",
      "size": 903,
      "uri": "skill://local-tiger-style-go/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Go code in the Owner's Tiger Style: safety-first Go standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Go - especially CLIs, services, and tooling. Toolchain pairing: gopls for LSP (diagnostics, completions, code actions), gofmt and goimports for formatting, delve (dlv) for DAP debugging. Covers contract-first design, errors-as-values with %w wrapping, bounded goroutines and retries, and half-adversarial test splits. Trigger keywords: goroutine leak, data race, error wrapping, nil map, context cancellation, cgo. See references/TIGER_STYLE_GO.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-go"
  },
  "uri": "skill://local-tiger-style-go/SKILL.md"
}
```
