---
name: local-readonly-db-role
description: "Provision and verify a SELECT-only PostgreSQL role for agent read access: SELECT grants with default privileges covering future tables, denylist revokes for sensitive schemas and tables, read-only transaction default with a bounded statement timeout, credential hand-off through primo pass, idempotent reconcile with drift reporting, and two-layer verification (catalog metadata checks plus live-fire probes run as the role). Use when giving an agent standing read access to a project database, when auditing whether an existing reader role is still exactly SELECT-only, when a new sensitive table must be denylisted, or when rotating the reader credential. Trigger keywords: read-only role, agent_reader, SELECT-only, default privileges, denylist revoke, statement_timeout, default_transaction_read_only, pg_roles, has_table_privilege."
license: Apache-2.0
content_label: sfw
---


# Read-Only DB Role

## Purpose

One job: give an agent a PostgreSQL role it can query but cannot
hurt — and prove that, twice, before anyone calls it done.

Adapted 2026-11-10 (Owner ruling D-1158) from davidondrej's
`create-readonly-db-role`, hardened to estate standard: the source's
verification battery (which already distinguished the soft
read-only-transaction wall from the hard permission-denied wall) is
kept and split into two formal layers; a catalog-metadata layer, an
idempotent reconcile path, a pass-based credential hand-off, and
fail-closed rules the source left open (bypassrls, TEMP tables, role
memberships, column-level grants) are added here.

The threat model is the estate's own: agents already read Muse's
record databases through bounded, read-only SELECT tooling. This
skill is for the Owner's PROJECT databases (game backends, research
stores, any estate Postgres) where an agent needs standing read
access of its own. It is never a route into Muse's record
databases, and never a licence for agent-run production DDL.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-readonly-db-role/SKILL.md (~2234 est. tokens)
- references/create_role.sql — 8476 bytes
- references/emergency_revoke.sql — 1572 bytes
- references/verify_live.sh — 7092 bytes
- references/verify_metadata.sql — 8994 bytes
