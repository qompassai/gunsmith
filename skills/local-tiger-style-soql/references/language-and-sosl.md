# SOQL Language Detail and SOSL — Detail

Absence/null semantics, result shapes, traversal/aggregate/semi-join/`FIELDS()`/date-literal rules, and SOSL boundaries for `TIGER_STYLE_SOQL.md`. Sources [S1]–[S11] are listed in `testing-examples-sources.md` §32.

## 8. Absence, Null, and Empty Results

Salesforce has fewer absence states than most platforms, and they are
worth stating exactly:

- **An unpopulated field is null.** There is no distinction between
  "never set" and "cleared" - both read back as null. Test absence
  with `= null` / `!= null` in SOQL and `== null` in the host.
- **An empty string is not a stored state.** Assigning `''` to a field
  stores null, and string comparisons behave accordingly: a filter
  like `WHERE Name != ''` does not mean "has a name." If the domain
  cares about blank-versus-present, the query tests null, full stop.
- **A formula field can still be null** when its inputs are populated,
  depending on its blank-handling. Treat formula results as nullable
  unless the formula's definition proves otherwise.
- **`null` in an `IN` list matches nothing extra.** `IN (null)` is not
  a way to include unpopulated rows; write the `OR field = null` arm
  explicitly when the contract wants both, and note that the explicit
  arm can change the query plan (section 16).
- **Aggregate absence.** `COUNT(field)` counts non-null values of the
  field; `COUNT()` counts rows. `SUM`/`AVG`/`MIN`/`MAX` over zero rows
  return null, not zero - the caller decides what an absent total
  means and writes that decision down.
- **Relationship absence.** A child-to-parent traversal through an
  empty lookup yields nulls, not a missing row: the parent record is
  still returned, with nulls along the path. Testing the row's
  existence and testing the parent's existence are different checks.

---

## 10. Result Shapes and Types

The shape a query returns is part of its contract; name it in the
query's documentation:

- **sObject rows.** The default. In Apex, only the selected fields are
  populated: reading a field that was not selected throws
  ("Field ... was not retrieved via SOQL") rather than returning null.
  This makes the projection a load-bearing part of the contract -
  when a caller starts reading a new field, the query changes in the
  same commit.
- **Relationship fields arrive as structure.** A child-to-parent field
  (`Account.Name` on a Contact query) populates a nested sObject; a
  parent-to-child subquery populates a list on each parent row, with
  its own size. Code that consumes either states what it does when
  the nested structure is empty or null (section 8).
- **Aggregate rows.** Keyed by alias, typed loosely; see section 9.
- **Scalar results.** `COUNT()` in Apex returns `Integer` directly.
  Do not wrap it in a list query to make the shapes uniform; the
  scalar is the clearer contract.
- **Ids.** Treat Ids as opaque. Use the 18-character, case-safe form
  when Ids leave the org (files, logs, other systems); the 15-char
  form is case-sensitive in systems that are not Salesforce, and
  silent case corruption of an Id is a data-loss bug.
- **Dates and datetimes are different types.** DateTime values are
  stored in UTC and presented in the running user's time zone; a Date
  is a calendar day with no zone. A filter that mixes them converts
  somewhere - say where (section 25, date literals).

---

## 25. Language-Specific Engineering

### Traversal discipline

- **Child-to-parent** (dot notation) rides foreign keys and is the
  cheap direction: up to five levels, for example
  `Contact.Account.Owner.Name`. Use it to avoid follow-up queries for
  parent fields. On polymorphic parents, qualify with `Type` in
  `WHERE` (`WHERE Parent.Type = 'Idea'`) or project with `TYPEOF`.
- **Parent-to-child** (subquery in the `SELECT` list) is the
  expensive direction: at most 20 subqueries per query, results
  materialize per parent, and the child rows count toward the
  transaction's row budget. Every subquery carries its own selective
  filter and, where the child volume per parent is unbounded, its own
  `LIMIT` or a design note explaining why the split-read pattern
  (section 6) was not used. Since API 58.0, parent-to-child
  traversals can nest up to five levels via REST/SOAP/Apex for
  standard and custom objects - not for big objects, external
  objects, or Bulk API [S7]. Depth is not a
  goal; each level multiplies row accounting.
- **Polymorphic fields** (`WhoId`, `WhatId`, `OwnerId`, `ParentId`)
  point at one of several objects. `TYPEOF ... WHEN ... THEN ...
  ELSE ... END` projects per-type fields in the `SELECT` clause;
  give it an `ELSE` (without one, types outside the `WHEN` list can
  project nulls silently). `TYPEOF` lives only in the `SELECT`
  clause, cannot nest, and is unavailable in aggregate queries.

### Aggregates, GROUP BY, HAVING

- Selected non-aggregate fields must appear in `GROUP BY`; every
  aggregate gets an alias (section 9).
