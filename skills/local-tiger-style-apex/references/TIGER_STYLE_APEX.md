<!-- TIGER_STYLE_APEX.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Apex

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** Salesforce orgs on a declared API version
(current Winter '27, API 68.0; pin per project, raise only as a reviewed
change) · **Review aids:** 100-column lines, ~70-line functions, subject to
the formatter · **Platform:** Arch Linux + sf CLI to develop; all execution
in an org, no local Apex runtime.

Independent adaptation of TigerBeetle's Tiger Style and Tiger Style for
Lua v1.0; not an official standard. **MUST** = safety requirement;
**SHOULD** = default, changeable with a documented reason. Never damage
formatter output for a metric.

## 1. Contract

Correctness/invariants/bounds/authority, then predictable resource use and
measured optimization, then readability/review/testability.

- **The transaction is the unit of accountability:** triggers, flows, and
  API calls around your code share one governor budget; contracts are per
  transaction, not per method.
- **`LimitException` cannot be caught.** Budgeting is design, not recovery.
- **Authority must be explicit; defaults vary by API version:** ≤66.0 defaults to
  system mode (CRUD/FLS/undeclared sharing ignored); ≥67.0 database ops
  default to user mode and omitted sharing to `with sharing`. Declare and
  enforce explicitly either way (§18); never inherit posture from a
  default or caller.

Record per public operation: **input → validation → bounded query →
bounded computation → validated change → commit → cleanup**, plus whether
failure leaves state unchanged, partial, or needing compensation.

## 2. Runtime Assumptions

API version pinned in `sourceApiVersion` and each `.cls-meta.xml`;
behavior/SOQL/`Database` methods vary by version, so raising it needs a
regression pass (three releases/year; Winter '27 = 68.0, Summer '26 =
67.0). Case-insensitive (naming carries readability); multitenant-hosted
(no local execution/filesystem/threads/controlled clock). Tests differ:
limits per method, async synchronous in `startTest`/`stopTest` — green
proves logic, not production budgets. Org shape
(edition/licenses/packages/features) changes behavior; state validated orgs.

## 3. Layout

SFDX source; one class per file named after it (+`.cls-meta.xml`); one
dispatch-only `<Object>Trigger` per object. `force-app/main/default/`: `classes/`,
`triggers/`, `objects/`, `lwc/` (own guides), `flows/` (scanned, never
hand-edited XML). Role legible from name/location; query+decide+write+
callout in one class is four classes. Retrieved metadata: read the diff.

## 4. Assertions

`System.assert`/`Assert` throw and cannot be stripped — a production
assertion aborts the transaction. Reserve for programmer invariants (code
wrong, not user); expected invalid input throws a domain exception (§7).
No mutation, callout, or authorization decision inside an assertion. A
test without an `Assert` proves only that nothing threw
(`ApexUnitTestClassShouldHaveAsserts`).

## 5. Bound Everything

Per-transaction limits verified 2026-10-14; releases move them, so code
reads `Limits` (`getQueries()`, `getLimitQueries()`, `getCpuTime()`, …),
never any document including this one.

| Resource | Synchronous | Asynchronous |
| --- | --- | --- |
| SOQL queries / rows | 100 / 50,000 | 200 / 50,000 |
| `Database.getQueryLocator` rows | 10,000 | 10,000 |
| SOSL queries / rows each | 20 / 2,000 | 20 / 2,000 |
| DML statements / rows | 150 / 10,000 | 150 / 10,000 |
| Callouts / cum. timeout / body | 100 / 120 s / 6 MB | 100 / 120 s / 12 MB |
| Heap / CPU / max execution | 10 MB / 10 s / 10 min | 25 MB / 60 s / 10 min |
| `@future` invocations | 50 | 0 batch/future; 50 Queueable |
| `enqueueJob` | 50 | 1 chained child |
| `sendEmail` / immediate `EventBus.publish` | 10 / 150 | 10 / 150 |
| Trigger recursion depth | 16 | 16 |

