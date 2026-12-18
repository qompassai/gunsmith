# Tiger Style JSON — Operations Detail

Detail for [TIGER_STYLE_JSON.md](TIGER_STYLE_JSON.md): mutation, lifetime,
memory, performance, files, shells, concurrency, documentation, and
dependencies. The main guide's contract, bounds, absence, number, canonical,
and security rules govern everything here.

## State and Mutation

JSON documents are values; systems mutate files and records.

- **Transform, don't patch in place.** A pipeline stage produces a new
  document; mutating the parsed input smears provenance — after three
  in-place edits, nobody can say which stage introduced a field.
- **Partial updates use named mechanisms or none.** If a contract supports
  partial update, it says which: JSON Merge Patch (RFC 7386 — where `null`
  means *delete*, which collides head-on with the main guide's absence rules
  if the base contract uses null as a value) or JSON Patch (RFC 6902 —
  explicit operation list, addressable via JSON Pointer, RFC 6901). A
  hand-rolled "send the fields you want changed" convention inherits Merge
  Patch's null problem without its specification.
- **Whole-document replacement is the default.** It is the only update whose
  result can be validated end-to-end against the schema before commit.

## Schema and Document Lifetime

- **Schemas are versioned contracts.** A breaking change (a field removed, a
  type narrowed, a new required field) is a new schema version with a new
  identity; a compatible change (an optional field added) is recorded in the
  schema's own history. Consumers pin the version they validate against.
- **`$id` is stable.** A schema's identifier is its contract address; moving
  or renaming it silently re-points every consumer. Treat `$id` changes like
  API endpoint changes.
- **Deprecation is a process, not an edit:** announce in the schema
  (`"deprecated": true` on the field, a `$comment` explaining the
  replacement), keep validating the old shape for the announced window, then
  remove it in the next major version.
- **Documents outlive producers.** A stored artifact must remain readable
  after the tool that wrote it is gone: strict grammar, canonical form,
  schema in the repository. A document readable only by one program's
  current build is that program's memory, not a record.

## Memory and Allocation

Bounds, parsed-cost sizing, and the `--slurp` ban are in the main guide (§5).
What remains:

- jq processes NDJSON and concatenated inputs value-by-value by default;
  `jq --stream` exposes one large document as path/value events.
- **Validation memory counts too.** A compiled schema is cheap to reuse and
  expensive to rebuild per document; compile once per process.

## Performance

- **Parse once.** A pipeline that re-parses the same bytes at every stage
  pays the format's main cost repeatedly for no information. Parse to a
  value, validate the value, pass the value.
- **Compile schemas once**, cache validators per schema version, and say
  which validator the numbers came from when reporting validation cost —
  validators differ by orders of magnitude on the same schema.
- **Prefer structural filters over string surgery.** Extracting a field with
  `sed` from JSON text is a parser reimplemented badly; jq's streaming mode
  exists precisely for the cases where a full parse is too expensive.
- **Measure with adversarial sizes,** not the happy fixture: the document at
  the contract's maximum depth, keys, and bytes is the performance case that
  matters.

## Filesystem Safety

- **Replace atomically.** Write the new document to a temporary file in the
  destination directory, flush/close, then rename over the old one. A crash
  mid-write leaves the old document or the new one — never a truncated
  hybrid that the next reader parses as "almost JSON".
- **Validate before the rename,** not after: the bytes being renamed into
  place have already passed parse + schema, so the file at the contract
  path is valid at every instant a reader can observe it.
- **Permissions are part of the contract for config JSON.** Files that carry
  credentials or authority are created with restrictive modes (`0600`) and
  are never world-readable by default-then-chmod-later.
- **Lockfiles and manifests are artifacts,** formatted canonically and
  written by their owning tool only. Hand-editing a generated JSON artifact
  invites the next regeneration to silently discard the edit — or worse, to
  keep it and desynchronize the lock from reality.

## Processes and Shells

