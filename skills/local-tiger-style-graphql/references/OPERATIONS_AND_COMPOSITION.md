# Files, Tooling, Persisted Operations, Federation — Tiger Style for GraphQL

Detail file for `TIGER_STYLE_GRAPHQL.md` (§§19–21, 25, 32–35). Open for
filesystem and process/tooling discipline, concurrency/subscriptions,
dependency pinning, GraphQL in documentation, persisted operations and
client generation, federation/composition, and the repository layout.

## 19. Filesystem Safety

GraphQL artefacts are small text files; the filesystem rules are the
family rules applied narrowly:

- Schema and document files are committed source. Generated files
  (printed schemas, introspection dumps, codegen output) are written
  by their tool, atomically (write-temp-then-rename) where a reader
  (dev server, watcher) might observe them mid-write, and are either
  committed deliberately or git-ignored — never accidentally both.
- A `.graphqlrc` (or `graphql.config.*`) file names schema and document
  paths; those paths are relative to the project root, contain no
  `..` escapes outside the repository, and are reviewed like code —
  the config decides what the LSP and codegen read.
- Persisted-operation registries are files with the same discipline:
  append-only in production pipelines, hash-keyed, and never edited by
  hand to "fix" a hash.

---

## 20. Processes and Tooling

- The gates are commands with exit codes: parse (`buildSchema` over
  the SDL), validate (every committed document against the schema),
  breaking-change diff, format check (§23). Each is runnable locally
  with the project's pinned tool versions; a gate that exists only in
  CI does not exist.
- Code generation is a build step with pinned inputs (schema hash +
  generator version); generated output is never a hand-edit surface.
- Dev servers and schema registries are processes with owners: a
  schema-reload watcher that fails must fail loudly, not keep serving
  the last good schema while reporting success.
- Tool versions are pinned in the project's manifest (the GraphQL
  implementation, the formatter, the codegen) — "latest" is not a
  version, and two tools disagreeing about the specification edition
  (§2) is a defect to fix, not a quirk to tolerate.

---

## 21. Concurrency and Subscriptions

- Queries execute fields concurrently in most implementations; resolvers
  must be safe under concurrent invocation and must not rely on field
  execution order (§6) or on shared mutable state without synchronization
  in the host language.
- Mutations execute root fields serially (§6); below the root, a resolver's
  internal concurrency is the host code's own contract.
- Subscriptions have two phases (per the specification): creating the source
  stream, then executing the selection set per event. Rules: the stream is
  created only after authentication and argument validation; every event
  payload is re-authorized (§18); the per-subscriber buffer and
  slow-consumer policy of §15 apply; a client disconnect tears down the
  source stream (no orphaned producers); subscription fields name their
  event semantics in the description (at-most-once vs at-least-once,
  ordering, what a reconnecting client misses).
- Long operations (exports, bulk jobs) are modelled as a mutation that
  starts a job and returns its id, plus a query field for status — not as a
  subscription held open for minutes or a mutation that blocks until the
  work finishes.

## 25. Dependencies

- The GraphQL implementation is a pinned dependency (GraphQL.js v17,
  or the host ecosystem's maintained equivalent — graphql-ruby,
  gqlgen, async-graphql, Strawberry, and peers). The pin records the
  specification edition the implementation targets (§2).
- Schema tooling (registry, gateway, codegen, linters) is pinned like
  any build tool; a gateway that composes subgraphs is a dependency
  with its own version and rollback story (§34).
- Client codegen output is a function of schema + generator version;
  upgrading the generator is a reviewed change with regenerated
  output diffed in review.
- A dependency that reaches into unspecified behaviour (validation
  rule quirks, printer ordering) is a liability recorded where relied
  upon; the guide's preference is always for specification-defined
  behaviour.
- Custom scalars from third-party packages declare the same contract
  as home-grown ones (§10): serialisation, range, validation. A scalar
  whose contract cannot be stated is not adopted.

---

## 32. GraphQL in Documentation

Use GraphQL documents in prose only when they are real: an example in a
README, an article, or an API guide is extracted from (or checked
against) the repository's validated documents, so it cannot drift from
the schema it teaches. Mark the fence language as `graphql`. An example
that shows a pattern this guide forbids (an unbounded list field, a
string-built document) is labelled as an anti-example in the prose, or
rewritten — documentation quietly teaching the anti-pattern is how the
anti-pattern spreads. Schema excerpts in prose are excerpts: say what
was elided.

## 33. Persisted Operations and Client Generation

- Persisted operations invert the flow: the client registers documents
  (by hash) at build or deploy time; at runtime it sends the hash, and
  the server executes only registered documents. Adopt for first-party
  clients in production (§18); the registry is built from the same
  validated documents the tests use (§28), never from captured traffic
  alone.
- Operation names (§12) are the registry's human key; hashes are its
  machine key. Both are recorded; a hash collision or an unregistered
  hash in production traffic is an incident, not a fallback trigger —
  the server does not "fall back" to executing arbitrary documents
  unless the API's recorded policy says it does (a public API may
  accept arbitrary documents from authenticated developers; that is a
  different surface from §13 and is declared as such).
- Client code generation (typed operation results, fragment types)
  runs from the pinned schema (§20, §25). Generated types are only as
  honest as the schema's nullability — codegen does not fix a schema
  that over-promises `!` (§8); it amplifies it into client crashes.

## 34. Federation and Schema Composition

Composition (Apollo Federation, or any gateway stitching subgraphs) is
an ecosystem layer **on top of** the specification, not part of the
October 2021 edition. If a project composes:

- The composition tool and its federation version are pinned (§25),
  and the composed supergraph is a built artefact, validated and
  diffed in the gate like any schema (§14).
- Every Tiger rule applies per subgraph *and* to the supergraph: the
  supergraph's nullability, bounds, and naming are reviewed as the
  public contract, because that is what clients see.
- Entity keys (`@key` in federation) are the subgraph's `ID` discipline
  (§9) under another name: opaque, stable, never a raw database key
  shared across service boundaries without a recorded decision.
- A field's owner is exactly one subgraph; "both services return it
  and the gateway merges" is a defect with extra steps.

Projects that do not compose ignore this section entirely; nothing in
the main guide depends on a gateway existing.

## 35. Suggested Repository Layout

```text
api/
  schema/
    schema.graphql          # the contract (§3); schema/ splits by domain when large
  operations/
    device-console/
      GetDevicePage.graphql # validated executable documents (§13)
      RenameDevice.graphql
  scripts/
    validate-documents.mjs  # parse + validate gate (§20, §27)
  .graphqlrc.yml            # schema/documents pointers for LSP and codegen (§19)
  package.json              # pinned implementation + tooling (§25)
```
