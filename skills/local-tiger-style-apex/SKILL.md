---
name: local-tiger-style-apex
description: >
  Write or review Salesforce Apex code in the Owner's Tiger Style: safety-first
  Apex standard with explicit contracts, assertions, bounded work, and
  disciplined ownership. Use when writing, regenerating, refactoring,
  reviewing, or debugging Apex - especially triggers, bulk data services,
  integrations, and asynchronous processing. Toolchain pairing: apex_ls (the
  Jorje-based Apex Language Server) for LSP; apexfmt for formatting;
  Salesforce Code Analyzer v5 (PMD plus the SFGE graph engine for data-flow
  analysis) and lightning-flow-scanner, both driven through the sf CLI, for
  static analysis; the Salesforce Apex debugger adapters for DAP debugging.
  Covers governor-limit budgeting with headroom, bulkification as law,
  one-trigger-per-object handler architecture, user-mode CRUD/FLS enforcement
  and sharing discipline, and half-adversarial test splits. Trigger keywords:
  governor limits, bulkify, trigger handler, Queueable, Batchable, with
  sharing, USER_MODE, SOQL injection, Named Credentials, Test.startTest.
license: Apache-2.0
compatibility: >
  Requires Salesforce CLI (sf) with the Code Analyzer plugin, a JDK for the Apex Language Server jar (apex-jorje-lsp), and apexfmt for formatting. Built for Neovim with the Owner's diver config (lsp/apex_ls, lua/dap/apex); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: apex
    lsp: apex_ls
    formatter: apexfmt
    dap: salesforcedx-apex-debugger
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Apex

## Purpose

Apply the Owner's Tiger Style standard to Apex code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_APEX.md](references/TIGER_STYLE_APEX.md); this
file is the operational core. When the two disagree, the full guide wins.

Apex has one fact that shapes everything else: your code runs in someone
else's multitenant runtime, inside a transaction with hard budgets, in
system mode by default. A breached governor limit throws a
`LimitException` that **cannot be caught** — you do not handle limit
failures, you design so they never happen.

## Workflow

1. Declare the target org and API version up front: `sourceApiVersion`
   in `sfdx-project.json`, `apiVersion` in every `.cls-meta.xml`. Never
   run a deploy, test, or scan against an unnamed default org in a
   script; pass `--target-org` explicitly. Apex has no local runtime —
   every execution happens in an org.
2. Lay the code out as thin trigger → handler → service. Selectors own
   SOQL; services own logic and writes. One class per file, file named
   after the class.
3. Budget the transaction before writing it: expected SOQL, DML,
   callouts, heap, and CPU at the largest realistic bulk size (a
   200-record trigger chunk), with headroom per the guide's §5. Check
   the `Limits` class at runtime before expensive fan-out.
4. Set the security posture deliberately: `with sharing` on every
   class, user-mode database operations (or another guide §18
   mechanism) for user-facing data access. System mode is a documented
   exception, never the default you forgot to change.
5. Bulkify by construction: collections in, collections out; no SOQL,
   DML, or callouts inside loops. Write the 200-record test before the
   single-record happy path feels finished.
6. Review against the checklist below; the done gate is apexfmt clean
   plus Code Analyzer clean at the project's severity threshold.

## Operating Rules

- **Contracts first.** Every class header answers: sharing mode, CRUD/FLS
  enforcement mechanism, permitted inputs, rejected inputs, maximum
  records and governor budget per transaction, what state changes, and
  failure behavior — including whether failure leaves records unchanged,
  partially updated, or requiring compensation.
- **Errors:** throw domain exception classes for expected failures;
  catch only what the layer can interpret and add context when
  rethrowing. Partial DML goes through `Database` methods with
  `allOrNone = false` and every `SaveResult`/`DeleteResult` is
  inspected — a failed record is a result, never a silent skip. Never
  catch a broad `Exception` to make a test or a save "pass."
- **Bound everything.** Governor limits are the budget table in guide
  §5; design to at most half of any per-transaction limit at expected
  bulk. Chunk sizes, query row caps, retry counts, and async fan-out
  are named `UPPER_SNAKE_CASE` constants, never literals buried in
  loops.
- **Bulkification is law.** No SOQL, DML, or callout statements inside a
  loop — collect keys, query once into a `Map`, write once. Read large
  result sets with SOQL `for` loops so the platform streams them in
  chunks instead of materializing the whole set on the heap.
