# skill-card: local-census-reconcile

Reconcile a file count against an independent NUL-delimited enumeration before the count is reported: the driver counts a tree itself (filenames as data, never through a shell), takes the harness's count as an integer or from a shell-free command, and returns AGREE (exit 0) or DISAGREE (both counts printed, exit 1). Ships a hostile-name fixture generator (spaces, leading dashes, an embedded newline, a trailing space, unicode, flag-shaped names) that any census harness can be pointed at as a standing control. Zero-dependency Rust, no state. Use when a census or count will carry a verdict — corpus censuses, extraction totals, coverage counts — or when a count looks surprising. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.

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
    "skill_md_sha256": "b473181d746ed32638e28969886df50e5f611011d2f212ce68c013d45dab29e9"
  },
  "files": [
    {
      "digest": "sha256:80a1e1963570b3ec59a2e242e7f831bf39965a07f4884c8c1506e984b62ee3cc",
      "size": 160,
      "uri": "skill://local-census-reconcile/Cargo.lock"
    },
    {
      "digest": "sha256:1dd96e08549166c0773c466e88942cead74542f250f4100fa80bb7b61512becb",
      "size": 408,
      "uri": "skill://local-census-reconcile/Cargo.toml"
    },
    {
      "digest": "sha256:b473181d746ed32638e28969886df50e5f611011d2f212ce68c013d45dab29e9",
      "size": 5089,
      "uri": "skill://local-census-reconcile/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-census-reconcile/flake.lock"
    },
    {
      "digest": "sha256:63cc2c5ac1361ece5e7233cec0ac187e82003d34f36be66b2357e62a2b37ad60",
      "size": 1219,
      "uri": "skill://local-census-reconcile/flake.nix"
    },
    {
      "digest": "sha256:23dc20a175825683aad8545283d7add4e3c29b6e2a61f1184ef07e49331fb743",
      "size": 98,
      "uri": "skill://local-census-reconcile/rust-toolchain.toml"
    },
    {
      "digest": "sha256:97ff511969ec827389e8e3aa2a6024e6cabebadf116913b479d0877a36b1d330",
      "size": 571128,
      "uri": "skill://local-census-reconcile/scripts/census-reconcile"
    },
    {
      "digest": "sha256:c7ac724bb6d0922649be994a112a7e8cf11287ca2cd16932b565077b1d40ee94",
      "size": 481,
      "uri": "skill://local-census-reconcile/skill.yaml"
    },
    {
      "digest": "sha256:c2c22839197c2d21a2d33f71197f682915b1b660589ed7b00067917d292c71bb",
      "size": 13111,
      "uri": "skill://local-census-reconcile/src/json.rs"
    },
    {
      "digest": "sha256:6f33f4820714841d1e4692d4b688473a06240f7e082b39fdbfc99e773a822339",
      "size": 6648,
      "uri": "skill://local-census-reconcile/src/lib.rs"
    },
    {
      "digest": "sha256:cb45f5cee84425347547f099b5097801ad058af12fe943a2fd1837a014c05b59",
      "size": 4606,
      "uri": "skill://local-census-reconcile/src/main.rs"
    },
    {
      "digest": "sha256:8cb2b92cd460ce9981bd6d659f2235f5a78d3d66058dda236b4ddd36e3e25058",
      "size": 9413,
      "uri": "skill://local-census-reconcile/tests/cli.rs"
    }
  ],
  "frontmatter": {
    "description": "Reconcile a file count against an independent NUL-delimited enumeration before the count is reported: the driver counts a tree itself (filenames as data, never through a shell), takes the harness's count as an integer or from a shell-free command, and returns AGREE (exit 0) or DISAGREE (both counts printed, exit 1). Ships a hostile-name fixture generator (spaces, leading dashes, an embedded newline, a trailing space, unicode, flag-shaped names) that any census harness can be pointed at as a standing control. Zero-dependency Rust, no state. Use when a census or count will carry a verdict — corpus censuses, extraction totals, coverage counts — or when a count looks surprising. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.",
    "name": "local-census-reconcile"
  },
  "uri": "skill://local-census-reconcile/SKILL.md"
}
```
