# SOQL Limits, Selectivity, and Pagination — Detail

Full platform-limit tables, selectivity thresholds, ordering/pagination mechanics, memory, and async-context detail for `TIGER_STYLE_SOQL.md`. Sources [S1]–[S11] are listed in `testing-examples-sources.md` §32. Figures are Salesforce platform limits reviewed 2026-10-14; re-check the cited limits references before relying on a figure.

## 5. Bound Everything

Governor limits are the outer wall. Your budgets live inside them with
headroom, because a transaction's budget is shared with every trigger,
flow, and package the record's save touches. Platform limits below are
from Salesforce's limits documentation [S1][S2].

| Resource | Platform limit | Exhaustion behavior |
| --- | --- | --- |
| SOQL statements per Apex transaction | 100 synchronous / 200 asynchronous | Uncatchable `LimitException`; transaction dies |
| Rows retrieved by SOQL per Apex transaction | 50,000 (child rows in relationship subqueries count toward it) | Uncatchable `LimitException` |
| Rows via `Database.getQueryLocator` in a transaction | 10,000 | Limit exception |
| Records returned by a Batch Apex `QueryLocator` | 50,000,000 | The bulk pattern of last resort (section 20) |
| `OFFSET` rows skipped | 2,000 maximum | `NUMBER_OUTSIDE_VALID_RANGE` error |
| API `query()`/`queryMore()` batch size | At most 2,000, and only a suggestion; at most 200 when two or more long-text custom fields are selected | Server chooses the real batch; never depend on it |
| Concurrent query cursors per user | 50 (Batch Apex start 15; execute/finish 5) | New cursor requests fail |
| Single SOQL statement runtime | Cancelled at 120 seconds | Transaction/request fails |
| Parent-to-child subqueries per query | 20 | Query rejected |
| Child-to-parent traversal | At most 5 levels (for example `Contact.Account.Owner.Name`) | Query rejected |
| Parent-to-child traversal depth | Up to 5 levels in API 58.0+ via REST/SOAP/Apex; not for big objects, external objects, or Bulk API | Query rejected on unsupported surfaces |
| Semi-join / anti-join subqueries | At most 2 per query | Query rejected |
| SOSL statements per Apex transaction | 20; at most 2,000 records per SOSL query | Limit exception / capped answer |

Rules that follow from the table:

- **Every production query carries a row bound.** A `LIMIT`, a query
  locator, a keyset window (section 17), or a filter on a unique field
  that bounds the result by construction. "The table is small today"
  is not a bound; it is a hope with a date on it.
- **Count statements, not just rows.** Relationship subqueries consume
  statement budget too: each parent-to-child relationship in a query
  counts as an additional query against a documented multiple of the
  top-level allowance [S1]. A single elegant query can cost like
  several plain ones - price it before you ship it.
- **Choose `LIMIT` from the contract,** not from convenience. If the
  caller needs one record, `LIMIT 1` plus a uniqueness argument; if it
  needs a page, the page size is a named constant in the host code.
- **Retries of a failed query MUST be bounded and rare.** A query that
  failed on a limit or a timeout will fail again; retry only transient
  API failures, with a named attempt budget, and never inside the same
  Apex transaction that is already near its ceiling.

---

## 15. Memory and Allocation

In Apex the binding constraint is usually heap; elsewhere it is
payload size. Both are spent by the same habit: materializing rows
you did not need.

- **Stream what you only visit once.** An Apex SOQL `for` loop over
  the query itself processes records in chunks of 200 behind the
  scenes instead of materializing the whole list [S2]; assigning the
  query to a `List` first pays the full materialization up front.
  Use the streaming form whenever the logic is a single pass, and
  the list form only when the logic genuinely needs the collection
  (size checks, maps, repeated passes).
- **Child collections materialize per parent.** A parent-to-child
  subquery attaches a list to every parent row; a few thousand
  parents with wide child lists is a heap incident shaped like a
  small query. Bound the parents, bound the children (the subquery
  takes its own filters), or split the read (section 6, two-phase).
