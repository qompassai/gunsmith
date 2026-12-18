---
name: local-tiger-style-soql
description: >
  Write or review SOQL queries in the Owner's Tiger Style: safety-first Salesforce
  Object Query Language standard with declared result contracts, bounded rows,
  and disciplined bind-variable use. Use when writing, regenerating,
  refactoring, reviewing, or debugging SOQL - in Apex classes, dynamic
  queries, .soql files, or sf CLI scripts. Toolchain pairing: no standalone
  SOQL server exists in the estate - statement completion lives inside apex_ls
  (the Apex language server), and queries execute through the sf CLI and the
  org APIs. Covers contract-first query design (projection, cardinality,
  ordering), governor-limit budgets, selectivity and the Query Plan tool, SOQL
  injection defence, USER_MODE/SYSTEM_MODE discipline, relationship traversal,
  and half-adversarial test splits. Trigger keywords: SOQL injection, governor
  limits, selective query, dynamic SOQL, bind variable, relationship query,
  aggregate query, keyset pagination, USER_MODE.
license: Apache-2.0
compatibility: >
  Requires a Salesforce org (declare its API version; version-sensitive rules name their floor) and the sf CLI for execution from the terminal. SOQL tooling is embedded, not standalone: completion lives inside apex_ls in the Owner's diver config, there is no standalone SOQL language server, formatter, or debugger in the estate, and Apex-side execution follows the Apex guide's toolchain. Usable by any coding agent that can read the guide and run sf.
