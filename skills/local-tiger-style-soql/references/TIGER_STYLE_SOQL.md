<!-- TIGER_STYLE_SOQL.md — Independent language adaptation; no active scripts. -->
# Tiger Style for SOQL

> **Safety first. Performance second. Developer Experience third.**

**Version:** 1.0 · **Target:** SOQL in Apex, REST/SOAP APIs, Bulk API 2.0
query jobs, and `sf` CLI, current API version (Winter '27 line); version-
sensitive rules name their floor · **Line width:** 100 · **Review
threshold:** one object graph, one question, one declared row budget

SOQL has no programs: every query runs in a host (Apex transaction, API
request, CLI invocation) and inherits its permissions, limits, and lifetime.
The query is the unit of design, the host its declared runtime. Independent
adaptation of TigerBeetle's Tiger Style (structure after Tiger Style for Lua
v1.0), not an official standard. **MUST** = safety requirement; **SHOULD** =
default, changeable with a documented reason. Platform figures are
Salesforce's (reviewed 2026-10-14; re-check before relying on one);
budgets below them are policy. "Detail N" pointers name the numbered
files under Detail Files at the end.

## 1. The Contract

State six parts before the query text: **surface** (Apex/API/CLI decides
limits, security, result mechanics); **source and projection** (object
graph, exact fields — in Apex reading an unselected field fails at runtime,
so the written list is the contract); **cardinality** (0..1, exactly 1, or
bounded n, from schema uniqueness or `LIMIT`, never today's data);
**ordering** (deterministic sort keys, or "order does not matter" said
aloud); **budget** (rows/statements of the host, with headroom, §5);
**authority** (security mode, §18, whose visibility decides what exists).
Record contract → validated inputs → bounded execution → cardinality
checked → results consumed, including what zero rows means and whether
partial results are ever acceptable.

## 2. Runtime Assumptions

Declare surfaces and org per query body: governor limits bind Apex, request
allocations/batch mechanics bind APIs, `FOR UPDATE` is Apex-only. Each Apex
class carries its own `apiVersion` and security forks on it: API 67.0+
SOQL/DML run in user mode by default, omitted sharing defaults to
`with sharing`; earlier classes keep compiled defaults — same text,
different rules, two classes. SOQL is read-only (writes are DML, the Apex
guide's surface); `FOR UPDATE` and `FOR VIEW`/`FOR REFERENCE` are the
explicit exceptions (§11). Limits are hard and multi-tenant: breaching one
throws an uncatchable `LimitException`, so budget inward from the limits.
No standalone SOQL language server exists in the estate: completion lives
in `apex_ls`, execution in `sf`, formatting (§22) is review-enforced.

## 3. Layout

Production SOQL lives in the host's data-access layer (Apex selectors, named
constants or `.soql` files), never scattered through logic, triggers, or
shell scripts. One named query per contract — different cardinality or
projection means two queries. Dynamic SOQL is assembled in one builder per
query from validated identifiers and a binds map, never caller fragments.
`.soql` files carry a header (purpose, org alias, expected volume, plan-
check date); unlabeled files are scratch, kept out or labelled. Generated
queries: the generator owns the contract, output reviewed like handwritten
SOQL before production.

## 4. Preconditions and Postconditions

Checks live in the caller, around the query. **Before:** binds validated
(non-null where required, type, declared `IN`-list maximum). Empty `IN` is
a decision: Apex matches no rows, APIs reject `IN ()` — "no keys, no rows"
short-circuits without issuing. On loop/per-record paths snapshot
`Limits.getQueries()`/`getQueryRows()` vs their limits and fail with a
domain error while cheap. Identifiers passed the allowlist (§18).
**After:** cardinality checked — 0..1 queries into a list and branches on
size. Single-sObject assignment enforces by exception ("List has no
rows…", "more than 1 row…"); `LIMIT 1` silencing the second turns a data
bug into silent wrong data, so reserve it for Id/unique-keyed queries.
Every field read was selected; aggregates read by alias, cast deliberately.
Tests `Assert` postconditions; production raises the domain exception.

## 5. Bound Everything

Per Apex transaction: **100 statements sync / 200 async; 50,000 rows**
(child rows in subqueries count); `getQueryLocator` 10,000 rows, Batch
locator 50,000,000; `OFFSET` ≤2,000; API batch ≤2,000 suggested (≤200 with
≥2 long-text fields); 50 concurrent cursors/user; statement cancelled at
120s; ≤20 parent-to-child subqueries, 5 child-to-parent levels, 2
semi/anti-joins; SOSL 20 statements/2,000 records. Full table: detail 1.
Every production query carries a row bound (`LIMIT`, locator, keyset, or
unique-field construction) — "table is small today" is a hope with a date.
Count statements too: each parent-to-child relationship spends statement
budget. `LIMIT` comes from the contract; page size is a named constant.
Retries bounded and rare: limit/timeout failures repeat; retry only
transient API failures with a named budget, never near the ceiling. Keep
headroom — triggers, flows, and packages share the transaction.

## 6. Control Flow

Query once, branch in memory (map/list keyed as logic thinks). Querying in
a loop spends the statement budget per record — the commonest Apex death;
no query here runs per record. Filter in the query, not by discarding rows
after (they spent budget/heap/transfer); inexpressible conditions go in
memory, stated in the contract. Existence is a probe: selective
`SELECT Id ... LIMIT 1` or `COUNT()`, never a payload fetch. Two-phase
reads (keys, then bounded `IN` details) are one documented contract.

## 7. Errors

Static SOQL malformed = compile/deploy failure; dynamic defers it to
runtime (`MALFORMED_QUERY`) — prefer static, make dynamic earn it back with
tests. Empty result is not an error; it has its own branch, written before
shipping. Cardinality violation means the §4 contract was wrong: fix it,
don't catch-and-continue. Non-selective trigger queries are refused by
design; fix index/filter (§16). `FOR UPDATE` contention raises
`QueryException`; state the behaviour (§11). Governor exhaustion is
uncatchable — a design defect found at volume (§28). Never catch
`QueryException` into "return empty list": "query broken" ≠ "no data."

## 8–10. Absence, Aggregates, Shapes

Unpopulated = null (no never-set vs cleared); `''` stores null, so
`Name != ''` ≠ "has a name." Formula fields may be null with populated
inputs. `IN (null)` adds nothing; write `OR field = null` explicitly (may
change the plan). `COUNT(field)` counts non-nulls, `COUNT()` rows;
`SUM`/`AVG`/`MIN`/`MAX` over zero rows = null, not zero. Empty-lookup
traversal yields nulls, row intact. `COUNT()` returns `Integer`, no rows
materialized, still an execution over the filtered set — same selective
filter; unbounded counting for a boolean is a scan for one bit, probe with
`LIMIT 1`; dashboard totals are snapshots. Aggregates return
`AggregateResult`: alias every expression (`COUNT(Id) caseCount`), read by
alias, cast deliberately. Arithmetic lives in the caller, bound with units
(`:cutoffUtc`). Only selected fields populate; reading another throws.
Relationships arrive nested (parent sObject / child list per parent) —
state empty/null behaviour. Ids opaque: 18-char case-safe form outside the
org. DateTime is UTC stored, user-zone presented; Date is zoneless — mixing
converts somewhere, say where. Detail: file 3.

## 11. State and Locking

`FOR UPDATE` locks rows to transaction end; Apex-only, no `ORDER BY`, not
Batch `start`. Smallest set, update immediately, never "just in case."
**Callouts release the locks** (logged): lock after the callout, or verify
`SystemModstamp`/version at update — optimistic suits most contention.
`FOR VIEW`/`FOR REFERENCE` write last-viewed bookkeeping (`RecentlyViewed`
≤200/object); only when that is the requirement. `ALL ROWS` includes
deleted/archived: state why, filter `IsDeleted` when it matters. Detail: 2.

## 12. Query Design

One query, one question; different caller shapes, two queries. Project
exactly what's read — wide projections cost heap/transfer/review and rot;
`FIELDS()` never ships (§25). Prefer traversal over re-querying, one bounded
query over chatty composition (statement spend + consistency seam; if
acceptable, say so). Policy (thresholds, windows, status sets) is host
constants bound in, not query text. Finished = failure modes named: zero
rows, too many, invisible field, plan unselective at 10× volume.

## 13–15. Scope, Lifetime, Memory

**Bind scope:** static `:name` = enclosing Apex variables; dynamic = exactly
the `queryWithBinds` map (missing name = runtime error); API literals get
no platform help (§18). **`USING SCOPE`** narrows records where supported
(discover via describe); a filter, not a security boundary. **Visibility**
= sharing ∩ class declaration ∩ user-mode permissions; same text, different
data per caller — state required mode. Binds are values, never re-parsed:
the whole injection defence. Results/locators/locks die with the
transaction; carry values across commits, never cursors. API locators:
walk `queryMore()`/`nextRecordsUrl` to completion or abandon deliberately
(export = all rows or loud failure); batch size is negotiated — trust
`done` and contents only. Result files are org data at rest (owner,
retention, deletion). Stream single-pass reads (SOQL `for` loop, chunks of
200) vs `List` materialization; child lists materialize per parent — bound
both or split (§6); aggregates avoid materializing rows to measure them;
heap scales fields × rows. Detail: files 1–2.

## 16. Selectivity

Cost = records touched. Selective thresholds: standard index <30% of first
1,000,000 records, 15% beyond (cap 1,000,000 targeted); custom <10%/5%
(cap 333,333). Measure with the Query Plan tool on org-shaped data; leading
table scan on a large object is a finding; re-check after growth/schema
change (dated plan note, §23). Indexed by default: `Id`, `Name`, `OwnerId`,
foreign keys, `CreatedDate`, `SystemModstamp`; custom when Unique/External
ID or Support-granted. Selectivity is the *value's* property: rare status
selective, half-table status a scan. Index-defeaters: leading-wildcard
`LIKE '%term'`, negatives (`!=`, `NOT IN`, `EXCLUDES`), function-wrapped
fields, non-deterministic/cross-object formulas, `OR` arms not each indexed
— write positive forms. Child-to-parent `WHERE` rides the FK;
parent-to-child prices per parent. Design to the trigger standard
everywhere. 120s is not a budget: fix selectivity or go bulk. Detail: 1.

## 17. Ordering and Pagination

No `ORDER BY`, no order. End orderings with `, Id` tiebreaker; write
`NULLS FIRST`/`LAST` (defaults flip with direction); long/rich text,
multi-select, encrypted fields don't sort. `OFFSET` re-runs/discards, caps
2,000, shifts under writes — small stable human paging only. Beyond: keyset
pagination (last sort keys into `WHERE`, expansion written out — no tuple
comparison — matching `ORDER BY`), stable at any page; prefer server
cursors (API locator, `getQueryLocator`, Batch) where available. `GROUP BY`
has no locator paging: `LIMIT` + `ORDER BY` grouped keys. Detail: 1.

## 18. Security

**Injection:** bind values, never build them — a bound
`' OR IsActive__c = true …` matches literally; concatenated user input is
release-blocking. `escapeSingleQuotes` escapes quotes only (not `LIKE`
wildcards/identifiers/clauses); legacy fragments come from fixed allowlists.
Identifiers can't be binds: schema-describe + allowlist validation ("user
picked sort column" = index into your list). Escape `\ % _` in user `LIKE`.
**Authority:** `WITH USER_MODE` enforces object/field permissions and
sharing; API 67.0+ default — write it where version leaves doubt.
`SECURITY_ENFORCED` (45.0–66.0) is retired. `SYSTEM_MODE` bypasses
object/field permissions (sharing follows class): integrations/rollups/
audit only, reason comment at site, unexplained = blocker. Declare class
sharing; contract states visibility. Partial results: stated mode +
`Security.stripInaccessible`, not leak-or-fail. Exports cross the
permission boundary: only entitled fields, under the running identity.
Detail: 2.

## 19–20. Tooling, Async

`sf data query` (`--bulk` Bulk 2.0 when large, `--use-tooling-api` for
metadata). `--target-org` never optional in scripts, alias echoed before
anything destructive-adjacent — wrong-org answers are plausible and wrong.
Unattended script queries are production queries. CSV leading `= + - @`
executes as spreadsheet formulas: sanitize; store results like data.
Scripts report exit code *and* row count (zero ≠ failed). Async Apex: 200
statements, same 50,000 rows; **Scheduled Apex uses synchronous limits**.
Batch `start` locator ≤50,000,000, `execute` fresh transactions (scope
200); a locator makes a bad filter long, not cheap. Plain queries don't
block; `FOR UPDATE`/same-record DML contend — short lock transactions, no
callouts/think-time. 50 cursors/user: bulk consumers get their own user.
Detail: 1–2.

## 21. Naming

Constants name contracts (`OPEN_CASES_FOR_ACCOUNT`); binds name value+unit
(`:cutoffUtc`) — `:x` is a finding. Relationship names copied from schema
(standard children usually plural, custom `__r`), verified via describe:
guessed names fail at runtime (dynamic) or late deploy (static). Aggregate
aliases are nouns (`caseCount`), never `expr0`.

## 22. Formatting

Review-enforced (no formatter). Keywords uppercase; API names as schema
spells them; one clause per line, one field per line past three fields or
100 columns; subqueries indented; `WHERE` conditions one per line,
conjunction first:

```sql
SELECT Id, Name, Industry
FROM Account
WHERE IsActive__c = true
  AND AnnualRevenue >= :minRevenue
ORDER BY Name ASC NULLS LAST, Id ASC
LIMIT 200
```

Literals single-quoted, date literals uppercase
(`LAST_N_DAYS:30`), no trailing `;` in Apex, consistent `;` in `.soql`.

## 23–24. Comments; Schema as Dependency

Contract comment in the host's style (Apex comment; `--`/header in
`.soql`), in order: purpose (domain words); cardinality/ordering;
budget ("~40 rows worst case; fits trigger path"); selectivity basis +
Query Plan check date; security mode/exception reason. Explain *why* this
shape, never syntax. Dependencies are schema: objects, fields,
relationships, indexes, record types, sharing. `sourceApiVersion` (`sfdx-project.json`) + class
`apiVersion` are the lockfile; review version-forked behaviour when pins
move. Static references fail at deploy on rename, dynamic strings in
production. Custom indexes are deployments (owner, measured-plan reason,
comment note). Reviewed = run on a production-shaped sandbox; twelve
hand-made records validate nothing.

## 25. Language Detail

Child-to-parent traversal cheap (≤5 levels); polymorphic parents qualified
by `Type` or `TYPEOF` (SELECT-only, no nest/aggregate, always `ELSE`).
Parent-to-child expensive (≤20, per-parent lists, rows count): own filter
+ `LIMIT` or split-read note; 5-level nesting API 58.0+ REST/SOAP/Apex, not
big/external/Bulk. Aggregates: non-aggregates in `GROUP BY`; `HAVING` takes
aggregates, no semi/anti-joins; `ROLLUP`/`CUBE` ≤3 fields, `GROUPING()`
against double-counting; formulas don't group. Semi/anti-joins ≤2, single
Id/reference left operand, one FK from another object, `NOT IN` direct,
inner filter selective. `FIELDS(STANDARD)` only in Apex;
`ALL`/`CUSTOM` CLI/API exploration ≤200 rows, unstable set, duplicate-field
error. Date literals run in user zone/fiscal calendar, whole local days on
DateTime: shipped code binds half-open UTC ranges; literals for interactive
or locally-stated requirements, commented. `UPDATE TRACKING`/`VIEWSTAT`
Knowledge-only; big/external objects are reduced dialects. Detail: 3.

## 26–27. SOSL; Development Orgs

SOSL searches a trailing text index across objects (≤2,000 records, 20
statements, relevance order, coarse filters, no traversal): only for
user-typed words with unknown objects; never correctness on its order/
completeness; never imitate with `LIKE '%term%'`; escape search text.
Scratch/DE orgs for shape, production-shaped sandboxes for behaviour,
production never experimental. Draft where `apex_ls` sees schema; metadata
via Tooling API. Rows returned in a dev org ≠ tested. Detail: 2–3.

## 28. Testing

Org-shaped data (volume, skew, null density) built in-test (`@testSetup`,
`SeeAllData=false`), half validation/half adversarial. Validation: exact
rows vs near neighbours, cardinality 0/1/many + `LIMIT` edge, tie/null
ordering, keyset >2,000 exactly-once, `Limits` budget in 200-record bulk
run, selected-fields/alias shape. Adversarial: injection/wildcard storms
(literal match, no leaked text), identifier attacks rejected pre-execution,
null storms/empty `IN`, >50,000 rows failing by domain error/pagination,
half-table value in trigger context, restricted user refused/stripped.
Detail: 4.

## 29. Review Checklist

- [ ] Surface, API version, org explicit; six-part contract written.
- [ ] Explicit projection, all read fields selected, no shipped `FIELDS(ALL)`.
- [ ] Real row bound, headroom kept, no per-record query, filters in query.
- [ ] Values bound, identifiers allowlisted, no `escapeSingleQuotes` strategy.
- [ ] Security mode named, exceptions reasoned, restricted-user tested.
- [ ] `Id` tiebreaker, explicit `NULLS`, keyset/cursor past 2,000.
- [ ] Indexed selectivity, measured distribution, dated plan note; caps kept.
- [ ] Null/empty/aggregate-absence handled and tested (>2,000, null storm).
- [ ] `FOR UPDATE` minimal, immediate, no callout while locked.

Anti-patterns, six reference queries, sources [S1]–[S11]: detail 4.
**Final rule:** projection, cardinality, ordering, budget, and authority
readable from the comment alone — query text exactly as promised.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-soql/references/limits-selectivity-pagination.md` (1) — §5 limits table,
  §15 memory, §16 selectivity, §17 pagination, §20 async. Open when sizing
  budgets, diagnosing plans, paging past 2,000.
- `~/workspace/custom-skills/local-tiger-style-soql/references/security-lifetime-tooling.md` (2) — §11 locking, §13 scope,
  §14 lifetime, §18 security in full, §19 `sf`/files, §27 orgs. Open for
  dynamic SOQL, mode exceptions, exports, CLI scripts.
- `~/workspace/custom-skills/local-tiger-style-soql/references/language-and-sosl.md` (3) — §8 nulls, §10 shapes, §25
  traversal/aggregates/semi-joins/`FIELDS()`/dates, §26 SOSL. Open when
  using those constructs or choosing SOQL vs SOSL.
- `~/workspace/custom-skills/local-tiger-style-soql/references/testing-examples-sources.md` (4) — §28 matrix, §30
  anti-patterns, §31 reference queries, §32 sources. Open for tests,
  anti-pattern review, checking a platform figure.
