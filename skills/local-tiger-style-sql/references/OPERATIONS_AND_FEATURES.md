# Tiger Style SQL — Operations, Security, Features, and Testing Detail

Detail file for `TIGER_STYLE_SQL.md`. Open when designing schemas/`search_path`, connection/pooling/memory behaviour, roles/RLS/filesystem/shell boundaries, isolation/locking, extensions, PostgreSQL feature use (CTEs, windows, upserts, `RETURNING`, identity, `LATERAL`, `DISTINCT ON`), performance/determinism, naming/formatting/comments, or the full half-validation/half-adversarial test corpus. The main guide carries the binding summaries.

## Scope, resources, and memory

Schemas are the module system, grouped by owning domain (`billing`,
`identity`), not object kind; cross-schema references are qualified.
`search_path` is import resolution and an attack surface: **pin it**
per role, per function (`SET search_path` at creation), and at
application connect time. The default `$user, public` lets whoever
creates objects in an earlier-resolved schema shadow the real ones —
a recurring privilege-escalation CVE mechanism — so the application
role cannot create objects in schemas it reads. Temporary objects are
session-scoped (`ON COMMIT DROP` when lifetime is the transaction),
never a covert channel between pooled requests.

- Connections are expensive and finite: check out for a unit of work,
  return; never hold across user think-time, network calls, or
  unbounded loops. A pooler (e.g. PgBouncer) is an explicit component
  whose transaction-mode consequences (session state, prepared
  statements, advisory locks) are chosen knowingly.
- Transactions are short — open late, commit early. A held transaction
  pins a snapshot, blocks vacuum, holds locks; the idle timeout is a
  backstop, not the plan. Cursors/portals are owned by their
  transaction and closed when the consumer stops early. Prepared
  statements are per-connection state; with pooling, the mode is a
  configuration decision, not an incident discovery. Advisory locks
  are released on every path; session-level ones survive transaction
  end, so owner and release are contract points.
- `work_mem` is per sort/hash operation, not per query or connection:
  several sorts multiply it, a hundred connections multiply it again.
  Raise with `SET LOCAL` for a proven need, never globally by folklore.
  A result materializes in the plan, on the wire, and in client
  memory — bounded rows keep all three finite. Bulk-load with `COPY`
  or bounded multi-row `INSERT`, not row-at-a-time; state index cost
  and consider indexes-after-load for initial loads. Routine temp
  spill to disk is a performance problem with a memory symptom.

## Performance and determinism

Performance claims need plan evidence at realistic volume; fast on an
empty table says nothing.

- **`EXPLAIN (ANALYZE, BUFFERS)` is the measurement.** Estimated vs
  actual rows first — large divergence is a statistics problem
  (`ANALYZE`, statistics target) before an index problem. Review
  plans at production-like cardinality; re-review after 10× growth.
  Record statistics/plans with the query as a regression baseline.
- Indexes are designed: key order follows equality-then-range
  (leftmost prefix is the contract), `INCLUDE` covers hot projections,
  partial indexes state the hot subset (`WHERE deleted_at IS NULL`),
  expression indexes match the predicate exactly. Every index costs
  writes; one no query uses is removed on usage-statistics evidence.
- A sequential scan is not automatically wrong (small tables, large
  result fractions). The question is whether the plan matches the
  contract's cardinality. N+1 is the cardinal sin: statement count
  per operation is part of its contract.
- Autovacuum/analyze maintain what the planner depends on; update
  hotspots (one row every transaction) are fixed at the schema level.
- **No `ORDER BY`, no order** — physical, insertion, and index order
  are not contractual, and plans change with statistics and version.
  Every ordered contract ends in a unique tiebreaker (usually the
  primary key), else `LIMIT` drops an arbitrary tied subset.
  `GROUP BY` promises no output order; `array_agg`/`string_agg`/
  window functions take their own `ORDER BY`. `DISTINCT` + `ORDER BY`
  can order only by select-list expressions.
- Volatile functions are named: `now()` is transaction-constant,
  `clock_timestamp()` is not; `random()` needs a recorded seed
  wherever a test or audit must reproduce the draw. Determinism is
  claimed for results given the stated snapshot/isolation, never plans.

## Security, filesystem, and shells

Injection is the defining failure of SQL's application surface; the
rules are absolute.

- **Parameterize everything. MUST.** Every runtime value is a bound
  parameter (driver placeholders, `PREPARE`/`EXECUTE`, psql `:'var'`).
  No "trusted" concatenation; review rejects string-built SQL with
  runtime values, without exceptions to negotiate.
