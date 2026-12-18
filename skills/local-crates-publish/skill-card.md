# skill-card: local-crates-publish

Publish an estate Rust crate to crates.io the way that actually shipped: cargo publish on primo, with the account token read only inside the primo shell from pass (crates.io/ntranch-token for the NTRanch account) into CARGO_REGISTRY_TOKEN in the same invocation, a name-availability Gate 0 with positive controls, tree re-confirmation against the live head (never a stale mirror), a dry-run before the real publish, and independent API read-back (crate record, sole-owner check, not-yanked). Use when publishing a crate to crates.io, preparing a first publish (name claim), or verifying what crates.io carries for an estate crate. Trigger keywords: crates.io publish, cargo publish, CARGO_REGISTRY_TOKEN, ntranch-token, dry-run publish, sole owner, name claim, duenna 0.1.1.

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
    "skill_md_sha256": "6f9ae46dcbea65442cf64d82f4c9db974bbda3f8740544d73baf09769fd262d7"
  },
  "files": [
    {
      "digest": "sha256:6f9ae46dcbea65442cf64d82f4c9db974bbda3f8740544d73baf09769fd262d7",
      "size": 7873,
      "uri": "skill://local-crates-publish/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-crates-publish/flake.lock"
    },
    {
      "digest": "sha256:ea78dc41d37dade5d439f7bff8b633621496eeedf9431fecf2141816fb4f67ed",
      "size": 1183,
      "uri": "skill://local-crates-publish/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Publish an estate Rust crate to crates.io the way that actually shipped: cargo publish on primo, with the account token read only inside the primo shell from pass (crates.io/ntranch-token for the NTRanch account) into CARGO_REGISTRY_TOKEN in the same invocation, a name-availability Gate 0 with positive controls, tree re-confirmation against the live head (never a stale mirror), a dry-run before the real publish, and independent API read-back (crate record, sole-owner check, not-yanked). Use when publishing a crate to crates.io, preparing a first publish (name claim), or verifying what crates.io carries for an estate crate. Trigger keywords: crates.io publish, cargo publish, CARGO_REGISTRY_TOKEN, ntranch-token, dry-run publish, sole owner, name claim, duenna 0.1.1.",
    "name": "local-crates-publish"
  },
  "uri": "skill://local-crates-publish/SKILL.md"
}
```
