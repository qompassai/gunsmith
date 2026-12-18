<!-- TIGER_STYLE_SQL.md — Independent language adaptation; no active scripts. -->
# Tiger Style for SQL

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** PostgreSQL 18 (17 supported) · **Review
targets:** 100 columns, 70 lines/statement · **Platform:** Arch Linux. Version-specific behavior is called out.

An independent adaptation of TigerBeetle's Tiger Style, not an official
standard. A query is a contract over a result shape; a schema is the
assertion system keeping every write path honest. **MUST** = safety
requirement, **SHOULD** = default changeable for a documented reason.
Targets are review aids — never damage formatter output for a metric.

Every query declares columns/types, grain (one row per what),
NULLability, ordering, maximum rows. Every schema declares invariants;
every write its transaction boundary. Record input → validation →
bounded computation → validated change → commit → cleanup, and whether
failure leaves state unchanged (default: one transaction, rolled back
whole), partial, or needing recovery — and why, if not unchanged.

## Dialect and toolchain

Declare dialect, server major, minor floor, tool versions.
**House dialect: PostgreSQL** (`.sqruff`: `dialect = postgres`); new
work targets 18, 17 supported. PostgreSQL 19 was beta/not a target
when reviewed 2026-10-14 (18.6 latest update, 2026-08-13);
PostgreSQL 14 reached end of life 2026-11-12 — do not target it. Five
years' support per major; run the latest minor. ANSI-portable where
semantics are identical; PostgreSQL features (`RETURNING`,
`ON CONFLICT`, identity, `timestamptz`, `jsonb`) used deliberately,
never unpointable in review. Other-engine files say so and are tested
there.

Toolchain (pin yours): **postgres-language-server** 0.27.0, primary
LSP (schema completion, syntax diagnostics, `EXPLAIN`-backed type
checking needing a database, safety linter, formatter); **sqruff**
0.41.0 (2026-10-06), lint/format gate and connection-free LSP —
formatter of record because formatting must not depend on a live
database; never enable both LSP formatters. **psql** with
`ON_ERROR_STOP`; **pldebugger** (`pldbgapi`, preloaded, not DAP; diver
`lua/dap/postgres`) for PL/pgSQL. sqls evaluated, not chosen (Detail
Files).

## Files, migrations, and state

Four lifetimes: **migrations** (numbered, append-only, one logical
change; merged ones never edited — correct by a later migration),
**schema reference** (current shape, checked against the chain),
**queries** (named, with the code owning their contract),
**tests/seeds** (idempotent or honestly one-shot, saying which).
Headers state purpose, dialect, owner, re-run behavior; a migration
does exactly its header, in order. Shape, backfill, and constraint
steps are separate, with separate failure stories.

DDL (contract) and DML (data) ship separately: DDL reviewed for
compatibility, DML for bounds/lock time. Breaking changes:
**expand → migrate → contract** (add nullable/defaulted, bounded
backfill, switch readers/writers, remove later; intermediates valid).
Migrations run in one transaction by default — PostgreSQL DDL is
mostly transactional. Name exceptions: `CREATE INDEX CONCURRENTLY`
and some `ALTER TYPE ... ADD VALUE` cannot run in a transaction;
plain `CREATE INDEX` on a large table write-blocks throughout. State
strongest lock and duration class; schedule table-rewriting `ALTER`s.
No manual production edits without a promptly following migration.

## Assertions as constraints

The schema asserts on **every** write path — app, migration, psql,
future service. Application validation is layer two (error quality,
cross-system rules); if the database accepts a state, some path writes
it. `NOT NULL` by default; nullable only for real absence, meaning in
header/`COMMENT ON`. Named `CHECK`s: ranges, sign, cross-column
(`ended_at >= started_at`), states — the name is the 3 a.m. error.
`UNIQUE` states identity (prefer true natural keys; surrogate without
unique invites duplicates). Foreign keys state the graph, actions
deliberate (`RESTRICT` default, `CASCADE` documented blast radius).
`EXCLUSION`/partial unique indexes cover overlapping ranges and
unique-while-active. On large tables add constraints `NOT VALID`,
clean in bounded batches, then `VALIDATE CONSTRAINT`.

