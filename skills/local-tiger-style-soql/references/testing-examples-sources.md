# SOQL Testing, Anti-Patterns, Reference Queries, and Sources — Detail

Half-validation/half-adversarial test matrix, the anti-pattern table, six reference queries, and primary sources for `TIGER_STYLE_SOQL.md`.

## 28. Testing

Query tests run against org-shaped data: the right volume, the right
skew (one parent with ten thousand children next to ten thousand
parents with none), and realistic null density. Build data in the
test (`@testSetup`, factories), with `SeeAllData=false` discipline;
a test that reads the org's existing data tests the org, not the
query. Keep the validation/adversarial split at half and half.

**Validation (the query keeps its contract):**

- Exact-row tests: the filter returns the intended records and not
  their near neighbors (inactive twin, wrong-status sibling).
- Cardinality: 0, 1, and many against a 0..1 contract; boundary at
  the declared `LIMIT`.
- Ordering: ties on the sort key resolve by `Id`; nulls land where
  the `NULLS` clause put them, in both directions.
- Pagination: keyset walk over more than 2,000 rows returns every
  row exactly once; `OFFSET` paths are tested only below the ceiling
  they are allowed to use.
- Budget: `Limits` snapshots before/after assert the query's
  statement and row spend inside a bulk run (200-record trigger-sized
  input), leaving the declared headroom.
- Shape: every field the caller reads is selected; aggregates are
  read by alias.

**Adversarial (the query survives its enemies):**

- Injection strings as bind inputs and as dynamic fragments:
  quotes, comment markers, wildcard storms (`%%%%`), unicode
  lookalikes, a value that is itself valid SOQL. Expected: literal
  match semantics, zero extra rows, no exception that leaks query
  text.
- Identifier attacks on dynamic queries: object/field/sort names
  outside the allowlist are rejected before execution.
- Null storms: every nullable filter field null across the fixture;
  empty `IN` lists; null bind values where the contract forbids them.
- Volume attacks: a fixture past 50,000 matching rows proves the
  design fails by its own domain error or pagination - never by an
  uncatchable platform exception discovered in the test run.
- Selectivity attack: the filter value that matches half the table,
  run in trigger context, on the large-object fixture.
- Authority attack: run as a user without field-level access and
  assert the user-mode query refuses (or the strip path strips)
  rather than returning the field.

---

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| SOQL inside a loop (the bulkification failure owned by the Apex guide; the query-side rule is section 6) | One query with an `IN` bind over collected keys, results in a map |
| Concatenating user input into dynamic SOQL | Binds (`queryWithBinds`); allowlisted identifiers from the schema |
| `String.escapeSingleQuotes` as the injection defence | Bind variables; escaping only as a documented legacy stopgap |
| `SELECT FIELDS(ALL)` in production code | An explicit projection; `FIELDS(ALL)` only for bounded CLI/API exploration (and it does not run in Apex) |
| Unbounded `COUNT()` to test existence | A selective `SELECT Id ... LIMIT 1` probe, or `COUNT()` with the selective filter |
| Fetching rows to count, sort, or filter them in the caller | `COUNT()`/aggregates, `ORDER BY`, and filter conditions in the query |
| Single-object assignment without a uniqueness argument | Query to a list; check size against the declared cardinality |
| `LIMIT 1` to stop a "more than 1 row" exception | Fix the filter or the schema assumption the exception exposed |
| `OFFSET` paging over thousands of rows | Keyset pagination on the sort key, or a query locator |
| Leading-wildcard `LIKE '%term%'` on a large object | Trailing-wildcard `LIKE` on an indexed field, or SOSL for true text search |
| Ordering by a non-unique key and paging through ties | Add the `Id` tiebreaker; expand the keyset filter to match |
| Date literals in shipped code for instants that must be exact | Explicit half-open UTC ranges computed in the host and bound |
| `WITH SYSTEM_MODE` (or a `without sharing` class) with no stated reason | `USER_MODE` by default; the exception carries its reason at the site |
| A parent-to-child subquery with no filter or limit on a high-volume child | Filtered, limited subquery - or the two-phase split read |
| Half-walked API exports treated as complete | Walk the locator to `done`, or fail the export loudly |

---

## 31. Reference Queries

A deliberately small set, each carrying the contract this guide
requires. Apex snippets are Apex because Apex is SOQL's primary host;
the contracts, not the host syntax, are the lesson.

**1. Keyset-paginated selective read (Apex).** Contract: Accounts in
a territory, ordered by (CreatedDate, Id), page size 200, user mode;
stable under inserts; no OFFSET ceiling.

```apex
// Page after (:lastCreated, :lastId); first page passes (null, null)
// handled by the caller choosing the no-cursor overload.
List<Account> page = [
    SELECT Id, Name, CreatedDate
    FROM Account
    WHERE Territory__c = :territory
      AND (
          CreatedDate > :lastCreated
          OR (CreatedDate = :lastCreated AND Id > :lastId)
      )
    WITH USER_MODE
    ORDER BY CreatedDate ASC, Id ASC
    LIMIT 200
];
```

