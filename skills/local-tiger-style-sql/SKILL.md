---
name: local-tiger-style-sql
description: >
  Write or review SQL in the Owner's Tiger Style: safety-first SQL standard with explicit result contracts, constraints as the schema-level assertion system, bounded queries, and disciplined transaction and migration ownership. Use when writing, regenerating, refactoring, reviewing, or debugging SQL - schema DDL, migrations, queries, and PL/pgSQL - with PostgreSQL as the house dialect. Toolchain pairing: postgres-language-server for LSP (schema-aware completion, EXPLAIN-backed type checking, safety linting), sqruff for linting and formatting (plus its connection-free LSP), psql for the terminal workflow. Covers contract-first query design, parameterization as the injection boundary, NULL three-valued-logic discipline, money-as-numeric typing, deterministic ordering, and half-adversarial test splits. Trigger keywords: migration, constraint, NULL, injection, EXPLAIN, transaction, index, upsert, search_path. See references/TIGER_STYLE_SQL.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires PostgreSQL 18 (17 supported) with postgres-language-server and sqruff for full LSP, lint, and formatting support; psql ships with PostgreSQL. Built for Neovim with the Owner's diver config (lsp/postgres_ls, lsp/sqruff_ls, formatters/sqruff, lua/dap/postgres); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: sql
    lsp: postgres-language-server,sqruff
    formatter: sqruff
    dap: pldebugger
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style SQL

## Purpose

Apply the Owner's Tiger Style standard to SQL. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_SQL.md](references/TIGER_STYLE_SQL.md); this
file is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the dialect and server version up front: PostgreSQL 18 is the
   house dialect and reference runtime. One house dialect per project,
   pinned in `.sqruff` (`dialect = postgres`); ANSI-portable SQL where the
   semantics are identical, and every deliberate PostgreSQL-ism is a
   choice, not an accident.
2. Lay files out as migrations (immutable, numbered, forward-only),
   schema definitions, named queries, and tests. A migration states its
   purpose, its lock and runtime expectations, and whether it is safe to
   re-run.
3. Treat constraints as the assertion system: `NOT NULL`, `CHECK`,
   `UNIQUE`, and foreign keys reject bad state on every write path,
   including the ones no application code mediates. Application checks
   are a second layer, never the only one.
4. Bound everything: row counts with `LIMIT` plus a deterministic
   `ORDER BY`, batch sizes for bulk writes, and `statement_timeout`,
   `lock_timeout`, and `idle_in_transaction_session_timeout` on every
   session that serves traffic.
5. Review against the checklist below before calling the SQL done.

## Operating Rules

- **Contracts first.** Every query declares its result shape: columns,
  types, grain (one row per what), NULLability, ordering, and maximum
  rows. Every statement answers: permitted inputs, rejected inputs, max
  work, what state changes, and whether failure leaves state unchanged
  (one transaction) or partial (documented, with a recovery path).
- **Parameterize everything.** Values reach the database only as bound
  parameters (`$1`, driver placeholders). String-built SQL with runtime
  values is forbidden. Identifiers cannot be bound parameters: dynamic
  identifiers come from an allowlist and are quoted (`format('%I')` /
  `quote_ident`), never concatenated raw.
- **NULL is a hazard, not a default.** Three-valued logic is handled
  deliberately: `IS NULL` / `IS DISTINCT FROM` for comparisons, never
  `= NULL`; `NOT IN` over a nullable column is forbidden; aggregates'
  NULL-skipping is stated, not discovered. `COALESCE` at trust
  boundaries, with the fallback's meaning documented.
- **Types carry units and meaning.** Money is `numeric` with an explicit
  scale (or integer minor units) — never `float`/`double`. IDs are
  `bigint` or UUID, never `int` by habit. Time is `timestamptz`, stored
  in UTC. Precision and scale are part of the column's contract.
- **Determinism:** every result contract that returns rows carries an
  explicit `ORDER BY` ending in a unique tiebreaker. No reliance on
  physical order, index order, or `GROUP BY` output order. `LIMIT`
  without `ORDER BY` is a defect, not a shortcut.
- **Transactions:** short, single-purpose, one owner. Know the isolation
  level you are running and why; lock rows in a consistent order;
  `SELECT ... FOR UPDATE` deliberately, with `NOWAIT`/`SKIP LOCKED`
  chosen on purpose. A failed statement aborts the transaction — handle
  SQLSTATEs at the boundary and retry the whole transaction, never a
  fragment, on serialization failures.
- **State and mutation:** DDL and DML are different disciplines.
  Migrations are immutable history once merged; schema evolves by
  expand → backfill (bounded batches) → contract. PostgreSQL's
  transactional DDL is used deliberately, and the statements that cannot
  run in a transaction (`CREATE INDEX CONCURRENTLY`, some `ALTER TYPE`
  operations) are marked as such in the migration.
- **Performance:** `EXPLAIN (ANALYZE, BUFFERS)` before a query is called
  fast; compare estimated vs actual rows. Indexes are designed (key
  order, covering columns, partial predicates), not sprinkled. N+1 query
  patterns are an anti-pattern; one set-based statement replaces a loop
  of lookups.
- **Security:** least-privilege roles — the application role cannot run
  DDL, own tables, or bypass row security. `SECURITY DEFINER` functions
  pin `search_path`. `search_path` itself is set explicitly per role and
  session; it is an attack surface, not a convenience. `COPY ... TO
  PROGRAM` and server-side file access are superuser territory and never
  reachable from application roles.
- **Names:** `lower_snake_case` for all identifiers; never quoted
  mixed-case names. Tables are plural nouns, columns singular; foreign
  keys are `<referent>_id`; constraints and indexes carry meaningful
  prefixed names (`pk_`, `fk_`, `uq_`, `ck_`, `ix_`) — constraint names
  appear in error messages, so they are documentation.
- **Formatting:** one formatter — sqruff (`sqruff fix`), dialect pinned
  in `.sqruff`, version pinned and recorded. Keywords uppercase, 4-space
  indent, one clause per line in non-trivial statements, 100-column
  review target. Never hand-format against the tool's output.
- **Comments explain why**, not what. File headers state purpose,
  dialect, owner, and re-run behavior; `COMMENT ON` carries the schema's
  own documentation; constraint comments record the rule being enforced.

## Output Contract

SQL you produce for the Owner must: run on the declared PostgreSQL version
under the pinned dialect, declare a result contract for every query,
reject invalid state through constraints (not only application checks),
bind every runtime value as a parameter, carry explicit `ORDER BY` on
every ordered contract, bound rows/batches/timeouts with named values,
keep migrations immutable and re-runnable or honestly marked one-shot,
and pass the review checklist.

## Review Checklist

- [ ] Dialect, server version, and tool versions declared and pinned.
- [ ] Every query states columns, grain, NULLability, ordering, max rows.
- [ ] Constraints enforce the invariants on every write path.
- [ ] All runtime values bound as parameters; dynamic identifiers allowlisted and quoted.
- [ ] NULL semantics deliberate in predicates, joins, aggregates, and constraints.
- [ ] Money `numeric`, time `timestamptz`, IDs sized for growth.
- [ ] Transactions short with a stated isolation level; lock order consistent.
- [ ] `EXPLAIN (ANALYZE, BUFFERS)` evidence for performance-sensitive queries.
- [ ] Roles least-privilege; `search_path` pinned; no DDL rights for the app role.
- [ ] Migrations immutable, batched where bulk, honest about non-transactional steps.
- [ ] One formatter (sqruff), statements ≤ ~70 lines or decomposed into named CTEs.
