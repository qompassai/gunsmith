# skill-card: local-serve-preflight

Baseline validity for engine/model/serving comparisons: before any comparison battery runs, the baseline arm's binary identity, GPU residency on the named device, backend log evidence, and throughput floor are proven in the same run, and the run writes a terminal VALID/INVALID verdict artefact (serve-verdict/1). Ships serve_gate, a zero-dependency Rust checker that adjudicates a run's verdict artefact against its brief's declared floors (serve-gate/1 manifest). Use when commissioning, running, or reporting any brokered GPU engine/model comparison smoke or battery (llama.cpp vs SGLang, GGUF quant comparisons, serving-stack evaluations), when a smoke's numbers are about to be reported, or when a previous run's validity is in question. Explicitly NOT an MCP tool: no state, no enforcement daemon.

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
    "skill_md_sha256": "399ab7996859b41844bb0be1f3ec85e032f6c528158498f2ffb4a7a8e27e2bf9"
  },
  "files": [
    {
      "digest": "sha256:09657215d793cc52dc350608e5b8c9933d311770a1459949b1b3dcb54968237e",
      "size": 2068,
      "uri": "skill://local-serve-preflight/BRIEF-CLAUSE.md"
    },
    {
      "digest": "sha256:92a24a96732c7f5ad055d5aaf1c6192c99b0b13464b8560bcef9a0615408fb17",
      "size": 154,
      "uri": "skill://local-serve-preflight/Cargo.lock"
    },
    {
      "digest": "sha256:26ed4646b5182e934060926295c42a77fadf6703bd2a06b896ed3598766aad40",
      "size": 456,
      "uri": "skill://local-serve-preflight/Cargo.toml"
    },
    {
      "digest": "sha256:399ab7996859b41844bb0be1f3ec85e032f6c528158498f2ffb4a7a8e27e2bf9",
      "size": 6671,
      "uri": "skill://local-serve-preflight/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-serve-preflight/flake.lock"
    },
    {
      "digest": "sha256:05767e392bcd12807389bc8cb6ddf894c56001f4ce8bf7e6f120b8d2411319b4",
      "size": 1227,
      "uri": "skill://local-serve-preflight/flake.nix"
    },
    {
      "digest": "sha256:23dc20a175825683aad8545283d7add4e3c29b6e2a61f1184ef07e49331fb743",
      "size": 98,
      "uri": "skill://local-serve-preflight/rust-toolchain.toml"
    },
    {
      "digest": "sha256:53229fa754d969c7d0d4fafe726d22dcfbfdc146006c05c789053e7f66fbd69a",
      "size": 13147,
      "uri": "skill://local-serve-preflight/src/gate.rs"
    },
    {
      "digest": "sha256:232ac3adc174c77ea54f58b143a50e4a9d293a742af7b8cf6b2e68e24338d6ff",
      "size": 5140,
      "uri": "skill://local-serve-preflight/src/main.rs"
    },
    {
      "digest": "sha256:0810db0acf75512790ca28c9710ca16feeeb6a533e72d713c9eb9adfb5935578",
      "size": 14213,
      "uri": "skill://local-serve-preflight/src/manifest.rs"
    },
    {
      "digest": "sha256:1abca2d532b530cb89fdf0c5b085d3543477040cbb097499a9cd2c36de774136",
      "size": 7835,
      "uri": "skill://local-serve-preflight/src/sha256.rs"
    },
    {
      "digest": "sha256:a3ac5b835aa8cb01d05f9168ed6f879d2e91d55ff32321e42d19c735116bb4ee",
      "size": 26905,
      "uri": "skill://local-serve-preflight/src/verdict.rs"
    },
    {
      "digest": "sha256:653380951a83104bbd3b098772bb22737b57951834f1bc681cc9bfa3e1867c12",
      "size": 14921,
      "uri": "skill://local-serve-preflight/tests/adversarial.rs"
    },
    {
      "digest": "sha256:016842497772a04777682d9f5c5c3e450bc93005b60e6beab5584b497b87da03",
      "size": 7450,
      "uri": "skill://local-serve-preflight/tests/validation.rs"
    }
  ],
  "frontmatter": {
    "description": "Baseline validity for engine/model/serving comparisons: before any comparison battery runs, the baseline arm's binary identity, GPU residency on the named device, backend log evidence, and throughput floor are proven in the same run, and the run writes a terminal VALID/INVALID verdict artefact (serve-verdict/1). Ships serve_gate, a zero-dependency Rust checker that adjudicates a run's verdict artefact against its brief's declared floors (serve-gate/1 manifest). Use when commissioning, running, or reporting any brokered GPU engine/model comparison smoke or battery (llama.cpp vs SGLang, GGUF quant comparisons, serving-stack evaluations), when a smoke's numbers are about to be reported, or when a previous run's validity is in question. Explicitly NOT an MCP tool: no state, no enforcement daemon.",
    "license": "Apache-2.0",
    "name": "local-serve-preflight"
  },
  "uri": "skill://local-serve-preflight/SKILL.md"
}
```
