# skill-card: local-hyperfine-bench

The estate bench convention: any timing or peak-memory number cited as gate evidence (model trials, gate timings, ingest/census timings, before/after comparisons) is a hyperfine 2.0.0 run — warmup, ≥10 runs, JSON export with per-run peak memory — never a single-sample `time` reading. Covers the pinned install (Nix flake, primo seat), the wrapper invocation, and the exact shape of a compliant citation in a lane record. Use when a lane measures how long or how much memory a command takes and intends to cite the number, or when reviewing a record whose timing claims need checking.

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
    "skill_md_sha256": "d6cc809d76633b535cc75ce25404bc2347d6b1c969164e9eb8d483d0ef06a81c"
  },
  "files": [
    {
      "digest": "sha256:d6cc809d76633b535cc75ce25404bc2347d6b1c969164e9eb8d483d0ef06a81c",
      "size": 8040,
      "uri": "skill://local-hyperfine-bench/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-hyperfine-bench/flake.lock"
    },
    {
      "digest": "sha256:c1492d384fe83ce1d0c5192bf8164790d51c76370e8b69e0d754c925039e9773",
      "size": 1279,
      "uri": "skill://local-hyperfine-bench/flake.nix"
    },
    {
      "digest": "sha256:807cf40b8dacb26e8bc58944fa5f85d3cb080e13339f30c5195c6bfc6ccf92cd",
      "size": 1434,
      "uri": "skill://local-hyperfine-bench/scripts/hf-bench.sh"
    }
  ],
  "frontmatter": {
    "description": "The estate bench convention: any timing or peak-memory number cited as gate evidence (model trials, gate timings, ingest/census timings, before/after comparisons) is a hyperfine 2.0.0 run — warmup, ≥10 runs, JSON export with per-run peak memory — never a single-sample `time` reading. Covers the pinned install (Nix flake, primo seat), the wrapper invocation, and the exact shape of a compliant citation in a lane record. Use when a lane measures how long or how much memory a command takes and intends to cite the number, or when reviewing a record whose timing claims need checking.",
    "name": "local-hyperfine-bench"
  },
  "uri": "skill://local-hyperfine-bench/SKILL.md"
}
```
