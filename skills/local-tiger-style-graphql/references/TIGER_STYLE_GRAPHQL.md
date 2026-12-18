<!-- TIGER_STYLE_GRAPHQL.md — Independent language adaptation; no active scripts. -->
# Tiger Style for GraphQL

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** GraphQL specification, October 2021 edition
(current); GraphQL.js v17 reference implementation · **Line width:** 100
columns, subject to formatter · **Review:** one operation per document
section · **Platform:** Arch Linux; portable text. Follows the Tiger Style
for Lua structure. Worked example, toolchain commands, full test lists,
persisted operations, federation, sources: detail files at the end. Section
numbers are stable across all four files.

## 1. The Tiger Style Contract

Independent adaptation of TigerBeetle's Tiger Style and Tiger Style for Lua
v1.0; not an official TigerBeetle standard. Hierarchy: (1) correctness,
invariants, bounds, authority boundaries; (2) predictable resource use,
measured costs; (3) readability, review, testing, maintenance.

A schema is a contract for clients the author does not control: permitted
operations, failure outcomes, maximum work, nullability, evolution policy.
A passing parse is not validation plus §5 runtime limits. **MUST** = safety
requirement; **SHOULD** = default, changeable with a documented reason.
Specification facts and project policy stay separate — where October 2021
is silent (no page-size ceiling), this guide states its policy instead.

Per public operation record: **document → parse → validate → authorize →
bounded execution → response**, and whether a failed mutation leaves state
unchanged, partially updated, or requiring recovery. Partial mutation behind
a successful-looking response is GraphQL's silent failure.

## 2. Specification and Toolchain

Normative: **October 2021 edition**. Reference implementation: **GraphQL.js
v17** (June 2026, first major since October 2021). Draft-only features —
`@defer`/`@stream` incremental delivery, client-controlled error behaviour —
are experimental in v17 and outside the baseline: using them is declared
explicitly and pins the executing implementation.

Three artefact kinds, kept separate: **SDL** defines the type system and
roots; **executable documents** (operations, fragments) are meaningless
except validated against one schema; **introspection results** are data,
not source — never hand-edit a dump and call it the schema.

Toolchain: **LSP** `graphql-lsp` (graphql-language-service-server); Diver's
`lsp/graphql_ls.lua` runs `graphql-lsp server -m stream` for `graphql`,
`javascriptreact`, `typescriptreact`, root markers `.graphqlrc*`,
`.graphql.config.*`, `graphql.config.*` — without a `.graphqlrc` there is no
schema to check against. **Formatting:** prettier (`prettierd`, then
`prettier`, §23). **DAP:** not applicable; debugging is host-language tooling.
**SCIP:** not configured in Diver. A missing tool is a missing gate. Arch commands:
`TOOLCHAIN_AND_TESTING.md`.

## 3. Schema and Document Layout

Schema files hold only the contract: one `schema.graphql`, or `schema/` by
domain when one file outgrows review. Documents live with their client/test,
named for their operation (`operations/GetDevice.graphql`), never in schema
files; one surface per file; shared fragments are own files, imported.

Schema order: `schema` definition (when explicit), roots, domain types in
dependency order, inputs, enums, scalars, directives. In a type: `id`,
read fields, relationship fields, deprecated last (§17 for canonical form).
Every public type, field, argument, enum value carries a
`"""description"""`: what it is, units if numeric, null behaviour if
nullable (§24).

## 4. Assertions: Validation

