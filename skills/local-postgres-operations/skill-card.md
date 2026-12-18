# skill-card: local-postgres-operations

Run PostgreSQL without losing data or blocking it: prove a point-in-time restore on a throwaway server, and change a live table without queueing every reader behind a lock. Ships a restore drill and a safe migration template. Use when setting up backups, before a schema change on a busy table, or when a database hangs. Not for how SQL is written (local-tiger-style-sql) or a read-only login for an agent (local-readonly-db-role).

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
    "skill_md_sha256": "b4809eca5e26de3c9e0a8a00a64423410194987648ddc37d6c3365038ab5a9a3"
  },
  "files": [
    {
      "digest": "sha256:b4809eca5e26de3c9e0a8a00a64423410194987648ddc37d6c3365038ab5a9a3",
      "size": 4366,
      "uri": "skill://local-postgres-operations/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-postgres-operations/flake.lock"
    },
    {
      "digest": "sha256:22f55b870dad7253faa3c8db71ca2ff412953ff2ef984c64d17adec70d715a21",
      "size": 1363,
      "uri": "skill://local-postgres-operations/flake.nix"
    },
    {
      "digest": "sha256:24295a9ea29ff641ce45be17616199ac2e0b87d7451f7697b38f6942ce5a4c9e",
      "size": 1129,
      "uri": "skill://local-postgres-operations/references/CENSUS.md"
    },
    {
      "digest": "sha256:580c03787a476224ab8d0e917d7b5989fb3b5ebd8c5b1aff77537919b5800df7",
      "size": 3155,
      "uri": "skill://local-postgres-operations/scripts/restore_drill.sh"
    },
    {
      "digest": "sha256:9731bd60347f3915147f96ebdd085f87df873262bfbf6659890769c6658ea895",
      "size": 459,
      "uri": "skill://local-postgres-operations/scripts/safe_change.sql"
    },
    {
      "digest": "sha256:75818588c210cea9096febe077fe60bf9178a7e646e7e978f76f897f3bfff320",
      "size": 3431,
      "uri": "skill://local-postgres-operations/tests/test_operations.py"
    }
  ],
  "frontmatter": {
    "description": "Run PostgreSQL without losing data or blocking it: prove a point-in-time restore on a throwaway server, and change a live table without queueing every reader behind a lock. Ships a restore drill and a safe migration template. Use when setting up backups, before a schema change on a busy table, or when a database hangs. Not for how SQL is written (local-tiger-style-sql) or a read-only login for an agent (local-readonly-db-role).",
    "license": "Apache-2.0",
    "name": "local-postgres-operations"
  },
  "uri": "skill://local-postgres-operations/SKILL.md"
}
```