Trigger chunks ≤200 (2,000 platform-event/CDC): design/test at chunk
size. Batch scope 200/2,000 max, QueryLocator ≤50M rows, ≤5 batch jobs
queued/active, limits reset per `execute()`. All async shares **250,000
executions/24 h or 200 × licenses, greater** — fan-out math against that.
Scheduled Apex: synchronous limits, ≤100 classes (5 Developer Edition).
Callout timeout default 10 s; set explicitly within 120 s cumulative.

**Headroom (policy):** worst realistic case SHOULD use ≤half of any
limit, $U_{\text{feature}}+U_{\text{org automation}}\leq\tfrac12L$ per
resource; excess justified in the header with its measurement. Bounds are
named `private static final` constants with units; literal `200` in a loop
is a finding. Retries only idempotent/keyed; in-transaction only within
budgets, else async (fresh transaction, visible failure).

## 6. Control Flow

Early returns; happy path at one indent. Handlers guard on trigger context
at the edge, one method per case. Iterate deliberately bounded lists, or
SOQL `for` loops for large sets (platform streams 200-record chunks
instead of materializing on the heap). No SOQL/DML/callouts in loops (§26).
Hierarchy recursion gets an explicit depth bound; depth 16 is a wall.

## 7. Errors

Domain exceptions (small family per boundary) for expected failures;
platform exceptions propagate with context. Bulk writes: `Database`,
`allOrNone=false`, inspect every result — no silent skip, no false atomic
(plain `update` rolling back 199 good records). Surface `DmlException`
structure (`getDmlFieldNames/Message/Type`) to logs/error records;
Lightning throws user-safe `AuraHandledException`, detail server-side.
Broad `catch (Exception)` only at a boundary that logs/records/rethrows
or converts to a defined failure.

## 8. Absence and Null

No `Optional`/null-safe navigation to lean on. Query into a `List`, check
`isEmpty()`; single-object assignment throws on zero/many rows (allowed
only under a controlled unique constraint, named in a comment).
Uninitialized `Boolean` is `null` and throws in conditions: initialize, or
compare `== true`. `String.isBlank` unifies null/empty/whitespace; use
separate checks when they differ. Query collections are empty, never
`null`; unqueried collection fields are `null`, never empty. Defaults are
named constants with reasons, applied at the boundary.

## 9. Numbers and Units

`Decimal` (exact) is money and anything reconciled to the cent; `Double`
only measurements with bounded error; never route `Decimal` via `Double`.
`Integer` (32-bit) for counts/bytes/timeouts until volume needs `Long`
(64-bit). Units in names: `timeoutMs`, `heapBudgetBytes`, `retentionDays`.
`Datetime` is GMT rendered in user zone — state the business rule's zone;
`Date` is zone-free for day rules. Division by zero throws: validate.

## 10. Collections

`Map<Id,SObject>` from one query is the bulk workhorse. Dedupe keys in
`Set<Id>` before querying (duplicates pay row budget). SOQL field list is
a contract: only fields read (heap/CPU/FLS), no fewer — unselected fields
are silently `null`. Typed wrappers over `Map<String,Object>` across
layers; untyped only at dynamic integration edges, validated there.
Ordering explicit (`List.sort()`/`Comparable`); producers name the order
consumers get.

## 11. State

**Transaction:** statics shared within it (incl. trigger chunks), clean
next — caches/recursion guards. **Job:** `Database.Stateful` members
serialize per `execute()` against heap (counters/IDs, not collections);
Queueable members serialize at enqueue. **Durable:**
records/metadata/settings/cache — concurrent; read-modify-write needs a
second-writer plan.
Validate against freshly queried records; state partial policy first.

## 12. Functions

~≤70 lines, split query/decide/write. No named/default arguments or
return-type overloading; parameter-type overloads misuse easily. Past 3–4
parameters or a second boolean, use a parameter class. Stateless =
`static`; configuration earns instance state + validating constructor.
Stable returns: wrapper or domain exception, never null/empty/exception
mix for one failure; bulk returns per-record outcomes. Clock/randomness/
external systems behind a field or seam so adversarial tests are writable.

## 13. Scope