## Bound everything

Rows, batches, time, lock waits — separately. **Rows:** named-maximum
`LIMIT` plus deterministic `ORDER BY`; keyset pagination
(`(created_at, id) > ($1, $2)`) over `OFFSET`, which re-scans its
prefix. **Batches:** bulk writes/backfills in named-size batches,
committed per batch where allowed, progress observable. **Time:**
`statement_timeout`, `lock_timeout`,
`idle_in_transaction_session_timeout` on traffic sessions (role/`SET
LOCAL`); long reports get their own larger budget. **Inputs:** `IN`/
array parameters have validated maxima. **Transfer:** aggregate,
keyset-page, or stream via an owned, closed cursor — never return
more than the caller can hold.

## Control flow and statement design

Set logic: one statement, nameable stages. Per-row queries (host or
PL/pgSQL) are N+1 and a bound violation awaiting growth. `CASE` is
total (`ELSE` deliberate, even if NULL); `UNION ALL` default, dedup
justified; joins are control flow (inner filters, `LEFT` manufactures
NULLs, cross join claims cardinality). PL/pgSQL only for orchestration
the set language cannot express — bounded loops, early guard raises;
cursor-per-row DML is re-examined as a set statement.

Explicit columns always (`SELECT *` = "whatever the table is today").
Past ~70 lines/one idea, named CTEs whose names are exact claims.
Explicit `JOIN ... ON`; comma joins forbidden. Sargable predicates:
indexed column bare, function wraps need matching expression indexes.
Fixed statement text with bound parameters keeps plans and
`pg_stat_statements` meaningful. `GROUP BY` keys are the grain;
non-aggregated columns depend on them by key, not optimism.

## Errors and transaction failure

Any error aborts the transaction (25P02 until rollback/savepoint
rollback). One transaction, one outcome; check every statement —
ignore-errors modes are forbidden outside scratch. By SQLSTATE at the
interpreting boundary: 23505 unique is often an expected race
(`ON CONFLICT`, read-then-decide); 23514 check / 23502 not-null are
bugs, not raw user errors. 40001 serialization / 40P01 deadlock:
retry the **whole** transaction, bounded with backoff, never a
fragment. Savepoints delimit recoverable units with owner and partial
story; PL/pgSQL `EXCEPTION` blocks are costly implicit savepoints,
not hot-path control flow. `RAISE` at the deserved level, naming the
rule/constraint.

## NULL and three-valued logic

NULL is absence: comparisons yield UNKNOWN — `WHERE` false, `CHECK`
true. Every rule follows.

- Never `= NULL`/`<> NULL`. Use `IS [NOT] NULL`; `IS [NOT] DISTINCT
  FROM` when NULL compares as a state (change detection, nullable keys).
- **`NOT IN` over a nullable column is forbidden**: one NULL makes it
  UNKNOWN for every row and returns nothing, silently. Use `NOT EXISTS`.
- Plain `UNIQUE` treats NULLs as distinct. Where NULL must still be
  unique, say `NULLS NOT DISTINCT` (PostgreSQL 15+) or use a partial
  unique index over the non-NULL domain.
- `CHECK (qty > 0)` passes when `qty` is NULL: pair constraints over
  nullable columns with `NOT NULL` or an explicit `IS NOT NULL` term.
- `count(*)` counts rows, `count(col)` non-NULL values — state which
  in the header. `sum`/`avg` skip NULLs and return NULL over all-NULL
  or empty input (`avg` silently changes denominator); `COALESCE`
  where "no data" has a numeric answer, and document that answer.
- Predicates on the right table of a `LEFT JOIN` in `WHERE` silently
  reconvert it to an inner join unless NULL-aware; predicates that
  must survive the outer join live in `ON`.
- Translate at trust boundaries: input mapping decides absent =
  NULL, default, or rejection before SQL runs; output mapping decides
  which NULLs the caller sees. Neither is a driver default.

