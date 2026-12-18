# Toolchain, Testing, Anti-Patterns, Sources — Tiger Style for GraphQL

Detail file for `TIGER_STYLE_GRAPHQL.md` (§§27, 28, 30, 36). Open for the
Arch Linux development commands, the full validation/adversarial test
lists, the anti-pattern table, and the source list.

## 27. Arch Linux Development

The Owner's workstation is Arch Linux; the development loop is:

```sh
# The language server Diver launches for the graphql filetype
# (lsp/graphql_ls.lua): provided by the npm package
# graphql-language-service-server. Confirm what is installed before
# relying on it:
pacman -Q nodejs npm        # node 22 LTS line at time of writing
npm ls -g graphql-language-service-server prettier

# Formatting gate (the same prettier Diver runs, §23):
prettier --check 'schema/**/*.graphql' 'operations/**/*.graphql'

# Parse + validate gate with the reference implementation, run from
# the project so the project's pinned graphql package is used:
node scripts/validate-documents.mjs   # buildSchema + validate, exit != 0 on failure
```

Rules: the project pins its GraphQL implementation in its own manifest
(`package.json` or the host-language equivalent) — the globally
installed packages are editor tooling, never the project's gate. Node
version follows the implementation's requirement (GraphQL.js v17
documents Node 22 or newer for its own development tooling; the
project records the version it runs). [G2]

---

## 28. Testing

Split evenly between validation and adversarial cases.

Validation (must pass):
- The schema parses and builds (`buildSchema` succeeds, no duplicate
  definitions, all referenced types exist).
- Every committed document validates against the schema.
- Golden operations: the recorded production operations return their
  recorded shapes against fixture data (field presence and nullability,
  parsed comparison per §17).
- Pagination: `first` at the default, at the maximum, absent.
- Deprecation surface: every `@deprecated` has a reason and a
  replacement that exists.

Adversarial (must be rejected or handled as specified):
- A document one level deeper than the depth bound; a complexity bomb
  (aliased fan-out); `first` above the ceiling; a 65 KiB document.
- A variable of the wrong type; a null fed to a non-null argument; an
  unknown field one edit away from a real one (suggestion behaviour is
  what production expects, §18).
- A non-null field whose resolver fails: the response nulls exactly
  the specified parent chain and nothing else.
- An operation naming another tenant's entity id: `NOT_FOUND` shape,
  indistinguishable from a nonexistent id (§18).
- A subscription from an unauthenticated connection; a slow consumer
  hitting the §15 buffer policy.
- A fragment cycle; an unused variable; a duplicate operation name in
  the persisted registry.

Tests run the real validator and, for execution cases, the real
server against fixture data — a hand-rolled parser in tests proves
nothing about the production pipeline.

---

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `field: String!` "because it is always set" | Non-null only where construction guarantees it (§8). |
| `users: [User]` with no arguments | Cursor pagination with a stated ceiling (§5). |
| `first: Int` accepted at any value | Documented maximum, enforced in the resolver (§5). |
| Building documents with string templates | Reviewed documents + variables (§6, §18). |
| Deleting a field in a "cleanup" release | `@deprecated` lifecycle with telemetry (§14). |
| `save(input: JSON)` generic mutation | Named verb mutations with typed inputs (§11). |
| Errors as sentinel field values | GraphQL errors with codes, or payload errors (§7). |
| Exposing table-shaped types | Domain types owned by the API design (§10). |
| Catch-all `JSON`/`Any` scalar | A typed shape, or a bounded, validated scalar (§10). |
| Relying on query-field side effects | Writes only under mutation roots (§6). |
| Introspection on, unexamined, in production | A recorded decision: off, restricted, or public (§18). |

---

## 36. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching your
pinned version):

- **[G1]** [GraphQL specification, October 2021 edition](https://spec.graphql.org/October2021/) — the normative target of this guide: validation rules, execution and null propagation, the type system, and the specified directives.
- **[G2]** [Introducing GraphQL.js v17](https://graphql.org/blog/2026-06-15-introducing-graphql-js-v17/) — the reference implementation's current major release; incremental delivery and oneof remain opt-in/experimental there.
- **[G3]** [GraphQL best practices: pagination](https://graphql.org/learn/pagination/) — the cursor-connection conventions §5 and §10 adopt.
- **[G4]** [GraphQL Language Service](https://github.com/graphql/graphiql/tree/main/packages/graphql-language-service-server) — the server Diver's `lsp/graphql_ls.lua` launches as `graphql-lsp server -m stream`.
- **[G5]** [Prettier: GraphQL options](https://prettier.io/docs/options) — the formatter in Diver's graphql chain (prettierd, then prettier).

The numeric limits in §5, the naming dialect in §22, and the reference
schema's shape are this guide's policy choices, not claims that the
specification mandates them. Toolchain validation scope is recorded in
the Lang-25 program report.
