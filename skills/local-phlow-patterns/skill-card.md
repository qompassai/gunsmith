# skill-card: local-phlow-patterns

Consult the estate's phlow pattern catalogue: a registry (cookbook-shaped YAML grammar, estate-authored) of phlow workflow, gate, and MCP tool-use patterns — bounded planner/coder/reviewer, operator-approved checks, phlowgard decide() fold, narrowing-only passports, era guard, single-sourced tool specs — each entry tagged, with a pattern statement, applicability, and its worked estate instance. Includes the design-patterns annex (wannier-shape cells: circuit breaker, saga, CQRS, adapter, bulkhead, and more, each with estate instance and counter-instance) and the rebuild-candidates annex (build-your-own-x categories filtered to estate correspondence, as clean-room brief seeds). Use when designing a phlow workflow, choosing a gate shape, declaring an MCP tool surface, or checking whether a pattern already has an estate instance before inventing one.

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
    "skill_md_sha256": "4eb7d7ea92d12e0f6e45167e50c4b186a72e785585f174a482ebf28175326b7a"
  },
  "files": [
    {
      "digest": "sha256:4eb7d7ea92d12e0f6e45167e50c4b186a72e785585f174a482ebf28175326b7a",
      "size": 5797,
      "uri": "skill://local-phlow-patterns/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-phlow-patterns/flake.lock"
    },
    {
      "digest": "sha256:9e25d1bd42daaa594e85cf115da4ae35e5ae3338a54a93bae1e45537703b8543",
      "size": 1053,
      "uri": "skill://local-phlow-patterns/flake.nix"
    },
    {
      "digest": "sha256:3d0de1afd64b649000ca9f9e308f78bb2acf32a227328e36f20b8348743d1d46",
      "size": 1223,
      "uri": "skill://local-phlow-patterns/references/design-patterns/LICENCE-LEDGER.md"
    },
    {
      "digest": "sha256:a240bd7be469e876be50356440a16c28485cf59d214dac6e32bb21a55cc6eb53",
      "size": 1176,
      "uri": "skill://local-phlow-patterns/references/design-patterns/adapter.md"
    },
    {
      "digest": "sha256:169d4120e994df492abb5359e8adb9775481aeb0fd6509c911bb625434a546a1",
      "size": 1221,
      "uri": "skill://local-phlow-patterns/references/design-patterns/anti-corruption-layer.md"
    },
    {
      "digest": "sha256:1e148120ec6b3118c552d6a2af333961a41e11cdc11f3cecac4dd8076fc20fbc",
      "size": 1201,
      "uri": "skill://local-phlow-patterns/references/design-patterns/append-only-log.md"
    },
    {
      "digest": "sha256:8170f8572119d8d7e7e8ee5b8a8cb1f06b9aee1a3fb6fe98e850377e58d7c472",
      "size": 1101,
      "uri": "skill://local-phlow-patterns/references/design-patterns/bulkhead.md"
    },
    {
      "digest": "sha256:7e5a63868478ece1ceb271bfab31b2db1e969408e91aed89bfbfd1ae2607ad93",
      "size": 1422,
      "uri": "skill://local-phlow-patterns/references/design-patterns/catalogue.yml"
    },
    {
      "digest": "sha256:e73b89425337367a82d7fc9cbe1c111f296383f5e49b8f464996c479dae0656e",
      "size": 1183,
      "uri": "skill://local-phlow-patterns/references/design-patterns/circuit-breaker.md"
    },
    {
      "digest": "sha256:b01d760d1539b7323b24e574b0fc4ae87829359e417cb7c148042d1e09f78966",
      "size": 1156,
      "uri": "skill://local-phlow-patterns/references/design-patterns/cqrs.md"
    },
    {
      "digest": "sha256:bcbc6c0e6b781face485fd5cae8d4c0e4c72e50d647a5d9a9b8556399178e0d8",
      "size": 1206,
      "uri": "skill://local-phlow-patterns/references/design-patterns/fail-closed-gateway.md"
    },
    {
      "digest": "sha256:ba6d9019798d2c533bfc12eb5bfb4423de2a8da2f6a795cdb890da0df54f3cb5",
      "size": 1069,
      "uri": "skill://local-phlow-patterns/references/design-patterns/idempotent-consumer.md"
    },
    {
      "digest": "sha256:6a49bced063c5d26d6387345c5e04665286f763c49ddd30becbd33eef73e2233",
      "size": 1199,
      "uri": "skill://local-phlow-patterns/references/design-patterns/saga.md"
    },
    {
      "digest": "sha256:202eb3a103334a7b69042528c286b66b94f1a2d216c5470aed43768989a4451d",
      "size": 1210,
      "uri": "skill://local-phlow-patterns/references/design-patterns/strangler-fig.md"
    },
    {
      "digest": "sha256:73280b482978e7aa7ca66089c0e9d5a52748c561db15855cf78da80a027db62c",
      "size": 6968,
      "uri": "skill://local-phlow-patterns/references/rebuild-candidates.yaml"
    },
    {
      "digest": "sha256:260f1b464b41c9183d9d3a26508c4ac43756ea5166ed76ecdb86cd8dcd44071b",
      "size": 1267,
      "uri": "skill://local-phlow-patterns/registry.schema.json"
    },
    {
      "digest": "sha256:b3e082682297e8fd1b8707b901902b78f100f2198e25696054d49963649d20c1",
      "size": 17816,
      "uri": "skill://local-phlow-patterns/registry.yaml"
    },
    {
      "digest": "sha256:252d4e59d39058c36053bff277de4d8f7b3e9a318420cbfb092207fce01465c5",
      "size": 6941,
      "uri": "skill://local-phlow-patterns/scripts/validate_registry.py"
    }
  ],
  "frontmatter": {
    "description": "Consult the estate's phlow pattern catalogue: a registry (cookbook-shaped YAML grammar, estate-authored) of phlow workflow, gate, and MCP tool-use patterns — bounded planner/coder/reviewer, operator-approved checks, phlowgard decide() fold, narrowing-only passports, era guard, single-sourced tool specs — each entry tagged, with a pattern statement, applicability, and its worked estate instance. Includes the design-patterns annex (wannier-shape cells: circuit breaker, saga, CQRS, adapter, bulkhead, and more, each with estate instance and counter-instance) and the rebuild-candidates annex (build-your-own-x categories filtered to estate correspondence, as clean-room brief seeds). Use when designing a phlow workflow, choosing a gate shape, declaring an MCP tool surface, or checking whether a pattern already has an estate instance before inventing one.",
    "name": "local-phlow-patterns"
  },
  "uri": "skill://local-phlow-patterns/SKILL.md"
}
```