Narrowest scope that works; members `private` by default. `global` is a cross-namespace commitment
(managed package: effectively forever) for deliberate external surface
only (`@RestResource`, `InvocableMethod`, managed APIs), documented.
`@TestVisible` is a reviewed exception. Inner classes hold
wrappers/parameters, not hidden services. Sharing declaration is scope;
changing it is an authority change (§18).

## 14. Resource Lifetime

Callout after uncommitted DML is rejected: read → callout → write, or
commit + async. Savepoint/rollback each cost a DML statement; rollback
invalidates later savepoints, releases locks. Locks hold to commit:
update late, once. `System.Finalizer` (one/Queueable, own transaction):
compensation/notification/one retry. Files are size-validated bounded DML.

## 15. Memory

Heap (10/25 MB) is shared: query results, JSON, callout bodies (6 MB
response ≈ most of synchronous heap), job state, error strings. Stream
with SOQL `for`; hold only needed fields; `String.join`/`JSONGenerator`,
not `+=` loops. Cache `Schema` describes in per-transaction static maps;
no cross-transaction singleton exists. Count/sample/bounded-batch loop
accumulation instead of unbounded message lists.

## 16. Performance

Measure in-org (`Limits`, debug log); no laptop benchmark. Query/row
count first (bulkify), then selectivity (indexed Id/Name/lookups/external/
unique, selective dates; leading `LIKE`/`!=` scan — Query Plan shows
cost). CPU: loop concatenation, fat JSON, long regex, describes in loops,
profiled at real volumes. SOQL >120 s cancelled: precompute/index/batch.
Remote rate limits are your budget. ApexGuru complements §5 arithmetic.

## 17. Determinism

No `ORDER BY` + unique tiebreaker (`Id`) = unspecified order, required
for first/pagination/diff. `Map`/`Set` iteration is not a contract; sort
keys before serializing/comparing/hashing. Time is an input (pass in, or
read once at boundary). Scheduled/queued work tolerates late/twice/never
and says which. Missing configuration throws a domain exception, not a
late `null`. Locale/zone affect rendering, not storage.

## 18. Security

User-facing code runs with the user's authority; system mode is a named
exception. Sharing does not cover CRUD/FLS.

**Sharing, every class:** `with sharing` default; `inherited` for
varied-context utilities (justified); `without` only named platform work
with header reason, never "the query was easier". Silence lets a caller
or default decide.

