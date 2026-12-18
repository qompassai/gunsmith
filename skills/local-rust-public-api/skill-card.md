# skill-card: local-rust-public-api

Decide whether a change to a Rust library breaks the people who use it, and so whether the next version is major, minor or patch. Ships a probe that compiles a user's code against the old and the new library. Use before releasing a library crate, when adding a field, variant, trait method or bound to a public item, or when designing an API that must grow later. Not for the upload itself (local-crates-publish), choosing dependency versions (local-secure-cargo-manifest) or interfaces that are not Rust (api-and-interface-design).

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
    "skill_md_sha256": "657969e78aeff77c4efc5a6245f6f74933f9cd8ebdb63600925ead42ec7efa3d"
  },
  "files": [
    {
      "digest": "sha256:657969e78aeff77c4efc5a6245f6f74933f9cd8ebdb63600925ead42ec7efa3d",
      "size": 4631,
      "uri": "skill://local-rust-public-api/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-rust-public-api/flake.lock"
    },
    {
      "digest": "sha256:1a219f7ec53114e6396687fa8b9ab224f1f4d26fdbb2d339a87d0bb7c6052591",
      "size": 1045,
      "uri": "skill://local-rust-public-api/flake.nix"
    },
    {
      "digest": "sha256:c9b858066039a0ebafdeb00444811e50b0eae7f34dda4ab2ddb02bc965ade46a",
      "size": 1258,
      "uri": "skill://local-rust-public-api/references/CENSUS.md"
    },
    {
      "digest": "sha256:dbf9453a6a67f444b168145dd863e745263334910de0b2458ed02470255589ae",
      "size": 2724,
      "uri": "skill://local-rust-public-api/scripts/api_probe.py"
    },
    {
      "digest": "sha256:2a4d2fb5432df67b6eaae6349789acdc85cfb84789a0a6a0b883db522f6e3873",
      "size": 3642,
      "uri": "skill://local-rust-public-api/tests/test_api_probe.py"
    }
  ],
  "frontmatter": {
    "description": "Decide whether a change to a Rust library breaks the people who use it, and so whether the next version is major, minor or patch. Ships a probe that compiles a user's code against the old and the new library. Use before releasing a library crate, when adding a field, variant, trait method or bound to a public item, or when designing an API that must grow later. Not for the upload itself (local-crates-publish), choosing dependency versions (local-secure-cargo-manifest) or interfaces that are not Rust (api-and-interface-design).",
    "license": "Apache-2.0",
    "name": "local-rust-public-api"
  },
  "uri": "skill://local-rust-public-api/SKILL.md"
}
```
