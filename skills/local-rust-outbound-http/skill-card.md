# skill-card: local-rust-outbound-http

Write a Rust client that calls someone else's HTTP server with a limit on everything: total time, body size, attempts, redirects and retry waits, and errors that never leak the address. Ships a small tested crate to copy. Use when Rust code fetches a URL or calls a web API, or when a service hangs on a slow upstream. Not for writing the server (local-axum, local-actix, local-rocket), for Claude API calls, which use the official SDK, or for downloading large files.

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
    "skill_md_sha256": "c94ba18d897a7bf0f042d12a1eb1494ca3827c05134b68babb461f1b14d6fe0e"
  },
  "files": [
    {
      "digest": "sha256:c94ba18d897a7bf0f042d12a1eb1494ca3827c05134b68babb461f1b14d6fe0e",
      "size": 3903,
      "uri": "skill://local-rust-outbound-http/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-rust-outbound-http/flake.lock"
    },
    {
      "digest": "sha256:85efaf2e7d73743ad771a4e0add413d47923a560de28dd68a0b278a4fa166fec",
      "size": 1349,
      "uri": "skill://local-rust-outbound-http/flake.nix"
    },
    {
      "digest": "sha256:0cb0a8bc73b72ef602ec1d525f5c202e7b8bed7e559a18f99cd4a880f5e913c1",
      "size": 970,
      "uri": "skill://local-rust-outbound-http/references/CENSUS.md"
    },
    {
      "digest": "sha256:9494896682ba619f496db5a9ebe432934ca464ccf6ad6212c3a98a65b0a6c178",
      "size": 31962,
      "uri": "skill://local-rust-outbound-http/templates/bounded-client/Cargo.lock"
    },
    {
      "digest": "sha256:d1120e102bf5f11bb3eef24b65374a4c62a671c500879427e30e2aa4e84b3e3c",
      "size": 657,
      "uri": "skill://local-rust-outbound-http/templates/bounded-client/Cargo.toml"
    },
    {
      "digest": "sha256:7b16a1848c7f6d33fa6f19eb638f590069b46300c8e247c59802b858b4c48cf9",
      "size": 87,
      "uri": "skill://local-rust-outbound-http/templates/bounded-client/rust-toolchain.toml"
    },
    {
      "digest": "sha256:b6a7b6caa3ebb80514dbac7228aa973ebdc20321ac17bfa8fe0849c8cf3e57ae",
      "size": 4905,
      "uri": "skill://local-rust-outbound-http/templates/bounded-client/src/lib.rs"
    },
    {
      "digest": "sha256:f4268e9b6e94e404b59f754094d81bc4297c9e00819c2f5fde3d5a9ca7556765",
      "size": 4041,
      "uri": "skill://local-rust-outbound-http/templates/bounded-client/tests/limits.rs"
    }
  ],
  "frontmatter": {
    "description": "Write a Rust client that calls someone else's HTTP server with a limit on everything: total time, body size, attempts, redirects and retry waits, and errors that never leak the address. Ships a small tested crate to copy. Use when Rust code fetches a URL or calls a web API, or when a service hangs on a slow upstream. Not for writing the server (local-axum, local-actix, local-rocket), for Claude API calls, which use the official SDK, or for downloading large files.",
    "license": "Apache-2.0",
    "name": "local-rust-outbound-http"
  },
  "uri": "skill://local-rust-outbound-http/SKILL.md"
}
```