## Numbers, units, and data shapes

Column type is the unit system. One grain per table, in its header.

- **Money:** `numeric(19,4)`-style explicit precision/scale or agreed
  `bigint` minor units — never `real`/`double`. Floats only for
  labelled approximate measurements. Bare `numeric` is a smell; ratios
  state scale, percentages state 0–1 vs 0–100.
- **IDs:** `bigint` identity (`int` is a scheduled outage at 2³¹ rows);
  UUID when minted externally or unguessable. Sequences have gaps —
  rollbacks burn values; no dense-numbering logic. `int` overflow
  raises and widens nothing; aggregate into `bigint`/`numeric`.
- **Time:** `timestamptz` in UTC, display zone client-side; bare
  `timestamp` only for genuinely timezone-less values, commented.
  Half-open ranges (`>= start AND < end`), never `BETWEEN`/end-of-day.
- No lists in columns. Arrays only as ordered, bounded, same-typed
  payloads queried as a unit, cardinality `CHECK`ed
  (`cardinality(tags) <= 32`), never joined through. `jsonb` is a boundary format, not a schema: validate at
  ingestion, promote query-critical fields; it preserves no key
  order/duplicates/number formatting, so never compare raw JSON.
  EAV tables trade constraints for flexibility and bill every query.
  Project narrowly; covering indexes serve hot projections.

## Scope, resources, and memory

Schemas group by owning domain, not object kind; cross-schema
references are qualified. **Pin `search_path`** per role, function, and
application connection — the default `$user, public` lets objects in an
earlier-resolved schema shadow the real ones (a recurring
privilege-escalation mechanism), so the app role cannot create objects
in schemas it reads. Temp objects are session-scoped (`ON COMMIT DROP`
for transaction lifetime), never a pooled covert channel.

Connections are finite: check out per unit of work, never hold across
think-time, network calls, or unbounded loops; a pooler's
transaction-mode consequences (session state, prepared statements,
advisory locks) are chosen knowingly. Transactions are short (open
late, commit early) — held ones pin snapshots, block vacuum, hold
locks. Cursors are owned and closed on early stop; prepared statements
are per-connection state whose pooled mode is configured, not
discovered; advisory locks release on every path. `work_mem` is per
sort/hash operation, multiplied by operations and connections — raise
via `SET LOCAL` for proven need, never globally. Results materialize
in plan, wire, and client: bounded rows keep all finite. Bulk-load
with `COPY` or bounded multi-row `INSERT`; routine temp spill is a
performance problem.

## Performance and determinism

Claims need plan evidence at realistic volume; fast on an empty table
says nothing. **`EXPLAIN (ANALYZE, BUFFERS)` is the measurement** —
estimated vs actual rows first (divergence is statistics before
indexes), production-like cardinality, re-review after 10× growth,
plans recorded as regression baselines. Indexes are designed:
equality-then-range key order, `INCLUDE` for hot projections, partial
for the hot subset, expression indexes matching predicates exactly;
unused indexes are removed on usage evidence. Sequential scans are
fine for small tables/large fractions — match plan to contract
cardinality. Statement count per operation is contractual (no N+1);
update hotspots are schema fixes, not tuning targets.

**No `ORDER BY`, no order**: physical/insertion/index order is not
contractual. Ordered contracts end in a unique tiebreaker, else
`LIMIT` drops arbitrary ties. `GROUP BY` promises no order;
`array_agg`/`string_agg`/windows take their own `ORDER BY`;
`DISTINCT` orders only by select expressions. `now()` is
transaction-constant, `clock_timestamp()` is not; `random()` needs a
recorded seed to reproduce. Determinism covers results given the
snapshot/isolation, never plans.

## Security, filesystem, shells, and concurrency

- **Parameterize everything. MUST.** Runtime values are bound
  parameters only; no "trusted" concatenation — review rejects
  string-built SQL with runtime values. Identifiers cannot be bound:
  dynamic ones come from a server-side allowlist, quoted via
  `format('%I', ...)`/`quote_ident`; sort column/direction likewise.
  Dynamic SQL is parameters plus allowlisted quoted identifiers
  (`format('%L', ...)` for literals).