- Identifiers cannot be bound: dynamic ones come from a server-side
  **allowlist** (fixed mapping or catalog lookup), quoted with
  `format('%I', ...)`/`quote_ident`. Sort column/direction from input
  is an allowlist lookup. Dynamic SQL (`EXECUTE`) is parameters plus
  allowlisted quoted identifiers, `format('%L', ...)` for literals.
- Least-privilege roles: the application role does exactly its DML on
  exactly its schemas — no DDL, ownership, `CREATEDB`/`CREATEROLE`,
  or superuser, ever, including "temporarily." Migrations run as a
  separate role used by nothing else; reporting roles are actually
  read-only. Row-level security on tenant-scoped tables is defense in
  depth, policies reviewed like code, never the only barrier — the
  application still filters deliberately.
- `SECURITY DEFINER` functions pin `search_path` at creation
  (`SET search_path = ''` plus qualified names, or an explicit
  minimal path); resolving through the caller's path executes the
  caller's objects with the owner's rights.
- No secrets in SQL files, comments, or statement literals — statement
  logging and `pg_stat_statements` retain statement text; review log
  configuration with that in mind. Client-facing errors are mapped at
  the boundary; constraint names/SQLSTATEs are for logs and operators.
- `COPY ... TO PROGRAM`, server-side `COPY` to arbitrary paths, and
  untrusted extensions are code execution: superusers and controlled
  admin tooling only. Server-side `COPY` reads/writes server paths as
  the server user; application movement uses client-side `\copy` or
  the driver copy protocol. `pg_read_server_files`/
  `pg_write_server_files` grants are superuser-adjacent. Exports and
  `pg_dump` output are disclosures with owners, sensitivity,
  retention, and non-world-readable permissions; dumps live where
  secrets live. File-reading functions/FDWs inherit the server user's
  access — enabling one is recorded with the role's grants. Imports
  are untrusted: bounded, shape-validated, staged before merging into
  constrained tables.
- psql scripts fail loudly: `-v ON_ERROR_STOP=1`, migrations also
  `--single-transaction` (`-1`); exit status is the checked channel.
  psql variables are textual substitution: `:'name'` literal,
  `:"name"` identifier, bare `:name` raw interpolation — use the
  quoted forms and validate external values first. Shell wrappers
  pass argv arrays, quote paths, never assemble connection strings
  from unvalidated pieces; credentials come from environment or
  `.pgpass` (mode 0600), never argv that process listings expose.
  Editor/tooling integrations (the diver `dbx`/DAP configurations)
  get bounded timeouts, explicit targets,
  and no production default.

## Concurrency and transactions

Isolation level is a contract decision, not an inherited default.
`READ COMMITTED` (default) snapshots per statement — rows change
between statements, so `SELECT`-then-`UPDATE` re-checks or locks; it
suits most OLTP, chosen not assumed. `REPEATABLE READ` snapshots once
and fails conflicting concurrent updates (40001); `SERIALIZABLE` adds
predicate tracking. Both carry the whole-transaction bounded-retry
contract and idempotent design where retries are expected.

Lock deliberately: `SELECT ... FOR UPDATE` (`FOR NO KEY UPDATE` where
foreign-key checks must not block) when the read preludes writing the
same rows; `NOWAIT` to fail fast where a queue moves on;
`SKIP LOCKED` only for work-claiming queues, since elsewhere it
silently hides contended rows. Lock rows/tables in one documented
order everywhere; a recurring deadlock pair (40P01) is fixed by
ordering, not retry budget. Long transactions block vacuum, bloat
tables, stretch lock queues — batch work commits per batch. Advisory
locks coordinate invariants the schema cannot state (one importer per
tenant), keys derived, namespaced, documented where taken.

## Naming, formatting, comments

Unquoted identifiers fold to lower case, settling arguments in advance.

- `lower_snake_case` for schemas, tables, columns, indexes,
  constraints, functions; never quote a mixed-case name into existence.
  Tables plural nouns, columns singular, grain in the name. Booleans
  read as predicates (`is_active`); timestamps say what happened
  (`created_at`, `shipped_at`); unit columns say the unit
  (`amount_cents`) where the type does not. Primary key `id` (or
  `<singular>_id`), foreign key `<referent>_id` — one convention per
  project, no exceptions. Constraint/index prefixes `pk_`, `fk_`,
  `uq_`, `ck_`, `ix_` + table/columns (`uq_orders_external_ref`).
  Avoid bare reserved near-misses (`user`, `order`, `session`); the
  schema qualifier carries meaning instead of quoting. Views name the
  relation presented; functions the value/action, arguments
  self-documenting at call sites.
