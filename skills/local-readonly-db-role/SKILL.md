---
name: local-readonly-db-role
description: "Provision and verify a SELECT-only PostgreSQL role for agent read access: SELECT grants with default privileges covering future tables, denylist revokes for sensitive schemas and tables, read-only transaction default with a bounded statement timeout, credential hand-off through primo pass, idempotent reconcile with drift reporting, and two-layer verification (catalog metadata checks plus live-fire probes run as the role). Use when giving an agent standing read access to a project database, when auditing whether an existing reader role is still exactly SELECT-only, when a new sensitive table must be denylisted, or when rotating the reader credential. Trigger keywords: read-only role, agent_reader, SELECT-only, default privileges, denylist revoke, statement_timeout, default_transaction_read_only, pg_roles, has_table_privilege."
license: Apache-2.0
metadata:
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

## The access contract (agree before any SQL runs)

Four decisions, made with the Owner, recorded in the project:

1. **Role name and database.** One role per (database, purpose).
2. **In-scope schemas.** Only named schemas get USAGE + SELECT.
   Everything else is denied by absence of a grant — the strong
   wall. Never grant USAGE on a schema that holds secrets just to
   revoke its tables afterwards.
3. **Denylist.** Tables inside in-scope schemas the role must never
   read (credentials, tokens, webhook payloads, identity/PII).
   When in doubt, a table is denylisted; un-denylisting is the
   Owner's call.
4. **TEMP posture.** Dedicated agent database: TEMPORARY revoked
   from PUBLIC, re-granted to named working roles. Shared database:
   temp tables stay creatable (PostgreSQL grants TEMPORARY to
   PUBLIC and privileges are additive — there is no per-role
   revoke), recorded as an accepted, bounded exception.

Defaults that are not negotiable: `statement_timeout` set (10s
unless the Owner approves a workload-specific value),
`default_transaction_read_only = on`, connection limit set,
`NOBYPASSRLS`, no role memberships.

## Workflow

1. **Render the SQL.** Copy `references/create_role.sql` into the
   target project's database docs folder, substitute every
   `__TOKEN__`, keep its comments (what changes, why, how to apply,
   verify, revert — the rendered file is the change record).
2. **Set the credential in pass first.**
   `pass generate db/<project>/<role> >/dev/null` — `pass generate`
   echoes the new password on stdout, so discard it; the applier
   later sets it on the role by reading it back from pass (exact
   command in the SQL header). The password never appears in chat,
   a log, the SQL file, or a commit.
3. **Apply.** Agents apply ONLY to scratch/dev databases they own.
   Production application is the Owner's hands, always. Muse
   record databases: never, under any circumstances.
4. **Layer A — metadata verification.** Run
   `references/verify_metadata.sql` as a privileged role. Eleven
   checks: role attributes, role settings, zero memberships, zero
   write privileges anywhere (one named exclusion:
   `pg_catalog.pg_settings`, whose stock PUBLIC UPDATE grant only
   ever changes the caller's own session settings — a SET
   equivalent, not a data write), zero schema CREATE, USAGE confined to
   scope, denylist blocked at table AND column level, SELECT
   coverage complete in scope, default privileges present for
   future tables, database privileges as intended. Save the
   manifest query's output (the effective SELECT set) in the
   project.
5. **Layer B — live-fire verification.** Run
   `references/verify_live.sh` (it pulls the credential from pass
   and connects AS the role): SELECT on an allowed table returns a
   count; INSERT/DELETE fail on the soft wall; with the transaction
   forced read-write, DELETE/INSERT/CREATE TABLE fail on the hard
   wall (`permission denied`); TEMP matches the agreed posture; the
   denylisted table and an out-of-scope table refuse SELECT. Every
   probe must fail with the RIGHT error — a write that fails for an
   unrelated reason is not evidence either wall exists.
6. **Verdict.** Both layers fully green → the role is VERIFIED;
   report the check/probe counts and the manifest location. Any
   deviation → the role is **NOT VERIFIED**, with the failing checks
   named. "Role created" is never a success report.
7. **Reconcile / audit re-runs.** Re-running the rendered
   `create_role.sql` is idempotent: its reconcile step (section 2,
   right after role creation) strips existing object grants first,
   so re-application removes drift as well as
   adding missing grants. Then re-run both layers and diff the new
   manifest against the saved one: unrecognised tables are drift;
   a new sensitive table in the manifest is denylisted in the same
   change that created it — default privileges auto-grant SELECT on
   future tables, so the denylist is a living list, not a one-time
   step. Report drift explicitly; never silently absorb it.
8. **Rotation.** Owner (or applier) generates the new password in
   pass, applies the `ALTER ROLE ... PASSWORD` hand-off from the
   SQL header, re-runs Layer B only. The old password leaves no
   trace in any file.
9. **Usage notes are per-project.** Key tables and query patterns
   for a given database live in that project's docs/skill, not
   here. This skill provisions and verifies the door; it does not
   catalogue what is behind it.

## If a write probe ever succeeds

Stop. That is a broken wall, not a flaky test. Run
`references/emergency_revoke.sql` (kill the role's sessions, strip
privileges, NOLOGIN), tell the Owner plainly which probe succeeded,
and re-provision from step 1 only after the cause is understood.

## Output Contract

- A rendered SQL file in the project's database docs (template
  itself is never applied, never committed with a password — it
  contains none).
- Layer A output: 11 checks, all `ok = true`, plus the saved
  effective-SELECT manifest.
- Layer B output: the probe list, all PASS, with the two walls
  distinguished by their error strings.
- A verdict word: VERIFIED only when both layers are green;
  otherwise NOT VERIFIED with named failures.
- Drift on re-runs is reported as a named list, never folded into
  "all good".

## Operating Rules

1. **Fail closed.** A check that cannot run is a failed check. A
   probe whose error matches neither wall is a failed probe. An
   unverifiable role is NOT VERIFIED, never "probably fine".
2. **No bypassrls, ever.** If row-level security returns no rows,
   the fix is an Owner-written policy for the role. `bypassrls`
   silently converts a grant question into a data question.
3. **No memberships.** The role belongs to no other role; all
   privilege is direct and therefore auditable in one place.
   (Memberships are also how a "read-only" role quietly inherits a
   write grant added to some group later.)
4. **Column grants are grants.** A table-level REVOKE does not
   remove column-level SELECT; Layer A checks `attacl` on every
   denylisted table for exactly this leak.
5. **Passwords live in pass only.** Generated there, read from
   there at apply/connect time, never typed into chat, echoed,
   logged, or written into SQL, config, or commits.
6. **Agents never run production DDL, and never touch Muse's
   record databases with this skill.** Scratch/dev databases the
   agent owns are the only agent-applied targets.
7. **Bounded by construction.** `statement_timeout` and a
   connection limit are part of the role, not tuning afterthoughts;
   raising either is an Owner-approved, recorded change.
8. **The denylist moves with the schema.** Any change that creates
   a sensitive table in an in-scope schema carries its
   `REVOKE SELECT` in the same change. A reconcile run that finds
   an un-denylisted sensitive table treats it as an incident, not
   housekeeping.
