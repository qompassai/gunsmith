---
name: local-postgres-operations
description: >-
  Run PostgreSQL without losing data or blocking it: prove a point-in-time
  restore on a throwaway server, and change a live table without queueing
  every reader behind a lock. Ships a restore drill and a safe migration
  template. Use when setting up backups, before a schema change on a busy
  table, or when a database hangs. Not for how SQL is written
  (local-tiger-style-sql) or a read-only login for an agent
  (local-readonly-db-role).
license: Apache-2.0
metadata:
  author: Qompass AI
  category: systems-admin
  content_label: sfw
---

# PostgreSQL Operations

Two things hurt most with a database: finding out the backup does not restore,
and a small change that freezes the site. Both can be rehearsed for free.

## Rehearse a restore

```
bash scripts/restore_drill.sh /some/new/folder
```

It builds a private server, keeps its log, takes a backup, deletes three
quarters of a table, and brings it back to the moment before. It listens on a
socket in that folder only, touches nothing else, and stops what it started.

A copy of last night is not enough. You also need the log since then
(`archive_mode`, `archive_command`), because that is what reaches the minute
before the mistake. For your own server:

1. Keep the backup and the log on a different machine, encrypted, with a
   lifetime someone chose.
2. Make `archive_command` refuse to overwrite a file and fail loudly. Watch
   `pg_stat_archiver` for `failed_count`.
3. Run `pg_verifybackup` after each backup.
4. Restore on a schedule, onto a spare server, and count rows. Write down how
   long it took: that is your real recovery time.
5. Never restore over the damaged server. Keep it until the new one is proven.

## Change a busy table

`ALTER TABLE` needs a lock that waits for running queries. While it waits,
every new query waits behind it. So set a limit and try again later:

```sql
SET lock_timeout = '2s';
```

`scripts/safe_change.sql` is a worked example:

1. Add the column with no rule, or a constant default. Both are instant.
2. Add the rule as `NOT VALID`. New rows obey it at once; old rows wait.
3. Fill in old rows in small batches, each its own transaction.
4. `VALIDATE CONSTRAINT`, which lets reads and writes go on.
5. Build indexes with `CREATE INDEX CONCURRENTLY`, outside a transaction. If it
   fails it leaves an invalid index behind: drop that and repeat.

Ship it in steps: add, write to both, move readers, then remove the old part in
a later release. Undoing must work at every step.

## When it hangs, look before you kill

```sql
SELECT pid, state, wait_event_type, pg_blocking_pids(pid) AS blocked_by,
       now() - xact_start AS open_for, left(query, 60) AS query
FROM pg_stat_activity WHERE state <> 'idle' ORDER BY xact_start;
```

Find the one at the head of the queue. It is often a forgotten open transaction
(`idle in transaction`). Use `pg_cancel_backend` before `pg_terminate_backend`,
and on a real server only with the owner's word.

## Limits

The drill proves the method and your installed version, not your own backups. It
switches off disk syncing for speed, so never reuse its settings.

## Validation note

`python3 tests/test_operations.py` runs the drill and then a live server:
12 checks, among them that a blocked change gives up in time and leaves
nothing behind, readers keep reading, the rule binds new rows first, and
validating before the backfill fails. Proved on PostgreSQL 18.7.

## Provenance

Clean-room adaptation, written 2026-12-17 for Pax's instruction set 7. Two
PostgreSQL skills were read for topics; PostgreSQL 18's behaviour on a
throwaway server was the reference. No source text, code or file was
copied, and no source code was run.

- https://github.com/full-stack-skills/database-skills (Apache-2.0,
  copyright the full-stack-skills authors, read at commit 9224639)
- https://github.com/magnus919/agent-skills (MIT, copyright Magnus
  Hedemark, read at commit 61f5575)

Each source skill was audited first with the skill-content audit: CLEAN,
every file used was read. Lane record: `references/CENSUS.md`. Where the
estate's rules differ from the sources, the estate's rules win:

- The restore is rehearsed and counted. The sources list backup commands.
- A live change always carries a lock limit.
- Ending a session on a real server needs the owner.