**2. Parent-to-child with bounded children (Apex).** Contract: each
Account with its open Cases only; children filtered and capped per
parent; caller knows child rows count toward the transaction budget.

```sql
SELECT Id, Name,
    (SELECT Id, Subject, Status
     FROM Cases
     WHERE IsClosed = false
     ORDER BY CreatedDate DESC
     LIMIT 50)
FROM Account
WHERE Id IN :accountIds
WITH USER_MODE
```

**3. Aggregate with aliases.** Contract: open-case counts per account
above a threshold; every value named; no rows materialized beyond
the groups.

```sql
SELECT AccountId, COUNT(Id) caseCount, MAX(CreatedDate) newestCase
FROM Case
WHERE IsClosed = false
GROUP BY AccountId
HAVING COUNT(Id) > :minOpen
ORDER BY COUNT(Id) DESC
```

**4. Semi-join and anti-join pair.** Contract: accounts that have a
brown-named contact; accounts with no open opportunities. Existence
only - no child data crosses.

```sql
SELECT Id, Name FROM Account
WHERE Id IN (SELECT AccountId FROM Contact WHERE LastName LIKE 'Brown%')

SELECT Id, Name FROM Account
WHERE Id NOT IN (SELECT AccountId FROM Opportunity WHERE IsClosed = false)
```

**5. Dynamic query with binds and allowlisted identifiers.** Contract:
the sort field comes from an allowlist built from the schema; all
values arrive through the binds map; the access level is explicit.

```apex
String sortField = SORTABLE_FIELDS.contains(requested)
    ? requested
    : 'Name';
String soql =
    'SELECT Id, Name FROM Account ' +
    'WHERE Industry = :industry ORDER BY ' + sortField + ' ASC, Id ASC ' +
    'LIMIT 200';
List<Account> rows = Database.queryWithBinds(
    soql,
    new Map<String, Object>{ 'industry' => industry },
    AccessLevel.USER_MODE
);
```

**6. CLI execution.** Contract: named org, bounded, machine-readable
output; bulk surface chosen when the row count is not known to be
small.

```sh
sf data query --target-org prod-audit \
  --query "SELECT Id, Name FROM Account WHERE IsActive__c = true LIMIT 200" \
  --result-format json
sf data query --bulk --target-org prod-audit \
  --query "SELECT Id, CreatedDate FROM Case WHERE CreatedDate >= 2026-01-01T00:00:00Z" \
  --result-format csv
```

---

## 32. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Salesforce primary documentation (reviewed 2026-10-14; limits and
version-sensitive behavior change between releases - re-check the
limits references before relying on a figure):

- **[S1]** [Execution Governors and Limits, Apex Developer Guide](https://developer.salesforce.com/docs/atlas.en-us.262.0.apexcode.meta/apexcode/apex_gov_limits.htm)
- **[S2]** [Salesforce Developer Limits and Allocations Quick Reference](https://resources.docs.salesforce.com/latest/latest/en-us/sfdc/pdf/salesforce_app_limits_cheatsheet.pdf)
- **[S3]** [SELECT and the FIELDS() keyword, SOQL and SOSL Reference](https://developer.salesforce.com/docs/platform/salesforce-soql-sosl/guide/sforce-api-calls-soql-select-fields.html)
- **[S4]** [Comparison Operators; semi-joins and anti-joins, SOQL and SOSL Reference](https://developer.salesforce.com/docs/platform/salesforce-soql-sosl/guide/sforce-api-calls-soql-select-comparisonoperators.html)
- **[S5]** [Developer Console Query Plan Tool FAQ, Salesforce Help](https://help.salesforce.com/s/articleView?id=000386864&language=en_US&type=1)
- **[S6]** [Non-selective query errors in trigger context, Salesforce Help](https://help.salesforce.com/s/articleView?id=000386468&language=en_US&type=1)
- **[S7]** [Relationship query limits, SOQL and SOSL Reference](https://developer.salesforce.com/docs/atlas.en-us.262.0.soql_sosl.meta/soql_sosl/sforce_api_calls_soql_relationships_query_limits.htm)
- **[S8]** [Apex Security and Sharing, Apex Developer Guide](https://developer.salesforce.com/docs/atlas.en-us.apexcode.meta/apexcode/apex_security_sharing_chapter.htm)
- **[S9]** [OFFSET in SOSL, SOQL and SOSL Reference](https://developer.salesforce.com/docs/atlas.en-us.soql_sosl.meta/soql_sosl/sforce_api_calls_sosl_offset.htm)
- **[S10]** [The Joys of SOQL Pagination, Salesforce Developer Blog](https://developer.salesforce.com/blogs/2012/06/the-joys-of-soql-pagination)
- **[S11]** [FOR UPDATE locks released on callouts, Salesforce release notes](https://help.salesforce.com/s/articleView?id=release-notes.rn_apex_debuglog.htm&language=en_US&release=248&type=5)

The budgets, naming choices, contract format, and review thresholds in
this guide are policy choices, not claims that the platform mandates
them. Platform figures are cited to the documents above.
