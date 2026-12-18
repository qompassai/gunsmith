# skill-card: local-secure-cargo-manifest

Fix a Rust project's safety and build settings in Cargo.toml itself: edition 2024, exact dependency versions, a committed lockfile, denied warnings and unsafe code, overflow checks in release builds, no unreviewed build script. Ships a checker and templates. Use when starting a Rust workspace, when reviewing a Cargo.toml, or when a build differs between machines. Not for how the code is written (local-tiger-style-rust), other TOML files (local-tiger-style-toml) or uploading a crate (local-crates-publish).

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
    "skill_md_sha256": "9df7c2a71246aa7d21b3df46dadf0ff02be1f0a5ec6d7e0abac088a1dfc46bc5"
  },
  "files": [
    {
      "digest": "sha256:9df7c2a71246aa7d21b3df46dadf0ff02be1f0a5ec6d7e0abac088a1dfc46bc5",
      "size": 5370,
      "uri": "skill://local-secure-cargo-manifest/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-secure-cargo-manifest/flake.lock"
    },
    {
      "digest": "sha256:03fe58232f6c3bcdf92770338b4e11e2d316e55db58b44aa1c47a1a54b586cd8",
      "size": 1426,
      "uri": "skill://local-secure-cargo-manifest/flake.nix"
    },
    {
      "digest": "sha256:2c467741a9ebcc499c081944477636851e65e56c85f639a736b6e6f964b75f99",
      "size": 1433,
      "uri": "skill://local-secure-cargo-manifest/references/CENSUS.md"
    },
    {
      "digest": "sha256:f0e2ab4f6f068968af3c5f6f4ea9bd92720d308ba34f1531ac3830b9ec2279e0",
      "size": 8843,
      "uri": "skill://local-secure-cargo-manifest/scripts/check_manifest.py"
    },
    {
      "digest": "sha256:1855534ae85c699db44981c82000266829e106fa398ef3b5a67521ee1d9db52e",
      "size": 304,
      "uri": "skill://local-secure-cargo-manifest/templates/member.Cargo.toml"
    },
    {
      "digest": "sha256:7b16a1848c7f6d33fa6f19eb638f590069b46300c8e247c59802b858b4c48cf9",
      "size": 87,
      "uri": "skill://local-secure-cargo-manifest/templates/rust-toolchain.toml"
    },
    {
      "digest": "sha256:adc932e9cff8eab8ebe3aa917cbaee546501f8e874a070902a527d3e2b9ff037",
      "size": 1102,
      "uri": "skill://local-secure-cargo-manifest/templates/workspace.Cargo.toml"
    },
    {
      "digest": "sha256:3290f023abccc80cc4c1c931685a24a0fb7bce67631d3f7d66ef9080f045c028",
      "size": 5609,
      "uri": "skill://local-secure-cargo-manifest/tests/test_check_manifest.py"
    }
  ],
  "frontmatter": {
    "description": "Fix a Rust project's safety and build settings in Cargo.toml itself: edition 2024, exact dependency versions, a committed lockfile, denied warnings and unsafe code, overflow checks in release builds, no unreviewed build script. Ships a checker and templates. Use when starting a Rust workspace, when reviewing a Cargo.toml, or when a build differs between machines. Not for how the code is written (local-tiger-style-rust), other TOML files (local-tiger-style-toml) or uploading a crate (local-crates-publish).",
    "license": "Apache-2.0",
    "name": "local-secure-cargo-manifest"
  },
  "uri": "skill://local-secure-cargo-manifest/SKILL.md"
}
```