- **Aggregates are the allocation escape hatch.** When the caller
  needs a number - a count, a sum, a max date - the aggregate query
  returns the number and the rows never exist in memory. Prefer it
  over fetching rows to measure them (with section 9's caveats).
- **Project narrow on big reads.** Heap and payload scale with
  fields × rows. The projection rule in section 12 is a memory rule
  as much as a clarity rule.

---

## 16. Performance and Selectivity

A query's cost is decided by how many records the platform must touch
to answer it. **Selectivity** is the property that an indexed filter
keeps that number small relative to the object. The platform's own
thresholds, from the Query Plan tool documentation [S5]:

| Index kind | Selective when the filter targets less than |
| --- | --- |
| Standard index | 30% of the first 1,000,000 records, and 15% of records beyond that; the threshold caps at 1,000,000 targeted records |
| Custom index | 10% of the first 1,000,000 records, and 5% of records beyond that; the threshold caps at 333,333 targeted records |

- **Measure with the Query Plan tool** (Developer Console → Query
  Editor → Query Plan) against org-shaped data. It shows the plans
  the optimizer considered, their relative cost, and the leading
  operation; a plan whose leading operation is a table scan on a
  large object is a finding, not a curiosity. Re-check plans after
  data growth or schema change; the plan note in the query's comment
  carries a date for exactly this reason (section 24).
- **Indexed by default:** primary keys (`Id`), `Name`, `OwnerId`,
  foreign keys (lookups, master-detail, `CreatedById`,
  `LastModifiedById`), and audit fields (`CreatedDate`,
  `SystemModstamp`); custom fields indexed when marked Unique or
  External ID, plus custom indexes granted by Salesforce Support
  [S5]. Everything else is unindexed until proven otherwise.
- **Selectivity is a property of the value, not just the field.**
  An indexed `Status__c` filter is selective for a rare status and a
  table scan for the status half the table carries. Know the
  distribution of the values you filter on; measure, don't assume.
- **Shapes that defeat indexes by construction:** leading-wildcard
  `LIKE '%term'` (a trailing wildcard `LIKE 'term%'` can use an
  index; the leading one cannot anchor anywhere); negative operators
  (`!=`, `NOT IN` over value lists, `EXCLUDES`); comparisons that
  wrap the field in a function; non-deterministic formula fields;
  cross-object formula fields; an `OR` whose arms cannot each use an
  index. Write the positive form (`IN` over the included values,
  reciprocal status sets) when the domain allows it.
- **Relationship costs are asymmetric.** Child-to-parent fields in
  `WHERE` ride the foreign key and are cheap. Parent-to-child
  subqueries price per parent and return data whose rows count
  against the transaction (sections 5, 15); on a high-volume child
  object, an unfiltered subquery is a scan per parent.
- **Trigger context is the strictest room.** Non-selective queries
  that merely run slowly elsewhere are refused in triggers on large
  objects [S6]. Design trigger-path queries to the trigger standard
  everywhere; the same query rarely stays out of triggers forever.
- **The 120-second ceiling is not a budget.** A query approaching the
  statement runtime limit [S2] is already a production incident in
  rehearsal. The fix is selectivity or a bulk surface (Batch Apex,
  Bulk API), never patience.

---

## 17. Determinism and Ordering

- **No `ORDER BY`, no order.** SOQL does not promise any result
  order without an `ORDER BY` clause, and the order it happens to
  return today is an implementation detail that can change [S10].
  Any logic that reads "the first row," pages through results, or
  compares two runs is depending on order and must declare it.
- **End every ordering with a unique tiebreaker.** Sort keys that can
  tie (dates at second precision, statuses, names) produce
  nondeterministic order *within* the tie, which is enough to break
  pagination and diffing. `..., Id` as the final key makes the order
  total. `Id` values are unique and comparable; that is all the
  tiebreaker needs.
- **Write `NULLS FIRST` / `NULLS LAST` explicitly.** SOQL's default
  null placement flips with sort direction (nulls first ascending,
  last descending). A reader should never need to know the default:
  the clause states the intent, and tests cover the null case
  (section 28).
- **Not every field can be sorted on.** Long text area, rich text,
  multi-select picklist, and encrypted fields are among the types
  `ORDER BY` refuses. Discover this in a sandbox, not in a release.
- **Pagination: `OFFSET` is the shallow end.** It re-runs the query
  and discards rows server-side, it caps at 2,000 skipped rows
  (section 5), and concurrent inserts or deletes between pages shift
  the window - a record can be shown twice or never. It is acceptable
  for small, stable, human-paced paging with an `ORDER BY` contract.
- **Beyond that, paginate by keyset or by cursor.** Keyset (seek)
  pagination carries the last seen sort-key values into the next
  query's `WHERE`: `WHERE (CreatedDate > :lastDate) OR (CreatedDate
  = :lastDate AND Id > :lastId)` with `ORDER BY CreatedDate, Id` -
  SOQL has no tuple comparison, so the expansion is written out, and
  the sort key must be the filter key. Keyset pages are stable under
  inserts and cost the same at page 2 and page 20,000. Where a
  server cursor exists - API query locators, Apex
  `Database.getQueryLocator`, Batch Apex - prefer it to both: the
  platform holds the position so the caller cannot get it wrong.
- **Aggregates do not paginate by cursor.** A `GROUP BY` result
  cannot be walked with a query locator (in SOAP or REST); page it
  with `LIMIT` and a deterministic `ORDER BY` over the grouped keys,
  or restructure the question.

---

## 20. Concurrency and Async Contexts

- **Know which transaction you are in.** Synchronous Apex: 100
  statements. Asynchronous Apex (Queueable, future, Batch execute):
  200 statements - but the same 50,000-row ceiling, so async buys
  statements, not data volume. Scheduled Apex runs under the
  *synchronous* limits despite being asynchronous [S1] - a classic
  works-in-testing surprise.
- **Batch Apex is the volume pattern.** Its `start` method returns a
  `Database.QueryLocator` that may span up to 50,000,000 records
  [S2], and each `execute` chunk runs in a fresh transaction with a
  scope of 200 records by default. Design the `start` query to the
  same selectivity standard as any other; the locator does not make
  a bad filter cheap, it makes it long.
- **Concurrent readers contend through locks, not reads.** Plain
  queries do not block each other. Contention enters through
  `FOR UPDATE` (section 11) and through DML on the same records:
  two transactions updating one record serialize, and one can fail
  with a lock error. Keep lock-holding transactions short and free
  of callouts and user think-time.
- **API consumers share a cursor budget.** 50 concurrent query
  cursors per user (section 5) means a dashboard, two integrations,
  and an export under one integration user can starve each other.
  Give bulk consumers their own user, and close walks promptly
  (section 14).