- jq is invoked with an **explicit argv**: filter file (`-f`), input files
  named, data via `--arg`/`--argjson`. A jq command assembled by string
  concatenation in a shell script is two nested injection problems wearing a
  trench coat.
- **Check the exit status.** `jq ... || true` in a build script deletes the
  gate while keeping its appearance.
- **Bound the input side:** a gate that runs jq over a file a previous step
  downloaded checks the file's size first, and a filter reading stdin in a
  pipeline has a producer whose output is bounded — or a `head`-style byte
  limit with the truncation treated as failure, not success.
- **Output honesty:** `jq -r` produces *text*, not JSON. Piping raw output
  into a file named `.json`, or into another parser, is a category error the
  file extension will not forgive. If the consumer wants text, name the
  artifact text.

## Concurrency: Shared Files and Appends

JSON whole-file replacement does not compose under concurrency; two writers
with read-modify-write lose one update silently. The options, in order of
preference:

1. **One writer.** A single process owns each contract file; others send it
   requests. Most "concurrent JSON" problems end here.
2. **Append-only NDJSON** for record streams: appends of complete lines are
   the one concurrent write JSON tolerates well, with one writer per stream
   position discipline (single appender, or O_APPEND with line-sized writes
   and a stated platform assumption).
3. **Lock + replace** for the rest: an advisory lock around
   read-validate-modify-replace, with the modification re-validated before
   commit. If the data model genuinely needs multi-writer transactional
   updates, the answer is a database, not a braver JSON file.

## Comments and Documentation

Strict JSON has no comments; that is a property to plan around, not to route
around by smuggling a dialect into a strict lane.

- **The schema carries the documentation:** `title`, `description`, and
  `$comment` on every contract field that a reader could misread —
  especially absence policy, units, and deprecation.
- **Contracts get a prose companion** when the schema cannot say it: why the
  document exists, who produces and consumes it, the lane, the bounds, and
  the canonical form, recorded beside the schema.
- **Pseudo-comment keys** (`"_comment": "..."` inside data documents) are
  forbidden in contract objects: they consume the closed-object discipline
  to store prose in a place validators and diffs treat as data. The one
  legitimate home for comment-like content is inside the schema itself.
- Hand-edited configuration that needs comments belongs to the config lane
  and its named dialect — decided openly, per project.

**JSON in documentation:** examples in prose are code. An example that does
not parse, or does not validate against the schema it illustrates, teaches a
contract that does not exist. Extract fenced JSON examples in documentation
tests and run them through the same gates as test fixtures. Where an example
must be abbreviated, abbreviate with an ellipsis in prose *around* the block
— never inside the JSON, where it silently teaches invalid syntax.

## Dependencies

- **Pin the toolchain:** jq version, validator name and version, and the
  schema dialect are recorded in the project and enforced in CI. A validator
  upgrade is a contract event: keyword semantics and error output change
  between versions, and the gate's behavior is part of the contract's
  meaning.
- **Schemas are dependencies.** A `$ref` to a remote schema imports someone
  else's release cadence into your build; vendor shared schemas into the
  repository or pin them by immutable identifier, and resolve references
  offline in CI. A build that fetches its contract at gate time has an
  availability and integrity dependency it did not declare.
- **The schema catalog is reviewed like a lockfile:** associations between
  file patterns and schemas are committed configuration, so "which schema
  governs this file" is never decided by an editor's default or a network
  lookup at open time.

## Suggested Repository Layout

```text
project/
  schemas/
    build-receipt.schema.json      # one file per contract, $id inside
  filters/
    receipt-gate.jq                # production jq filters, tested
  fixtures/
    valid/                         # validation half of the test split
    invalid/                       # adversarial corpus
  data/
    *.ndjson                       # record streams, one contract per stream
  *.json                           # canonical artifacts, jq -S form
```

Keep generated artifacts, credentials, and scratch outputs out of version
control; record tool versions in CI logs with values redacted.