- **sqruff is the formatter of record** (`sqruff fix`), dialect pinned
  in `.sqruff`, version recorded; `sqruff lint` clean in CI. Resolve
  disagreement by changing configuration once, never hand-editing
  against the tool. House layout: keywords upper case, identifiers
  lower, 4-space indent, one clause per line in non-trivial
  statements, trailing semicolons, 100-column target — restructure
  (named CTE, narrower projection) rather than hand-wrap. Diffs show
  clause-level changes; a reflow of an untouched query is split out.
  Generated SQL (ORMs, migration tools, `pg_dump`) is exempt and
  marked generated.
- Comments explain why — rule, history, measured reason. Migration
  headers add lock/runtime expectations. `COMMENT ON` carries what
  name and type do not: NULL meaning, numeric unit, table grain;
  delete restatements. Business-rule constraints name the rule and
  cite any external source. Query headers state the contract in one
  or two lines. Examples run against the reference schema or are
  labelled fragments.

## Dependencies and PostgreSQL features

The server is a dependency: major chosen deliberately, minor current,
upgrades rehearsed (Arch `postgresql-old-upgrade` or dump/restore)
before urgent; an end-of-life date in the horizon is a scheduled
migration. Extensions run in the server's process and trust domain —
installing one is linking a library into the database: review source,
maintainer, privilege surface; pin the version in the creating
migration; remove when unused. Network/filesystem/untrusted-language
extensions (`plpython3u` and kin) get the full security review.
Toolchain, driver, and pooler versions are pinned and recorded; an
upgrade is a change with a diff to review.

Features used on purpose, sharp edges named:

- **CTEs** name stages; since PostgreSQL 12 they inline like subqueries
  unless `MATERIALIZED` — a readability device by default, an
  optimization fence only when you write it and can say why.
  Data-modifying CTEs execute exactly once: deliberate composition,
  not a scripting shortcut.
- **Window functions** always write the frame out: `ROWS BETWEEN` with
  explicit bounds is the default (the `RANGE ... CURRENT ROW` default
  groups peers surprisingly); `ORDER BY` in `OVER()` ends in a unique
  tiebreaker where determinism matters.
- **Upserts:** `INSERT ... ON CONFLICT` against a named unique index,
  `DO UPDATE` guarded (changed-value predicate) so no-op writes do
  not churn row, triggers, and replication. `MERGE` (15+) is for
  set-merge semantics; single-row upserts use `ON CONFLICT`.
- **`RETURNING`** replaces the follow-up `SELECT`: one round trip,
  the row as written, same snapshot. **Identity columns**
  (`GENERATED ... AS IDENTITY`) are the surrogate-key mechanism;
  legacy `serial` is not used in new schemas.
- **`LATERAL`** for top-N-per-group/correlated work, named in review
  for its per-row cost. **`DISTINCT ON`** only with an `ORDER BY` that
  fully determines the pick. Generated columns state derived values
  the schema maintains; where they duplicate application logic, review
  which side owns the rule.

On Arch, develop and test against a **throwaway cluster** (socket in
`/tmp`, nonstandard port), never the system service's data; record
PostgreSQL major/minor, sqruff and postgres-language-server versions,
and the `.sqruff` dialect line per project. Setup commands are in `SOURCES_AND_TOOLCHAIN_NOTES.md`.

## Testing

Run real migrations against a real throwaway server — never a mock,
because constraints, planner, and transaction semantics are the system
under test. Build from empty and from the previous release plus new
migrations (both must land on the same schema), seed minimal
representative data, then check. **Half validation, half adversarial.**

Validation: result contracts (columns, grain, NULLability, ordering)
against known-answer fixtures; constraints accept boundary-valid data
(zero where legal, max-length text, earliest/latest timestamps);
keyset pagination over tied multi-page data returns each row exactly
once; idempotence where promised; `EXPLAIN` shape assertions (index
used, no unexpected sort) at fixture cardinality.

Adversarial: injection corpus in every parameter (quotes, comment
openers, stacked statements, `UNION` probes, psql-variable shapes) —
stored as data or rejected, never executed; NULL storms (every
nullable column NULL, `NOT IN` baited, all-NULL/empty aggregates,
empty outer-join sides); cardinalities 0, 1, batch size, batch+1,
tie-heavy data under every `ORDER BY ... LIMIT`; type edges (numeric
past scale, `int`/`bigint` seam, empty string vs NULL, DST shifts,
range extremes); concurrency races (same upsert twice, double-claim
on a `SKIP LOCKED` queue, deadlock pair in wrong order) ending in the
designed outcome — one winner, named SQLSTATE, clean retry — never
silent duplication. pgTAP or host-language integration tests are both
legitimate; the split and corpus are the requirement. A test that
cannot fail is deleted.