metadata:
    language: soql
    lsp: apex_ls (embedded SOQL completion; no standalone server)
    formatter: none (guide conventions, section 22)
    dap: none (no SOQL debugger; Apex debugging is the Apex guide's)
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style SOQL

## Purpose

Apply the Owner's Tiger Style standard to SOQL. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_SOQL.md](references/TIGER_STYLE_SOQL.md); this
file is the operational core. When the two disagree, the full guide wins.
SOQL is a standalone subject here, not an appendix to Apex: Apex is the
main host language, and host-language rules (class structure, DML,
exceptions as a mechanism) belong to the Tiger Style Apex guide. This
guide owns the query itself - its contract, bounds, security mode, and
cost - wherever the query runs: Apex, the APIs, or the sf CLI.

## Workflow

1. Declare the execution surface and version up front: Apex class (its
   own `apiVersion` decides which security defaults apply), REST/SOAP
   query, Bulk API 2.0 query job, or `sf data query` against a named
   target org. Never query an org you have not named.
2. Write the contract before the query text: source object, exact
   projection, expected cardinality (0, 0..1, 1, or bounded n), ordering
   (or "unordered" said out loud), and the row budget it must fit.
3. Bind every value. Static SOQL takes `:binds`; dynamic SOQL takes a
   binds map through `Database.queryWithBinds` plus an access level.
   Object and field names are never binds - allowlist them from the
   schema instead.
4. Bound the rows: a selective filter first, then `LIMIT`, a query
   locator, or keyset pagination. Check `Limits` headroom on any path
   that can run per-record or in a loop.
5. Name the security mode deliberately: `WITH USER_MODE` (or the
   API 67.0+ default it names), `WITH SYSTEM_MODE` only with a written
   reason. Know which side of the 67.0 line the class's API version
   sits on.
6. Review against the checklist below before calling the query done.

## Operating Rules

- **Contracts first.** Every query answers: which object, which fields,
  which rows at most, in what order, under whose permissions, and what
  the caller does with zero rows. An unwritten cardinality is a bug
  waiting for data volume.
- **Bind variables are law.** A value is bound, never concatenated.
  `String.escapeSingleQuotes` is not a substitute: it escapes quotes
  only, does nothing for `LIKE` wildcards or identifiers, and leaves the
  query's shape user-controlled.
- **Identifiers come from the schema.** Dynamic object/field names are
  validated against `Schema.getGlobalDescribe()` / describe results and
  matched to an allowlist. If a name did not come from the schema, it
  does not enter the query text.
- **Bound everything.** Per Apex transaction: 100 SOQL statements
  (200 asynchronous), 50,000 rows retrieved across all queries -
  child rows in relationship subqueries count. `OFFSET` stops at
  2,000 rows. A `LimitException` cannot be caught; design so it never
  fires, and probe headroom with the `Limits` class instead of
  discovering the ceiling in production.
- **One query, one question.** Query once into a collection and branch
  in memory. A query whose filter depends on the previous row's values
  belongs in one statement with an `IN` bind, a relationship traversal,
  or a semi-join - never in a loop.
- **Ordering is a contract.** SOQL guarantees no order without
  `ORDER BY`. Paginated or "latest record" logic states its sort keys,
  ends them with the unique `Id` tiebreaker, and writes
  `NULLS FIRST`/`NULLS LAST` explicitly.
- **Project exactly what is read.** In Apex, touching a field the query
  did not select throws at runtime. `FIELDS(ALL)`/`FIELDS(CUSTOM)` are
  exploration tools for the CLI and APIs under a `LIMIT` of at most
  200 rows; they do not run in Apex at all. Production projections are
  explicit field lists.
- **Absence is data.** An unpopulated field is null, and an empty
  string is stored as null - there is no third state to test for.
  An empty result is a successful answer, distinct from a failed query;
  handle both, on purpose.
- **Selectivity is measured, not hoped for.** On large objects, filter
  on indexed fields with selective values and confirm with the Query
  Plan tool against org-shaped data. Leading-wildcard `LIKE`, negative
  operators, and non-deterministic formula fields defeat indexes by
  construction.
- **Aggregates are their own contract.** `COUNT()` returns a number,
  not records; alias every aggregate expression; a `GROUP BY` result
  cannot be paged with a query locator. Never load rows to count them,
  and never `COUNT()` an unfiltered large object to test existence -
  probe with a selective `LIMIT 1` instead.
- **Locking is explicit.** `FOR UPDATE` locks the returned rows until
  the transaction ends, forbids `ORDER BY`, and its locks are released
  if the transaction makes a callout. If the design cannot survive the
  lock vanishing, it does not have a locking design.
- **Names:** bind variables and query constants are named for meaning
  (`:cutoffUtc`, `OPEN_CASES_FOR_ACCOUNT`); relationship names are
  copied from the schema, never guessed from the object's name.
- **Formatting:** keywords uppercase, one clause per line, one field
  per line in long projections, subqueries indented one level.
  No formatter enforces this in the estate; review does.
- **Comments carry the contract:** purpose, cardinality, ordering,
  budget, the index the selectivity rests on, and the date the query
  plan was last checked against real data.

## Output Contract

SOQL you produce for the Owner must: state its surface, API version context,
and target org where relevant; declare projection, cardinality, and
ordering before or alongside the query text; bind every value and
allowlist every dynamic identifier; carry an explicit row bound that
fits the transaction's governor budget with headroom; name its security
mode; avoid unbounded relationship traversals; and pass the review
checklist.

## Review Checklist

- [ ] Surface, API version context, and target org are explicit.
- [ ] Projection is an explicit field list; cardinality and ordering are
      declared, with `Id` as the final sort tiebreaker.
- [ ] Every value is a bind; every dynamic identifier is schema-
      allowlisted; no concatenated user input anywhere in the text.
- [ ] Row bound stated (`LIMIT`, locator, or keyset) and the filter is
      selective on org-shaped data, plan-checked for large objects.
- [ ] Security mode named (`USER_MODE` default; `SYSTEM_MODE` and
      sharing exceptions carry a written reason).
- [ ] Null and empty-result behavior handled as data, not as errors.
- [ ] No query inside a loop; relationship breadth within documented
      caps; aggregates aliased and never used to fetch rows.
- [ ] Pagination survives more than 2,000 rows (keyset or locator -
      never `OFFSET` past its ceiling).
