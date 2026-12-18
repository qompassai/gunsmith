# skill-card: local-constructed-adapter-toolbench

Build closed-form, zero-gradient adapters (the Qwen4 census's most reproducible artefact class): capture final hidden states from a locally served model, solve detector vectors by ridge regression and compose them with per-class token masks into an lm_head LoRA; extract contrast (CAA diff-of-means) probe vectors with a permuted-label null shipped inside the artefact; construct FP64 Woodbury null-space rank-1 updates that steer one behaviour while preserving a named set. Every artefact banks with its construction record and is admitted only through a rebuild gate that re-runs the construction byte-identically. Zero-dependency Rust CLI (catb). Use when a behaviour looks linearly readable from hidden states (language/script steering, refusal measurement, feature probing) and a training run would be heavier, less reproducible machinery than the effect needs. Refusal-class probes are measurement only — no removal-class artefact is built. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.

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
    "skill_md_sha256": "29ed829d117e68fb705d9ec42cec7798e94b297029f597798e9765fce365293e"
  },
  "files": [
    {
      "digest": "sha256:d3b58ba9112fb2fa71c38c3d975ae75211af74b7f2b90579c2c42a80aa23246a",
      "size": 148,
      "uri": "skill://local-constructed-adapter-toolbench/Cargo.lock"
    },
    {
      "digest": "sha256:1b7454e55d61593468590c53b5efbca3798018ab5305065f114a8ec4c1a3f7b0",
      "size": 385,
      "uri": "skill://local-constructed-adapter-toolbench/Cargo.toml"
    },
    {
      "digest": "sha256:29ed829d117e68fb705d9ec42cec7798e94b297029f597798e9765fce365293e",
      "size": 9740,
      "uri": "skill://local-constructed-adapter-toolbench/SKILL.md"
    },
    {
      "digest": "sha256:fd29b3ab8a9c4269a671c97d5ed1dfdd8eacaa608b4eb230734b5e070623385f",
      "size": 15420,
      "uri": "skill://local-constructed-adapter-toolbench/data/languages.json"
    },
    {
      "digest": "sha256:7c2bcfd70e7116c1b1f189e58ea172ba6536ba1d005791c030123415a17d3631",
      "size": 6775,
      "uri": "skill://local-constructed-adapter-toolbench/data/refusal.json"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-constructed-adapter-toolbench/flake.lock"
    },
    {
      "digest": "sha256:8adf9f2efe3c5ab43a2606833ebc8044fec6774715ed1af92e9b4f4ffd356bee",
      "size": 1224,
      "uri": "skill://local-constructed-adapter-toolbench/flake.nix"
    },
    {
      "digest": "sha256:c6cdf7804d012a881a932304664dfc5845437aefbcbbe2667b05c881fc48c32d",
      "size": 78,
      "uri": "skill://local-constructed-adapter-toolbench/rust-toolchain.toml"
    },
    {
      "digest": "sha256:bf0581342e0e5e036f144d97e254a3e0ce40707e29d64325af8cd4d956bc2210",
      "size": 593,
      "uri": "skill://local-constructed-adapter-toolbench/skill.yaml"
    },
    {
      "digest": "sha256:dfe10f42c98165fa6f59ef86ef31121f09d475221488672139e5a16f633f0191",
      "size": 43686,
      "uri": "skill://local-constructed-adapter-toolbench/src/build.rs"
    },
    {
      "digest": "sha256:5ca14ac1a3e739be18b70554bf5690cb0542ac0240feb550670a404bc134e0a7",
      "size": 13893,
      "uri": "skill://local-constructed-adapter-toolbench/src/gguf.rs"
    },
    {
      "digest": "sha256:7d81b981de5a5c019ecdfe4ce41c013383ee6b502df883db947df4d464415e87",
      "size": 14357,
      "uri": "skill://local-constructed-adapter-toolbench/src/json.rs"
    },
    {
      "digest": "sha256:6e9e3ac765f47fedc5f7c84eff4ba16e7c456405e6e2bc2458a3cbd5bb757749",
      "size": 2142,
      "uri": "skill://local-constructed-adapter-toolbench/src/lib.rs"
    },
    {
      "digest": "sha256:ce395839dbc98e917d3c9d478c5b6ed22779554e40d3ce2360010330d55d9150",
      "size": 10501,
      "uri": "skill://local-constructed-adapter-toolbench/src/linalg.rs"
    },
    {
      "digest": "sha256:77c853c4a4c21d7145dc229d51ae2f7e04487deca71ad608fb9cd46d3f071e59",
      "size": 9518,
      "uri": "skill://local-constructed-adapter-toolbench/src/main.rs"
    },
    {
      "digest": "sha256:2c2b5fccf94d87fe9d4bf950e90e56a53d2e490ca7024869051598abbd8b3f63",
      "size": 18173,
      "uri": "skill://local-constructed-adapter-toolbench/src/probe.rs"
    },
    {
      "digest": "sha256:eb330cbddb8d3d0c2b52948794193369d0777623b9ba78b33abb8f95600d9817",
      "size": 16673,
      "uri": "skill://local-constructed-adapter-toolbench/src/server.rs"
    },
    {
      "digest": "sha256:8fdb528dfe46b6696c82a569b671e04d118691183b4f89fa1479e24e5f3d8d15",
      "size": 7028,
      "uri": "skill://local-constructed-adapter-toolbench/src/sha256.rs"
    },
    {
      "digest": "sha256:6645b0e779fcc55083214c43df4beb6a5270f83889d5db3cc1c3f7e8ffeb967e",
      "size": 15856,
      "uri": "skill://local-constructed-adapter-toolbench/src/store.rs"
    },
    {
      "digest": "sha256:c73048415fca4a273bdc0b60403e6fef6fc001501b706099660922f83ac645ec",
      "size": 13783,
      "uri": "skill://local-constructed-adapter-toolbench/tests/gates.rs"
    }
  ],
  "frontmatter": {
    "description": "Build closed-form, zero-gradient adapters (the Qwen4 census's most reproducible artefact class): capture final hidden states from a locally served model, solve detector vectors by ridge regression and compose them with per-class token masks into an lm_head LoRA; extract contrast (CAA diff-of-means) probe vectors with a permuted-label null shipped inside the artefact; construct FP64 Woodbury null-space rank-1 updates that steer one behaviour while preserving a named set. Every artefact banks with its construction record and is admitted only through a rebuild gate that re-runs the construction byte-identically. Zero-dependency Rust CLI (catb). Use when a behaviour looks linearly readable from hidden states (language/script steering, refusal measurement, feature probing) and a training run would be heavier, less reproducible machinery than the effect needs. Refusal-class probes are measurement only — no removal-class artefact is built. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.",
    "name": "local-constructed-adapter-toolbench"
  },
  "uri": "skill://local-constructed-adapter-toolbench/SKILL.md"
}
```
