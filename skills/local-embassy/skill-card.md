# skill-card: local-embassy

Work on Embassy embedded-task apps, estate shape: framework-free core crate (domain store) + surface crate alone pinning embassy-executor =0.10.0 (host route: platform-std + executor-thread), owning Executor bootstrap and #[task] producer/consumer pair over embassy-sync statics (Mutex + Signal, pin =0.9.0) with embassy-time pacing (pin =0.5.2, std driver), exercised headlessly by running real executor on a std thread, asserting on consumer's report over mpsc bridge. Covers executor/platform model (exactly one platform; no arch-std feature in 0.10.0), task/Spawner model, feature graph, checked procedures for creating an embedded-task app from ardor scaffold / wannier cell, adding a task, upgrading pinned crate set. Use: writing/reviewing an Embassy app, embassy-executor Executor, #[task] function, or embassy-sync / embassy-time surface. Trigger keywords: embassy, embassy-executor, embassy-sync, embassy-time, Executor, Spawner, task macro, platform-std, embedded, embedded-task.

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
    "skill_md_sha256": "77585e0e1342441a991fe5d7b3130f3a201dd90b388f365692f5a2efa5fdfc48"
  },
  "files": [
    {
      "digest": "sha256:77585e0e1342441a991fe5d7b3130f3a201dd90b388f365692f5a2efa5fdfc48",
      "size": 11388,
      "uri": "skill://local-embassy/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-embassy/flake.lock"
    },
    {
      "digest": "sha256:742cfe21d26bdd963a48bffd88747c0a2aa2924ac1ffd75185a8abdaaa2fb443",
      "size": 1190,
      "uri": "skill://local-embassy/flake.nix"
    },
    {
      "digest": "sha256:9ebddbc5c001e2f3e2ae1954321c8062ff4e166b594446e7a907129f326f17ed",
      "size": 11342,
      "uri": "skill://local-embassy/references/docs-digest.md"
    },
    {
      "digest": "sha256:975774d93ab144eaa0d8a434afb63ea5d62a9d3c27585774a0f8b8366ad5b095",
      "size": 1047,
      "uri": "skill://local-embassy/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Embassy embedded-task apps, estate shape: framework-free core crate (domain store) + surface crate alone pinning embassy-executor =0.10.0 (host route: platform-std + executor-thread), owning Executor bootstrap and #[task] producer/consumer pair over embassy-sync statics (Mutex + Signal, pin =0.9.0) with embassy-time pacing (pin =0.5.2, std driver), exercised headlessly by running real executor on a std thread, asserting on consumer's report over mpsc bridge. Covers executor/platform model (exactly one platform; no arch-std feature in 0.10.0), task/Spawner model, feature graph, checked procedures for creating an embedded-task app from ardor scaffold / wannier cell, adding a task, upgrading pinned crate set. Use: writing/reviewing an Embassy app, embassy-executor Executor, #[task] function, or embassy-sync / embassy-time surface. Trigger keywords: embassy, embassy-executor, embassy-sync, embassy-time, Executor, Spawner, task macro, platform-std, embedded, embedded-task.",
    "name": "local-embassy"
  },
  "uri": "skill://local-embassy/SKILL.md"
}
```
