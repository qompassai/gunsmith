# skill-card: local-readonly-db-role

Provision and verify a SELECT-only PostgreSQL role for agent read access: SELECT grants with default privileges covering future tables, denylist revokes for sensitive schemas and tables, read-only transaction default with a bounded statement timeout, credential hand-off through primo pass, idempotent reconcile with drift reporting, and two-layer verification (catalog metadata checks plus live-fire probes run as the role). Use when giving an agent standing read access to a project database, when auditing whether an existing reader role is still exactly SELECT-only, when a new sensitive table must be denylisted, or when rotating the reader credential. Trigger keywords: read-only role, agent_reader, SELECT-only, default privileges, denylist revoke, statement_timeout, default_transaction_read_only, pg_roles, has_table_privilege.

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
    "skill_md_sha256": "1f04bebfa965059cf5aac2037dbd19d9c11a89f19c676ffa0ed5b0ca0e978a68"
  },
  "files": [
    {
      "digest": "sha256:1f04bebfa965059cf5aac2037dbd19d9c11a89f19c676ffa0ed5b0ca0e978a68",
      "size": 8971,
      "uri": "skill://local-readonly-db-role/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-readonly-db-role/flake.lock"
    },
    {
      "digest": "sha256:a2d644023e78d9f350118859685b3380a4fb8753bb692c516139773e51efbdd1",
      "size": 1146,
      "uri": "skill://local-readonly-db-role/flake.nix"
    },
    {
      "digest": "sha256:a7dcc2a09c36eaf198ba75899a3a64c0ad84e42c48037eb2278e315281bde499",
      "size": 8476,
      "uri": "skill://local-readonly-db-role/references/create_role.sql"
    },
    {
      "digest": "sha256:782387a58544bf40dbade1562dbc87686f7ef79f55c790c9a11b473c0a198d95",
      "size": 1572,
      "uri": "skill://local-readonly-db-role/references/emergency_revoke.sql"
    },
    {
      "digest": "sha256:21a3370ab999a2411dd40073f71b962aa14c9b037fa7eba224eb2374c61bf6cd",
      "size": 7092,
      "uri": "skill://local-readonly-db-role/references/verify_live.sh"
    },
    {
      "digest": "sha256:a4cf9d57aeb242b2c2e67300da00d47c3305d15b6187accf419f6b4889ff451a",
      "size": 8994,
      "uri": "skill://local-readonly-db-role/references/verify_metadata.sql"
    }
  ],
  "frontmatter": {
    "description": "Provision and verify a SELECT-only PostgreSQL role for agent read access: SELECT grants with default privileges covering future tables, denylist revokes for sensitive schemas and tables, read-only transaction default with a bounded statement timeout, credential hand-off through primo pass, idempotent reconcile with drift reporting, and two-layer verification (catalog metadata checks plus live-fire probes run as the role). Use when giving an agent standing read access to a project database, when auditing whether an existing reader role is still exactly SELECT-only, when a new sensitive table must be denylisted, or when rotating the reader credential. Trigger keywords: read-only role, agent_reader, SELECT-only, default privileges, denylist revoke, statement_timeout, default_transaction_read_only, pg_roles, has_table_privilege.",
    "license": "Apache-2.0",
    "name": "local-readonly-db-role"
  },
  "uri": "skill://local-readonly-db-role/SKILL.md"
}
```
