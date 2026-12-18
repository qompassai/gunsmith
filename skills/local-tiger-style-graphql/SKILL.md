---
name: local-tiger-style-graphql
description: >
  Write or review GraphQL schemas and operations in the Owner's Tiger Style:
  safety-first standard treating the schema as the contract (GraphQL
  specification, October 2021) with schema-first discipline, bounded
  execution, and deliberate nullability. Use when writing, regenerating,
  reviewing, or debugging GraphQL SDL, executable documents (queries,
  mutations, subscriptions), persisted operations, or client-generated types.
  Toolchain pairing: graphql-lsp (graphql-language-service-server) for LSP
  with .graphqlrc schema association, prettier for formatting; no DAP - a
  schema language has no debugger. Covers non-null-by-meaning nullability,
  bounded pagination with enforced page-size ceilings, depth and complexity
  limits at the server, input objects over argument sprawl, deprecation over
  deletion, error payloads as data, introspection policy, and half-adversarial
  test splits. Trigger keywords: SDL, schema, resolver, nullability,
  pagination, persisted query, introspection, federation, codegen,
  @deprecated.
license: Apache-2.0
compatibility: >
  Requires graphql-lsp (the graphql-language-service-server package, invoked as `graphql-lsp server -m stream` in Diver's lsp/graphql_ls.lua) for LSP and prettier or prettierd for formatting. Built for Neovim with the Owner's diver config (lsp/graphql_ls.lua; formatters/init.lua maps the graphql filetype to prettierd then prettier); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: graphql
    lsp: graphql
    formatter: prettier
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style GraphQL

## Purpose

Apply the Owner's Tiger Style standard to GraphQL schemas, executable
documents, and the servers and clients around them. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_GRAPHQL.md](references/TIGER_STYLE_GRAPHQL.md);
this file is the operational core. When the two disagree, the full guide
wins. GraphQL is a specification with many implementations; rules here
bind the schema and documents, which are the contract every
implementation must honour.

## Workflow

1. Declare the surface before touching a schema: public API, internal
   service mesh, or client-owned documents against someone else's
   schema. State the specification edition — October 2021 is the
   current published edition — and whether draft features (incremental
   delivery) are in play. They are opt-in, never assumed.
2. Design schema-first: types, fields, and nullability are written and
   reviewed as the contract before resolvers exist. The schema file is
   the artefact under review; generated schemas are regenerated, never
   hand-edited.
3. Assert with validation: every document in the repository is parsed
   and validated against the schema in the gate (`buildSchema` plus
   `validate` with the reference implementation, or the project's
   pinned equivalent). A document that is never validated is a comment.
4. Bound everything with named limits: page size, query depth, query
   complexity, list field sizes, request bytes, execution time. A bound
   exceeded is a rejection with a named error, never a silent truncation.
5. Review against the checklist below before calling the schema done.

## Operating Rules

- **Contracts first.** Every field answers: what it returns, when it is
  null, its maximum size or cost, what failure looks like, and who may
  call it. Descriptions (`"""..."""`) carry that contract in the schema.
- **Nullability is meaning.** A field is non-null only when the value
  is guaranteed by construction, not because nulls are inconvenient.
  Execution errors bubble through non-null positions (§8 of the guide);
  one over-promised `!` turns a leaf failure into a lost response.
- **Pagination is bounded.** List fields that can grow take cursor
  pagination arguments (`first`/`after`) with a documented default and
  a server-enforced maximum. The SDL states both in the description;
  the server rejects or clamps above the ceiling — and says which.
- **Inputs are objects.** Operations with more than a few scalar
  arguments take one input object type. Variables carry every value;
  no string interpolation into document text, ever.
- **Errors are data where the caller can act.** Mutations that can fail
  in domain ways return a payload with an errors field (or a result
  union); transport and validation failures stay in the GraphQL errors
  array with stable `extensions.code` values.
- **Deprecate, never silently delete.** Fields are removed only after a
  `@deprecated(reason:)` period and a breaking-change check against
  recorded client operations. Add fields additively; never change a
  field's type or nullability in place.
- **Names:** types `PascalCase`, fields and arguments `camelCase`, enum
  types `PascalCase` with `UPPER_SNAKE_CASE` values, directives
  `camelCase`. One naming dialect per schema; the schema is not the
  database — no table or column names leak into field names.
- **IDs are `ID`.** Entity identifiers use the `ID` scalar, opaque to
  clients. Never expose sequential database keys; never accept an `Int`
  where an `ID` is meant.
- **Security:** introspection is disabled or allow-listed in
  production; depth and complexity limits run before execution;
  persisted operations are the production default for first-party
  clients. Field-level authorization is enforced in resolvers, not by
  hiding fields from some documents.
- **Determinism:** schema files are formatted by one tool (prettier)
  and sorted by the project's schema printer where a canonical form is
  stored; enum and field order in committed SDL is deliberate, not
  incidental.

## Output Contract

GraphQL you produce for the Owner must: parse and validate against the
October 2021 specification, carry descriptions for every public type
and field, declare nullability by meaning, bound every list field and
every operation (depth, complexity, page size) with named limits,
route all values through variables, deprecate before deleting, and
pass the review checklist.

## Review Checklist

- [ ] Surface and specification edition declared; draft features named or absent.
- [ ] Schema reviewed as the contract; generated SDL regenerated, not edited.
- [ ] Every public type/field described; nullability argued per field.
- [ ] List fields paginated with documented default and enforced ceiling.
- [ ] Depth/complexity/byte/time limits named and enforced server-side.
- [ ] No string-built documents; variables for all values; inputs as objects.
- [ ] Errors carry stable `extensions.code`; mutation payloads model domain failure.
- [ ] Removals preceded by `@deprecated` and a breaking-change check.
- [ ] Introspection and persisted-operation policy stated for production.
- [ ] SDL formatted with the one configured formatter (prettier chain in Diver).
