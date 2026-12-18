# skill-card: local-job-guards

Job guards for local-model work: the guard contract for any local-model job or queue dispatch, local-model staffing, and overnight runs on primo — heartbeat cadence into worker-watch, per-unit step and wall-clock budgets, the no-progress breaker (progress token unchanged across 3 checks), restart cap 2 from checkpoint, per-job timeboxes and queue hard stops, workdir disk caps, the endpoint circuit breaker (3 failed health checks), fail-closed trips with STATUS reasons, and checkpoint + idempotent resume. Codified from the proven night-20261116 queue (D-1667/D-1668/D-1669) with per-guard evidence verdicts; untested trip paths are labelled UNTESTED, never proven. Use whenever dispatching, staffing, briefing, or supervising a job that runs on local models (rose/phlow/gauntlet-style runners), a sequential overnight queue, or any long unattended local job.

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
    "skill_md_sha256": "eceef93a20968d89fac3e6263ec7ada7aa0fa5f519cd79e0e41326956cb3295c"
  },
  "files": [
    {
      "digest": "sha256:eceef93a20968d89fac3e6263ec7ada7aa0fa5f519cd79e0e41326956cb3295c",
      "size": 12922,
      "uri": "skill://local-job-guards/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-job-guards/flake.lock"
    },
    {
      "digest": "sha256:c7f33a63a8f37eb143bac3d494f90e866c79969456bdac06aa05669c8a469e5a",
      "size": 1476,
      "uri": "skill://local-job-guards/flake.nix"
    },
    {
      "digest": "sha256:24c817fc8801dd10e64d9aed6a920f01ed3269bc6869608be89d57fb3ae2e1fc",
      "size": 9613,
      "uri": "skill://local-job-guards/references/EVIDENCE-20261116.md"
    },
    {
      "digest": "sha256:4834e782ba5b4c00af9eb1e5fe03e4b253cbb9b5c19a5d7cd125470e10606741",
      "size": 5273,
      "uri": "skill://local-job-guards/references/guard.sh"
    },
    {
      "digest": "sha256:5fd81aea0950c0d069c670b09fbf0fdd58d7717e8a118bccdf18ca2d9a35c2bd",
      "size": 2056,
      "uri": "skill://local-job-guards/references/job-wrapper-template.sh"
    },
    {
      "digest": "sha256:c0200e8010ecabd431bb4fae55bd51066553ee2279380670145b038bf2640433",
      "size": 3992,
      "uri": "skill://local-job-guards/references/run-queue.sh"
    }
  ],
  "frontmatter": {
    "description": "Job guards for local-model work: the guard contract for any local-model job or queue dispatch, local-model staffing, and overnight runs on primo — heartbeat cadence into worker-watch, per-unit step and wall-clock budgets, the no-progress breaker (progress token unchanged across 3 checks), restart cap 2 from checkpoint, per-job timeboxes and queue hard stops, workdir disk caps, the endpoint circuit breaker (3 failed health checks), fail-closed trips with STATUS reasons, and checkpoint + idempotent resume. Codified from the proven night-20261116 queue (D-1667/D-1668/D-1669) with per-guard evidence verdicts; untested trip paths are labelled UNTESTED, never proven. Use whenever dispatching, staffing, briefing, or supervising a job that runs on local models (rose/phlow/gauntlet-style runners), a sequential overnight queue, or any long unattended local job.",
    "license": "Apache-2.0",
    "name": "local-job-guards"
  },
  "uri": "skill://local-job-guards/SKILL.md"
}
```