- Least-privilege roles: app role gets exactly its DML on its schemas
  — no DDL, ownership, `CREATEDB`/`CREATEROLE`, superuser, ever.
  Migrations use a separate role; reporting roles are actually
  read-only. RLS on tenant tables is defense in depth, never the only
  barrier. `SECURITY DEFINER` pins `search_path` at creation. No
  secrets in SQL/comments/literals (logging and `pg_stat_statements`
  retain text); client errors are mapped, SQLSTATEs stay in logs.
- `COPY ... TO PROGRAM`, server-side `COPY` paths, and untrusted
  extensions are code execution — superuser/admin only. App data
  movement uses client `\copy`/driver copy; `pg_read/write_server_files`
  is superuser-adjacent. Dumps/exports are disclosures: owner,
  sensitivity, retention, non-world-readable, stored where secrets
  live. Imports are untrusted: bounded, validated, staged before merge.
- psql scripts: `-v ON_ERROR_STOP=1`, migrations `--single-transaction`;
  exit status is the checked channel. `:'name'`/`:"name"` are the
  quoted variable forms; bare `:name` is raw interpolation. Credentials
  from environment/`.pgpass` (0600), never argv. No production default
  in editor/tooling targets; bounded timeouts there too.
- Isolation is chosen: `READ COMMITTED` snapshots per statement
  (`SELECT`-then-`UPDATE` re-checks or locks; most OLTP);
  `REPEATABLE READ`/`SERIALIZABLE` carry whole-transaction bounded
  retry. `FOR UPDATE`/`FOR NO KEY UPDATE` when read preludes write;
  `NOWAIT` fail-fast; `SKIP LOCKED` only for work-claiming queues.
  One documented lock order everywhere; recurring deadlocks are fixed
  by ordering, not retry budget. Advisory-lock keys are namespaced and
  documented.

## Naming, formatting, comments

`lower_snake_case` everywhere (unquoted identifiers fold lower; never
quote mixed-case into existence). Tables plural, columns singular,
grain in the name; booleans as predicates (`is_active`), timestamps as
events (`created_at`), units in names (`amount_cents`) where type does
not say them. PK `id` (or `<singular>_id`), FK `<referent>_id`, one
convention per project. Constraint/index prefixes `pk_`/`fk_`/`uq_`/
`ck_`/`ix_` + table/columns — they appear in operator errors. Avoid
bare `user`/`order`/`session`; qualify instead of quoting.

**sqruff formats** (`sqruff fix`, dialect pinned, version recorded,
`sqruff lint` clean in CI); disagreement changes configuration once,
never hand-edits against the tool. Keywords upper, identifiers lower,
4-space indent, clause per line, semicolons, 100-column target met by
restructuring, not hand-wrapping. Clause-level diffs; reflows split
out; generated SQL exempt and marked. Comments explain why:
migration headers carry lock/runtime expectations, `COMMENT ON`
carries NULL meaning/unit/grain, business constraints cite their
source, query headers state the contract, examples run or are
labelled fragments.

## Dependencies, PostgreSQL features, testing

The server is a dependency: major deliberate, minor current, upgrades
rehearsed (`postgresql-old-upgrade`/dump-restore) before urgent; an
EOL date in the horizon is a scheduled migration. Extensions run in
the server's trust domain — review source/maintainer/privilege, pin
version in the creating migration, remove unused; network/filesystem/
untrusted-language extensions get full security review. Toolchain,
driver, pooler pins are recorded; upgrades are reviewed diffs.

Features on purpose: CTEs inline since PostgreSQL 12 unless
`MATERIALIZED` (write it only with a reason; data-modifying CTEs run
once, deliberately); window frames always explicit (`ROWS BETWEEN`
default, unique tiebreaker in `OVER()`); upserts via `ON CONFLICT` on
a named unique index with guarded `DO UPDATE` (`MERGE` 15+ is for
set-merge); `RETURNING` over follow-up `SELECT`; identity columns,
never new `serial`; `LATERAL` named for per-row cost; `DISTINCT ON`
only with fully determining `ORDER BY`; generated columns reviewed for
which side owns the rule. On Arch, test against a throwaway cluster
(`/tmp` socket, nonstandard port), never the system service's data.

