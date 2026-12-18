# skill-card: local-lane-record-gate

The record gate: a lane is complete only when its record exists at the brief-named path and carries its gate verdicts. Ships lane_record_check, a zero-dependency Rust checker that classifies an expected record (or a manifest of them) as PRESENT (exists, gate section + verdict tokens, required sections found), MISSING (no file at the path), or HOLLOW (a file exists but records no gate outcome — the silent-completion shape). Use when accepting a lane's completion, writing a consolidated/coordinator accounting, closing out a fan-out, or auditing whether finished work can actually be claimed. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.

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
    "skill_md_sha256": "9f9bb101cfaab70d034f471b4511cd6eed4141fd314b4921daad6f15b0390bff"
  },
  "files": [
    {
      "digest": "sha256:12fbfa86affc75c060b2e226768d80a7bb9b8e91ca946bba3129effd23ff2934",
      "size": 161,
      "uri": "skill://local-lane-record-gate/Cargo.lock"
    },
    {
      "digest": "sha256:7ae1a576313928b22c8ecbc4f5a59eadcaf924a9d84a2f489922dbde1f505d91",
      "size": 427,
      "uri": "skill://local-lane-record-gate/Cargo.toml"
    },
    {
      "digest": "sha256:9f9bb101cfaab70d034f471b4511cd6eed4141fd314b4921daad6f15b0390bff",
      "size": 8024,
      "uri": "skill://local-lane-record-gate/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-lane-record-gate/flake.lock"
    },
    {
      "digest": "sha256:9eb2282baa2846e3357d19b1026deb33432f397f3924f2d2d8c3defa7098d4fd",
      "size": 1230,
      "uri": "skill://local-lane-record-gate/flake.nix"
    },
    {
      "digest": "sha256:23dc20a175825683aad8545283d7add4e3c29b6e2a61f1184ef07e49331fb743",
      "size": 98,
      "uri": "skill://local-lane-record-gate/rust-toolchain.toml"
    },
    {
      "digest": "sha256:e4302cd106d50fdeafe8e9be14ca97b49e38a057f3de79f182399b9717fb5051",
      "size": 66,
      "uri": "skill://local-lane-record-gate/rustfmt.toml"
    },
    {
      "digest": "sha256:7e94a32878991c987796d18fc99d588fd31d440b031a21923419982ad27b1051",
      "size": 546,
      "uri": "skill://local-lane-record-gate/skill.yaml"
    },
    {
      "digest": "sha256:bac4eda48d07428cac4c30be6d048f215e0d84d95c8106a897b3372a16df0b92",
      "size": 14813,
      "uri": "skill://local-lane-record-gate/src/lib.rs"
    },
    {
      "digest": "sha256:9d6070d2f10865fec0e0f7e8891a63331a4b16f88d9cfc0c6af72f2e8caa957a",
      "size": 5606,
      "uri": "skill://local-lane-record-gate/src/main.rs"
    },
    {
      "digest": "sha256:495ee22e7485eab848b5e32505135e3b319bfd50a70cd6596e37b77216bf9cb8",
      "size": 9073,
      "uri": "skill://local-lane-record-gate/tests/record_gate.rs"
    }
  ],
  "frontmatter": {
    "description": "The record gate: a lane is complete only when its record exists at the brief-named path and carries its gate verdicts. Ships lane_record_check, a zero-dependency Rust checker that classifies an expected record (or a manifest of them) as PRESENT (exists, gate section + verdict tokens, required sections found), MISSING (no file at the path), or HOLLOW (a file exists but records no gate outcome — the silent-completion shape). Use when accepting a lane's completion, writing a consolidated/coordinator accounting, closing out a fan-out, or auditing whether finished work can actually be claimed. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.",
    "name": "local-lane-record-gate"
  },
  "uri": "skill://local-lane-record-gate/SKILL.md"
}
```