- **Control flow:** early returns for invalid cases; guard clauses for
  trigger context (`Trigger.isBefore`, operation type) at the handler's
  edge. A trigger body contains dispatch and nothing else.
- **Absence discipline:** SOQL results go into a `List` — a
  single-object query assignment throws `QueryException` on zero or
  multiple rows, so it is never a null check. An uninitialized
  `Boolean` is `null`, not `false`; test it explicitly. Use
  `String.isBlank` when both `null` and empty mean absent.
- **Names:** `PascalCase` classes, `camelCase` methods and variables,
  `UPPER_SNAKE_CASE` constants, units in names (`timeoutMs`,
  `batchSizeRecords`, `maxRowsPerQuery`). Suffixes carry the role:
  `*TriggerHandler`, `*Service`, `*Selector`, `*Batch`, `*Queueable`,
  and `*Test` for test classes.
- **Formatting:** apexfmt is the one formatter — tabs are apexfmt's
  design; do not fight it with a second tool. apex_ls's built-in
  formatting stays disabled in the diver config so the apexfmt hook is
  the only formatting authority. Pin apexfmt and sf CLI versions per
  project.
- **Functions:** ordinary methods stay near or below 70 lines. Apex has
  no named or default parameters: prefer a small parameter object over a
  fifth positional argument or a thicket of overloads.
- **Transactions are the resource boundary.** Savepoints are deliberate
  (they consume DML statements). Never make a callout after DML in the
  same transaction — the platform rejects it as uncommitted work; do the
  DML, then hand the callout to a Queueable or finalizer.
- **Security:** `with sharing` is the default declaration; `without
  sharing` needs a comment naming why. User-context CRUD/FLS is
  enforced with user-mode operations (`AccessLevel.USER_MODE`,
  `WITH USER_MODE`, `WITH SECURITY_ENFORCED`) or
  `Security.stripInaccessible` — pick one per boundary and say which.
  Dynamic SOQL takes bind variables via `Database.queryWithBinds`;
  object and field names come from describe-driven allow-lists, never
  from concatenated user input. Callouts go through Named Credentials;
  endpoints and secrets are never literals in code.
- **Async:** Queueable is the default async mechanism; Batchable is for
  volume; `@future` is legacy-only. One child job per Queueable, chain
  depth capped explicitly with `AsyncOptions`, and every async job
  ships with a failure story (transaction finalizer, error record, or
  monitored log) — a failed job that nobody sees is a defect.
- **Determinism:** SOQL without `ORDER BY` is unordered — say the order
  or accept none. Tests build their own data with factories and never
  read org data (`SeeAllData` stays off); a test that passes only
  against one org's data is not a test.
- **Comments explain why**, not what. The class header is a contract:
  sharing mode, enforcement mechanism, governor budget, and any
  system-mode exception with its reason.

## Output Contract

Apex you produce for the Owner must: compile at the project's declared API
version; declare a sharing mode on every class; enforce CRUD/FLS
deliberately at every user-facing boundary; contain no SOQL, DML, or
callouts in loops; budget every transaction against guide §5 with
headroom; name batch sizes and limits as constants; route callouts
through Named Credentials; ship tests that cover the bulk case and the
adversarial case (unauthorized user, oversized input, partial failure);
be apexfmt-clean; and pass the review checklist.

## Review Checklist

- [ ] Org and API version declared; class header states sharing mode,
      CRUD/FLS mechanism, and governor budget.
- [ ] No SOQL, DML, or callouts in loops; reads over ~200 rows stream
      via SOQL `for` loops.
- [ ] Worst-case bulk transaction (200-record chunk) uses ≤ half of
      any per-transaction governor limit, or the excess is a named,
      reviewed exception.
- [ ] User-facing data access enforces the running user's permissions
      (user mode / security-enforced / stripInaccessible); system-mode
      paths carry a written reason.
- [ ] Dynamic SOQL uses binds and allow-listed identifiers only.
- [ ] Callouts use Named Credentials, explicit timeouts, and run after
      commit or in async — never after DML in the same transaction.
- [ ] Async jobs are bounded (chain depth, batch scope) and have a
      visible failure path.
- [ ] Tests: factory data, no `SeeAllData`, bulk case at 200 records,
      adversarial cases assert rejections, `Assert` calls in every test.
- [ ] apexfmt reports no diffs; Code Analyzer is clean at the project
      gate (PMD `Recommended` minimum, SFGE on security-sensitive code).
- [ ] ordinary methods ≤ ~70 lines, lines ≤ 100 cols where apexfmt
      leaves the choice to you.