**CRUD/FLS, one named mechanism per boundary:** prefer **user mode**
(`AccessLevel.USER_MODE` on `Database` ops/`queryWithBinds`,
`WITH USER_MODE` in static SOQL; enforces CRUD+FLS+sharing).
`WITH SECURITY_ENFORCED` is legacy, removed API 67.0+ (won't compile).
`Security.stripInaccessible` (`SObjectAccessDecision`) trims
system/integration data before DML/display. Describe checks (`isAccessible()` etc.) for legacy only.
PMD `ApexCRUDViolation` is a tripwire, not the fix; SFGE data-flow
analysis runs on security-sensitive code.

**Injection:** binds (`:name`, `queryWithBinds` maps) are values, never
query text. Object/field names come only from describe allow-lists, never
request parameters. `escapeSingleQuotes` is a legacy patch, not a strategy.

**Credentials/logs:** Named Credentials (External per-user),
`callout:Name/path`; no embedded secrets or tokens in logs (shapes/
counts/IDs only). **Output:** no Visualforce `escape="false"` without
sanitization (`{!HTMLENCODE(...)}`); `@AuraEnabled` is API surface under
class authority, `cacheable=true` read-only.
**Triggers** are system-context for CRUD/FLS — data copying there is an
authority decision.

## 19. Source Safety

Never commit credentials: `.sfdx/` state, JWT keys, `sfdxAuthUrl` (a
refresh token = the org). Check `.gitignore` first; a committed auth URL
needs rotation, not a cleanup commit. Tooling secrets from environment/
secret store, never project files, even "temporary". Retrieved metadata
enters via normal diff review; org drift is a finding. Analyzer/deploy
artifacts have owners/retention and are sensitive. Audit `.forceignore`
when metadata won't move.

## 20. Processes

`sf` via argument array, never shell-built strings. `--target-org` on
every non-interactive call. Deadlines + bounded output (hung `sf` must not
freeze editor/pipeline; diver DAP bounds CLI calls). Exit status is the
contract for analyzer/deploy/test gates — never grep output for "error".
`--json`/SARIF for tools, table/HTML for people.

## 21. Async

Larger budgets (200 SOQL, 25 MB, 60 s) plus the shared daily budget (§5).

| Mechanism | Use | Contract |
| --- | --- | --- |
| Queueable | Default deferred/post-commit/sequencing | 1 child/job; 50 enqueues sync, 1 async; serializable params; job Id; finalizer |
| Batchable | Thousands–millions | Scope 200/2,000; limits reset/`execute()`; ≤50M rows; 5 concurrent |
| Schedulable | Recurring | Synchronous limits; ≤100; pair with Batchable |
| `@future` | Legacy only | Primitive args, no chaining/Id, invisible failure |
| Platform events | Decoupled, after-commit | Publish-after-commit costs DML each; subscribers obey §26 |

Cap chain depth in code (production has no ceiling; Developer/trial cap
5): counter + named constant/`AsyncOptions`; data exits still need a
ceiling. Every job has a failure story (finalizer, `finish()` + error
records) — a bare `Failed` `AsyncApexJob` row is silence by design.
Assume retry/overlap: idempotent/version-checked writes.
Fan-out arithmetic org-wide; enqueue per chunk. Partition by
non-overlapping records, or bounded-retry row locks.

## 22. Naming

Classes `PascalCase`, members/methods `camelCase`, constants
`UPPER_SNAKE_CASE` (PMD-enforced convention, since the language won't).
Suffixes are promises: `*Service`, `*Selector`, `*TriggerHandler`,
`*Batch`, `*Queueable`, `*Schedulable`, `*Test`, `*TestFactory`. Units and
bounds in names; booleans as predicates (`isEscalated`, `shouldRetry`);
`escalateOpenCases`, not `process`. API names are permanent-ish; renaming
is a migration.

## 23. Formatting

apexfmt only (tabs by design, `-w` rewrite, `-l` check); apex_ls
formatting disabled in diver, apexfmt hook owns save. Pin version;
upgrade = own repo-wide commit. 100 columns governs what the formatter
leaves you. Vendor-documented Prettier + `prettier-plugin-apex` is the
alternative most tooling assumes; switching needs a one-project trial,
reviewed diff, recorded decision — never both on one tree.

## 24. Comments

Explain why (usually platform behavior code can't show). Class header is a
contract: purpose, sharing, CRUD/FLS mechanism, budget, failure behavior.
Document system-mode sections + reasons, governor choices, recursion
guards, `@SuppressWarnings` (rule + evidence). Public/`global` ApexDoc:
parameters with units, returns, exceptions, side effects. Examples run in
scratch orgs with factory data, never production.

## 25. Dependencies

2GP/unlocked packages pinned; upgrade = reviewed change + test pass.
Copied-in libraries are yours to maintain; record upstream version. OSS
libraries whole or not at all, evaluated for bulkification and §18.
Managed packages share transactions/budgets both ways. sf CLI, Code
Analyzer, apexfmt are pinned dependencies; analyzer rule changes turning
gates red are information.

## 26. Bulkification and Triggers

**Law:** no SOQL, DML, or callouts in loops — collect keys, one query into
a `Map`, accumulate writes once per object/operation (`Database` methods
for partial success), batch or async callouts. Trigger-path methods take
and return collections; single-record overloads are thin wrappers. Test at
200 (§28).

**Triggers:** one per object, dispatch-only body. Handler routes by
`operationType`/before-after to services taking `Trigger.new`/`oldMap`
as parameters (never globals). Before mutates `Trigger.new` free of DML;
after pays DML for self-changes. Recursion guard: static `Set<Id>`, not a
boolean. Rules/flows/workflow share the transaction in platform order.

**Traps:** mixed DML (`MIXED_DML_OPERATION`; setup `User`/`UserRole` +
non-setup) needs an async boundary. Custom metadata is deployable config (not runtime/secret/
per-record); its queries don't consume the SOQL limit, rows still count.
`@InvocableMethod` is bulk, breaking-change-averse flow API. Static
initializers/constructors: no queries/DML/callouts. JSON is case-sensitive
though Apex isn't: pin serialized names.

## 27. Arch Linux Development

Arch + Neovim (diver) workbench, org runtime. Pinned set: sf CLI, JDK
17/21 (Jorje apex_ls + analyzer Java engines), apexfmt, Code Analyzer
(PMD/SFGE/ESLint/RetireJS/CPD/flow; flow needs Python 3.10+),
lightning-flow-scanner via flow engine (table in Detail Files).
Headless auth: JWT flow or `sfdxAuthUrl` from secret store outside repo;
browser login is for humans, scripts never depend on it.

```sh
apexfmt -l force-app/main/default/classes force-app/main/default/triggers
sf code-analyzer run -w force-app --rule-selector "pmd:Recommended" \
  --severity-threshold 2 -f report.sarif
sf apex run test --test-level RunLocalTests --target-org <alias> --wait 30
sf project deploy start --dry-run --test-level RunLocalTests \
  --target-org <alias>
```

Never deploy unreviewed; findings are a worklist, not a verdict.

## 28. Testing

Executable specification + deploy gate (≥75% org coverage floor, not
target). Half validation, half adversarial. **Validation:** 200-record
factory bulk in `startTest`/`stopTest`, per-record asserts; boundaries
0/1/chunk/chunk+1; async asserted synchronously, batch small scope;
`runAs` minimum-permission users. **Adversarial:** unauthorized user
(refuse/trim, asserted), 201 records, blank/duplicate keys, FLS payload,
partial failure 1/200, recursion at guard, `HttpCalloutMock` callouts incl.
500/malformed/timeout. **Hygiene:** `@TestSetup`, `SeeAllData` off always,
asserts everywhere, no order/org dependence; coverage reported per class.

## 29. Review Checklist

- [ ] Org/API declared; headers state sharing, CRUD/FLS, budget, failure.
- [ ] Worst case (200 chunk + automation) within §5 headroom, `Limits`-
      measured on hot paths.
- [ ] No SOQL/DML/callouts in loops; collections in/out; dispatch-only
      trigger, one per object.
- [ ] User authority enforced (user mode/`WITH USER_MODE`/
      stripInaccessible; `SECURITY_ENFORCED` only API ≤66); system-mode
      reasons written.
- [ ] Dynamic SOQL binds + allow-listed identifiers only.
- [ ] Named Credentials, explicit timeouts, no callout after DML; no
      secrets in code/settings/logs.
- [ ] Async bounded, observable, idempotent.
- [ ] Factory-data tests: bulk + adversarial, asserts everywhere, >75%
      on owned classes.
- [ ] apexfmt clean; Code Analyzer clean at gate (PMD `Recommended`,
      SFGE security-sensitive, flow triaged).
- [ ] Methods ≤~70 lines; exceptions name owner/reason/evidence/review date.

**Final rule:** sharing posture, authority checks, budget, bulk and
failure behavior, and async consequences are readable from the class —
hidden conventions are the ones that page you.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-apex/references/EXAMPLES_AND_ANTI_PATTERNS.md`
  — avoid/prefer table; worked `CaseEscalationService` with tests.
  Open to review or copy the example.
- `~/workspace/custom-skills/local-tiger-style-apex/references/TOOLCHAIN_LAYOUT_SOURCES.md` — toolchain table/install,
  Neovim/DAP loop, repo layout, sources [A1]–[A12] (2026-10-14). Open to
  set up tools or verify a platform claim; `Limits` outranks tables.
- `~/workspace/custom-skills/local-tiger-style-apex/references/DOCUMENTATION_AND_MODELS.md` — full budget equations and
  documentation-media rules. Open for budget arguments or doc media.