Tests run real migrations on a real throwaway server (no mocks):
from-empty and previous-release-plus-migrations land on the same
schema, minimal seeds, **half validation** (contracts, boundary-valid
data, keyset completeness, promised idempotence, `EXPLAIN` shape) and
**half adversarial** (injection corpus per parameter, NULL storms,
0/1/batch/batch+1 and tie-heavy cardinalities, type/DST edges,
upsert/queue/deadlock races ending in the designed outcome). pgTAP or
host integration tests both serve; a test that cannot fail is deleted.
Corpus: Detail Files.

## Review checklist

- [ ] Dialect/server/tool versions pinned; every query states columns,
      grain, NULLability, ordering, bound.
- [ ] Constraints enforce invariants on every path, operator-readable
      names; rows/batches/lists/timeouts bounded with named values.
- [ ] Failure unchanged or partial story documented; whole-transaction
      retries; NULL deliberate everywhere, no nullable `NOT IN`.
- [ ] Money `numeric`, time `timestamptz`, IDs sized; migrations
      immutable, expand/migrate/contract, locks stated.
- [ ] `search_path` pinned, app role least-privilege, `SECURITY
      DEFINER` pinned; values bound, identifiers allowlisted/quoted.
- [ ] `EXPLAIN (ANALYZE, BUFFERS)` evidence; indexes designed; unique
      tiebreakers; sqruff clean; ≤ ~70 lines or named CTEs.
- [ ] Exceptions name owner, reason, evidence, review date.

## Anti-patterns

| Avoid | Prefer |
| --- | --- |
| `SELECT *` | Explicit column list (the contract) |
| String-concatenated SQL | Bound parameters, always |
| Comma joins | `JOIN ... ON`, visible keys |
| `LIMIT n`, no `ORDER BY` | `ORDER BY` + unique tiebreaker + `LIMIT` |
| `NOT IN` over nullable column | `NOT EXISTS` |
| `float`/`double` money | `numeric(p,s)` or integer minor units |
| Cursor/loop, query per row | One set-based statement |
| Editing a merged migration | A new correcting migration |
| `SECURITY DEFINER`, unpinned path | `SET search_path`, qualified names |
| EAV tables | Real columns, real constraints |
| Dynamic sort from raw input | Allowlist to fixed `ORDER BY` fragments |
| App role owning tables / DDL | Separate migration role, least privilege |

**Final rule:** a reviewer can identify every query's result shape,
every schema invariant, each transaction's boundary, every role's
authority, and the system's bounds without reverse-engineering hidden
conventions.

## Detail Files

Open each with `muse.read` as needed.

- `references/REFERENCE_MODULE.md` — ledger slice (`schema.sql`,
  `queries.sql`, 12-check `tests.sql`): constraints, `lower(email)`
  index/upsert, keyset page, explicit-frame window total. Open to
  implement/check it; `$1`/`$2` are driver binds, not psql variables.
- `references/OPERATIONS_AND_FEATURES.md` — full scope/resource/
  memory, performance/determinism, security/filesystem/shell,
  concurrency, naming/formatting, dependency, PostgreSQL-feature,
  Arch rule, and test-corpus detail. Open when designing those boundaries.
- `references/DOCUMENTATION_AND_LAYOUT.md` — doc/report media rules
  (images, HTML escaping, CSS, SVG ERDs, video, JavaScript),
  resource arithmetic, renderer differences, suggested `db/` layout.
  Open when publishing docs or laying out a tree.
- `references/SOURCES_AND_TOOLCHAIN_NOTES.md` — Arch/throwaway-cluster
  commands, sqls evaluation, sources [S1]–[S6] (reviewed 2026-10-14).
  Open to verify version/tool claims. Limits, naming, and dialect
  policy above are project policy, not PostgreSQL mandates.