No `assert`; the pipeline asserts. **Parse**, bounded (§5 size/token limits
before AST allocation); unparseable documents are rejected whole.
**Validate** in a repository gate — reference `validate` or pinned
equivalent, `specifiedRules` plus deliberate additions, never removals.
**Custom rules** assert what the spec cannot see (ceilings, "mutations
require an idempotency key", "no internal-only field publicly") at the same
gate, not as resolver folklore. Resolvers trust validation's constraints;
database/other-service values are revalidated at the boundary.

## 5. Bound Everything

Bounds are named policy constants; descriptions state those clients can
hit, the server enforces all.

| Bound | Default | Enforced |
| --- | --- | --- |
| Request size | 64 KiB/document | HTTP layer, before parse |
| Depth | 10 field levels | Validation rule |
| Complexity | 1,000 units (field 1, lists × page size) | Validation rule |
| Page size `first`/`last` | default 50, max 200 | Description + resolver |
| Unpaginated list | max 1,000, closed sets only | Schema review |
| Execution time | 10 s/operation | Server deadline, cancels resolvers |
| Subscription fan-out | 100/credential | Server admission |
| Introspection | disabled or allow-listed in production | Server config |

Growable lists **MUST** take cursor pagination (`first`, `after`) returning
a connection (`edges`/`pageInfo`), or record why the set is closed
(enum-backed, per-parent maximum in the data model). `first`
above maximum: rejected (preferred) or clamped, description stating which;
the spec defines no `Int` range, so this is code-enforced policy. Aliases/
fragments count after expansion; `@skip`/`@include` fields are charged as
if executing. Batching multiplies every bound: forbid or budget it.

## 6. Control Flow

One operation per request; multi-operation documents are persisted reviewed
bundles (§33). Fragments are named for data (`DeviceSummary`, not
`HomeScreenBits`), narrowest type condition. Field order is presentation:
queries execute in document order, mutation roots serially. Sequenced
mutations are separate root fields/operations — never argument-encoded
programs. No string-built conditional chunks (§18); variability lives in
variables and `@include`/`@skip`. Query roots are side-effect-free.

## 7. Error Handling

Failures ride the `errors` array: `message`, `path`, and by policy a stable
`extensions.code`. Codes are a published enum — `BAD_USER_INPUT`,
`UNAUTHENTICATED`, `FORBIDDEN`, `NOT_FOUND`, `CONFLICT`, `RATE_LIMITED`,
`INTERNAL` to start (Apollo-popularised convention, not specification);
add deliberately, never emit raw exception class names. Messages carry no
stack traces, SQL, paths, or other tenants' data; diagnostics go to the
server log with operation name and request id (also in `extensions`).

Partial data is designed: failing nullable field → `null` plus error;
failing non-null → parent nulls (§8). Caller-actionable mutation failure is
data — payload `errors: [MutationError!]!` or result union; the errors
array is for what changing the entity cannot fix. Validation failure:
errors, no `data`, no executing valid-looking parts. Never sentinels
(`-1`, `""`, half-built objects).

## 8. Nullability, Absence, Defaults

A non-null field resolving null/erroring propagates null to the nearest
nullable parent, discarding its other fields; at the root, `data` is null.
**Non-null is a guarantee, not a wish**: `!` only where the value exists by
construction (`id`; `NOT NULL` column *and* checked invariant). "Usually
there" is nullable. Lists: `[T]`, `[T!]`, `[T]!`, `[T!]!` — choose
deliberately, justify each expected null; `[T!]!` only for closed
resolver-built lists, database lists usually `[T!]`.

Non-null argument without default is required, with default omittable;
meaningful defaults are described ("default 50 when `first` omitted") and
never widen a §5 bound. Update-input fields state whether optional means
ignored or absence-means-unchanged. A nullable variable may not feed a
non-null argument without a default/guard the validator accepts
(`AllVariableUsagesAreAllowed`); never rely on server leniency. `null`,
absent, empty are three states (not provided / provided as null / a value);
update mutations document patch (absent = unchanged) vs replace (absent =
error).

## 9. Numbers, Counts, Units

`Int` is signed 32-bit (±2^31 coercion limit). Counters, byte sizes,
timestamps, money that can exceed it **MUST NOT** use `Int`: `ID`-shaped
strings, a documented scalar (`Long`, stated serialisation and range), or
split fields. `Float` is IEEE 754 double; money is never bare `Float` —
integer minor units (`amount_minor: Int!` + `currency: String!`) or a
decimal scalar. Units ride in names (`timeout_ms`, `size_bytes`,
`duration_seconds`); bare `timeout` is a defect. Timestamps: scalar with
stated format, RFC 3339 UTC by default — never epoch `Int` or free-form
strings. `total_count` promises exact; estimates are named as estimates.
Enums are closed vocabularies; open ones (country codes, MIME types) are
`String` with stated format — a missing enum value blocks clients entirely.

## 10. Types, Fields, Data Shapes

Types model domain entities, not tables; meaningless columns stay
server-side, column renames never rename fields. One entity, one type from
every parent; anonymous per-field shapes drift. Interfaces only for uniform
treatment (`Node`/`id: ID!`); one implementor is premature. Unions model
outcomes/heterogeneous results (object members only); mostly-shared members
want an interface or kind enum. Inputs stay separate from outputs — they
evolve oppositely. Custom scalars declare serialisation/parsing/range,
validated both ways; `JSON`/`Any` forbidden by default, else bounded (§5)
with named validator. One field, one shape; shape-changing arguments mean
two fields. Relay connections by default; cursors opaque, stable-keyed
(never forgeable offsets), documented as opaque.

## 11. State and Mutation

Mutations are scoped verbs (`updateDevice`, `revokeApiKey`); generic
`save(object: JSON)` is forbidden. Descriptions name failure atomicity:
all-or-nothing, per-item, or compensating (compensation named). Retryable
mutations — in practice all — accept an idempotency key or are naturally
idempotent, deduplication window stated. Ordering is serial root execution
only (§6); cross-operation order uses returned ids/versions, not timing.
Optimistic concurrency in the open: `expected_version`/etag in, `CONFLICT`
out (§7), never silent last-writer-wins. Deletes return what was deleted
(id minimum); soft-delete visibility is stated.

## 12. Operations and Resolvers

Operations are named (`query GetDevice`), unique per codebase; anonymous
only in throwaway exploration — names key logs, registries, errors. Request
exactly the fields used; touched fields become load-bearing. Variables carry
varying values; literals only for meaning-bearing constants. Resolvers are
thin (authorize, delegate, shape); rules live below, testable without
GraphQL. N+1 is a schema smell: batch relationship loading (DataLoader);
ask each field's cost at 200 parents. `ID`s are opaque until resolved to a
caller-visible entity (§18).

## 13. Schema, Executable, Transport Lanes

**Schema (SDL):** contract; review + breaking-change gate (§14); nothing
executable. **Executable:** client-owned; gate-validated against its target
schema version; fixtures likewise, stale ones fixed/deleted, never skipped.
**Transport:** POST JSON (`query`/`variables`/`operationName`;
graphql-over-http draft is the reference); status policy stated/consistent
(strict: validation failure 400-class; many servers 200 with errors); GET
only persisted/read-only. Never mix lanes: no hand-edited generated SDL, no
operations in descriptions, no stored documents without re-validation.

## 14. Lifetime and Evolution

Additive evolution, not path versioning; a breaking redesign is a new API
surface, decided explicitly. Deprecation: `@deprecated(reason: "Use X;
removal after 2027-01-01")` → telemetry shows zero use → removal listed in
release notes; reason mandatory, names the replacement. Gate diffs candidate
vs deployed schema (`findBreakingChanges`/registry equivalent); flagged
changes are reverted or linked to their deprecation. Renames are
remove-plus-add across an overlap window. Every type has a recorded owner
(`CODEOWNERS` or description first line); orphans are removed or adopted.
Root names follow specification defaults absent an explicit `schema`.

## 15–17. Memory, Performance, Determinism

§5 bounds are the memory control: reject by complexity before execution,
never truncate mid-stream; enforce request size before full buffering where
possible; bounded subscriber buffers, stated slow-consumer policy;
introspection restricted (§18), never cached unauthenticated at the edge.

Measure per operation (latency, resolver timings by name); API averages hide
the pathological operation. Expensive: deep nesting, list-of-lists,
unpaginated fields, unbatched resolvers. Complexity budgets come from
measured costs. Caching layered/named: HTTP only persisted GET, explicit
keys; response cache keyed (operation, variables, caller), never document
alone where authorization differs; field-level only under stated freshness.
Persisted operations (§33) remove parse/validate cost. Schema size is not a
runtime cost; no mega-fields saving unmeasured round trips.

Committed SDL uses the one formatter (§23); canonical schema comes from the
pinned printer, in the gate, byte-reproducible. Authored order stays stable
(additions last unless grouping argues otherwise). Enums alphabetical unless
natural order, stated. Client types regenerate from the same schema hash;
a stale-schema client is a version-skew incident.
Response key order is not contractual; tests compare parsed responses,
except golden persisted hashes.

## 18. Security

Authorization is per-field in resolvers; hiding fields is not authorization.
Introspection off in production or operator-restricted; public schema is a
recorded decision. §5 limits precede resolvers. Errors leak nothing (SQL,
traces, existence oracles); "not found"/"not yours" share `NOT_FOUND` where
isolation matters. Never interpolate values into documents (§6, §12);
arguments are data-layer parameters. Persisted operations are the
first-party default (§33). Subscriptions authenticate at connect, re-check
on access change. Rate-limit per credential + cost. Consider disabling
field suggestions with introspection.

## 21. Concurrency and Subscriptions

Query fields execute concurrently in most implementations: resolvers are
safe under concurrent invocation, relying on neither field order nor
unsynchronized shared state. Mutation roots are serial (§6). Subscriptions
create their source stream only after authentication/argument validation,
re-authorize every event (§18), apply §15 buffer policy, tear down on
disconnect, and state delivery semantics (at-most/at-least-once, ordering,
reconnect gaps) in descriptions. Long jobs are a start-mutation returning
an id plus a status query. Full rules: `OPERATIONS_AND_COMPOSITION.md`.

## 22–24. Naming, Formatting, Documentation

Types/inputs `PascalCase`; fields/arguments/variables/directives
`camelCase`; enum values `UPPER_SNAKE_CASE`; operations `PascalCase` verb
phrases; fragments `PascalCase` data names. Domain names, not
storage/transport (`device`, not `deviceRow`); booleans are predicates
(`isActive`); instants (`createdAt`) vs unit durations (`uptimeSeconds`,
§9); same name, same meaning; abbreviations are the domain's own.

One pinned formatter: prettier (`.prettierrc`/manifest); Diver's
`prettierd`→`prettier` chain shares the config (speed, not style). It owns
2-space indent, braces, wrapping at configured width (guide 100; prettier
default 80 — project picks, config records). Never hand-format against it.
Descriptions at final width avoid reflow diffs. Gate: `--check`.

`#` comments are invisible to clients/codegen/introspection: contract lives
in `"""descriptions"""` before each definition — what it is, units/ranges
(§9), null behaviour (§8), cost and bound notes (§5), one or two sentences;
needing a page means the field does too much. `#` carries maintainer
rationale only. Operation files carry a `#` header: owner, caller,
persisted hash once registered (§33).

## 26. Language-Specific Engineering

Omit `schema` for default root names; write it otherwise or for schema
directives. Specified directives: `@include`, `@skip`, `@deprecated`,
`@specifiedBy`; others SDL-defined with locations, documented like fields.
`@deprecated`: fields/enum values in October 2021; argument/input-field is
implementation-supported — pinned only, stated, reason never empty.
`@oneof` (draft, opt-in v17) models exactly-one-of; absent it, payload
errors (§7) carry the contract, never unchecked all-nullable fields.
Interface-inheritance, repeatable directives, `extend type` are October
2021 features; extensions beside their base type merge back. Non-root
`Query`/`Mutation`/`Subscription` and `__` names are rejected. Subscription
roots: real streams only; polling is a query with a delay.

Filesystem/process/dependency discipline, persisted operations, federation,
layout (§§19–21, 25, 32–35): `OPERATIONS_AND_COMPOSITION.md`. Briefly:
generated files written atomically, committed or git-ignored, never both;
`.graphqlrc` paths project-relative, no `..` escapes, reviewed like code;
gates are local exit-coded commands at pinned versions; implementation,
gateway, codegen, linters pinned with their specification edition.

## 28. Testing

Half validation, half adversarial, against the real validator and server
with fixture data — hand-rolled parsers prove nothing. Validation: schema
builds; every committed document validates; golden operations return
recorded shapes (parsed comparison, §17); pagination at default/maximum/
absent; deprecations have reasons and existing replacements. Adversarial:
depth+1, aliased complexity bomb, `first` over ceiling, oversized document;
wrong-typed variable, null into non-null, unknown field; failing non-null
nulling exactly its parent chain; foreign-tenant id indistinguishable from
nonexistent; unauthenticated subscription, slow consumer; fragment cycle,
unused variable, duplicate persisted name. Full lists and Arch commands
(§27), anti-patterns (§30), sources (§36): `TOOLCHAIN_AND_TESTING.md`.

## 29. Review Checklist

- [ ] Surface/specification edition declared; draft features named or absent.
- [ ] Schema reviewed as contract; generated SDL regenerated, not edited.
- [ ] Every public type/field described; nullability argued per field.
- [ ] Lists paginated, default documented, ceiling enforced (§5).
- [ ] Depth/complexity/byte/time limits named and enforced server-side.
- [ ] No string-built documents; variables for values; inputs as objects.
- [ ] Stable `extensions.code`; mutation payloads model domain failure.
- [ ] Mutation atomicity/idempotency in descriptions (§11).
- [ ] Removals preceded by `@deprecated` + breaking-change check (§14).
- [ ] Introspection/persisted-operation policy stated (§18).
- [ ] `ID` identifiers; money in minor units/decimal scalar; units in names (§9).
- [ ] SDL formatted by the one formatter (§23).
- [ ] Validation and adversarial tests present and green (§28).

**Final rule:** a reviewer can identify the schema's limits, invariants,
state transitions, resource owners, failure behavior, and external
capabilities without reverse-engineering hidden conventions.

## Detail Files

- `references/REFERENCE_MODULE.md` — §31 worked example: device-registry
  schema (bounded cursor pagination, deliberate nullability, mutation
  failure as data, deprecated field mid-lifecycle), design notes, validated
  operation. Open when a concrete model is wanted.
- `references/OPERATIONS_AND_COMPOSITION.md` — §§19–21, 25, 32–35:
  filesystem safety, tooling gates, concurrency/subscriptions, dependency
  pinning, GraphQL in documentation, persisted operations/client generation,
  federation, repo layout. Open for production operation, codegen, gateway,
  layout work.
- `references/TOOLCHAIN_AND_TESTING.md` — §§27, 28, 30, 36: Arch commands,
  full test lists, anti-pattern table, sources (reviewed 2026-10-17). Open
  for toolchain setup, tests, provenance.