- `HAVING` filters groups after aggregation and may itself use
  aggregate functions; it cannot contain semi-join or anti-join
  subqueries - restructure those as a pre-filtered key set.
- `GROUP BY ROLLUP` / `CUBE` add subtotal rows (at most three fields
  in the subtotal list); callers must be able to tell subtotal rows
  from data rows (`GROUPING()` exists for this) or the totals will
  be double-counted downstream.
- Aggregate results have no locator pagination (section 17) and do
  not mix with `FIELDS()` (section 25, field selection).
- Formula fields cannot be grouped; grouping on a formula is a
  redesign signal (materialize the value, or group in the caller over
  a bounded set).

### Semi-joins and anti-joins

`IN` / `NOT IN` with a subquery filters the outer query by the
existence of related records - the tool when you need the filter but
none of the related data. The platform's restrictions are the
contract [S4]:

- At most **two** semi/anti-join subqueries in one query.
- The outer left operand must be a single Id or reference field - no
  relationship traversal (`Account.Id IN (...)` is invalid).
- The subquery selects one foreign-key field, without traversing
  relationships in its own select list, and cannot query the same
  object as the outer query.
- `NOT` does not compose with them: `NOT (Id IN (subquery))` is not
  the anti-join; write `NOT IN` directly.
- The subquery's inner filter is where selectivity lives; an
  unfiltered subquery over a large child object makes the platform
  evaluate the child's whole key set. Filter inside.

### Field selection

- Explicit field lists in production (section 12). `FIELDS(STANDARD)`
  is the only `FIELDS()` form that runs in Apex; `FIELDS(ALL)` and
  `FIELDS(CUSTOM)` are unbounded - the API cannot know the field set
  in advance - and are supported only in the CLI and the APIs with
  the result limited to at most 200 rows (`LIMIT n` with n ≤ 200, or
  an Id list of at most 200) [S3]. Their legitimate home is
  exploration and one-off exports, with the output treated as
  unstable: the field set changes when the org's schema does.
- Expect an error if `FIELDS()` expansion duplicates a field also
  named explicitly in the list.

### Date literals versus explicit ranges

Date literals (`TODAY`, `YESTERDAY`, `LAST_N_DAYS:30`,
`THIS_QUARTER`, `LAST_FISCAL_YEAR`, ...) are readable and genuinely
useful in ad-hoc and admin queries. In shipped code, know what they
commit you to:

- They are evaluated in the **running user's time zone**, and fiscal
  literals follow the **org's fiscal calendar settings**. The same
  query text denotes different instants for different users and
  different orgs. DateTime values underneath are stored in UTC [S4].
- A date literal against a DateTime field denotes a whole
  user-local day - a conversion that surprises callers expecting UTC
  boundaries.
- **Rule:** in code and tests, compute a half-open range in the host
  (`>= :startUtc AND < :endUtc`) where the instants are explicit,
  named, and testable. Keep literals for interactive use, and for
  shipped queries whose requirement is *stated in* user-local or
  fiscal terms - with a comment saying that is why.

### The remaining clauses, briefly

- `FOR VIEW` / `FOR REFERENCE`: section 11.
- `UPDATE TRACKING` / `UPDATE VIEWSTAT`: Knowledge-only bookkeeping;
  out of scope for general queries.
- Big objects answer a reduced SOQL dialect keyed on their declared
  index fields; external objects answer through their adapter with
  its own restrictions. A query written for standard objects does not
  port to either by optimism - check the surface's rules first.

---

## 26. SOSL: A Different Tool

SOSL (`FIND {term} IN ... RETURNING ...`) searches the org's text
search index across objects. It shares an envelope with SOQL and
almost nothing else:

- **Different engine, different guarantee.** SOSL answers "which
  records contain this text" from an index that trails the data;
  SOQL answers structured questions against current data. A record
  changed a moment ago is a SOQL fact and a SOSL hope.
- **Different bounds.** At most 2,000 records per SOSL query, 20 SOSL
  statements per Apex transaction [S1]; `OFFSET` exists in SOSL too,
  with the same 2,000-row ceiling [S9].
- **No contract-grade ordering or filtering.** Results are
  relevance-shaped, field filters are coarse (`WHERE` arms inside
  `RETURNING` are limited), and there is no relationship traversal.
  Never build a correctness dependency on SOSL output ordering or
  completeness.
- **Use it for exactly one job:** cross-object free-text discovery,
  where the user typed words and the objects are unknown. The moment
  the object and field are known, the query is SOQL. Conversely, do
  not imitate search with `LIKE '%term%'` over large objects
  (section 16) - that is SOSL's job done badly at SOQL prices.
- Search syntax has its own reserved characters and escaping; treat
  user search text with the same suspicion as any other input
  (section 18).
