<!-- TIGER_STYLE_TOML.md — Independent language adaptation; no active scripts. -->
# Tiger Style for TOML

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0 · **Baseline:** TOML v1.0.0 (2021); v1.1.0
(2025-12-18) syntax only per §2 · **Width:** 100 columns via the
project's pinned taplo configuration · **Review threshold:** a table
the reviewer cannot hold in one screen is split · **Platform:** Arch
Linux; taplo 0.10.0 toolchain.

The "program" is document plus loader; most rules bind both sides.

## 1. The Contract and Its Lanes

With its owning schema, a document answers:

- **Keys.** Which tables and keys exist, which are required, what each
  value may be (type, range, membership). A key the schema does not
  name is rejected or explicitly ignored (§4) — never silently
  half-read.
- **Absence.** What a missing key means. TOML has no `null` (§5), so
  absence is the only "unset" the format can express.
- **Bounds.** Maximum document size, nesting, and collection sizes
  the loader accepts (§4).
- **Ownership.** Who may write the file and who wins on disagreement
  (§8).

Three lanes, declared in the header before work:

- **Hand-edited** (service configs, `taplo.toml`): comments carry
  rationale, keys grouped for the human, reviewed like code.
- **Tool-owned** (`Cargo.toml`, `pyproject.toml`): the tool's schema,
  sections, and order govern; this guide governs author keys only.
- **Generated** (emitted manifests): serializer-produced (§9), never
  hand-edited; comments are the generator's header only.

## 2. Format and Toolchain

- **Spec baseline: TOML v1.0.0.** Every document parses as v1.0.0
  unless it declares otherwise.
- **TOML v1.1.0 exists** (2025-12-18, toml.io) and adds multi-line
  inline tables, the `\e` and `\xHH` escapes, optional seconds in
  times, and newline handling in inline tables. Adoption is
  per-document and per-consumer because tool support lags: verified
  2026-10-17, **taplo 0.10.0 rejects** multi-line inline tables, `\e`
  escapes, and second-less local times. A document using v1.1.0
  syntax names the syntax and the verified consumers in a header
  comment; one that cannot name both stays on v1.0.0.
- **UTF-8, always** (spec requirement); a loader accepting mojibake
  silently is mis-decoding every string.
- Spec facts that shape style: duplicate keys are illegal, key
  definition order constrains table definition (§11), integers are
  signed 64-bit (§6).
- Toolchain: `taplo lsp stdio`, `taplo fmt -` (stdin), `taplo lint`
  (aliases `check`/`validate`); no debugger/SCIP indexer. Diver/Arch
  wiring in Detail Files.

## 3. Layout, Order, and Naming

- Header comment first (3–6 lines): what the file configures, lane,
  spec baseline, owner, gate commands, unknown-key policy.
- Root-level scalars before the first table header (they belong to
  the root table; later placement is a spec error, §11). The root
  holds global scalars only, nothing belonging to a subject.
- Tables in subject order — alphabetical by name where the owning
  tool prescribes none; tool-owned files keep the tool's order.
  Arrays of tables (`[[targets]]`) grouped contiguously so entries
  are countable by scanning headers.
- Keys alphabetical where order is free (tool-owned: tool's order),
  one per line. Order is not semantics, but authored order is the
  reading order: alphabetical minimises diffs, exposes missing keys.
- One blank line between tables; a comment block belongs to the
  table or key directly below it. Grouping is the only emphasis: a
  key needing a paragraph gets a comment, not its own table.
- `snake_case` in authored schemas; tool names (`[dev-dependencies]`)
  win in its file. Tables are nouns, keys the value's name (`port`,
  not `port_value`); plural collections, singular scalars. Units/kinds
  in names (§6): `timeout_ms`, `opens_at` vs `summary_at`. `misc_*`/
  `other_*` is an unnamed decision — rename or split. Names stable
  across environments; a prod-only key surprises staging review.
- Keys are bare (`A-Za-z0-9_-`) wherever the name allows; quoting is
  for names owned by another system (environment names, MIME types,
  dotted identifiers that are single keys). Keys beginning with `_`
  mark tool-private metadata where the lane permits, named explicitly
  in the schema.

## 4. Validation, Bounds, and Errors

TOML cannot assert; the validation chain is the assertion system,
every link able to fail the work:

1. **Syntax** — `taplo lint` (or any spec parser). In taplo 0.10.0
   `lint` validates syntax and schema rules; it does **not** check
   formatting — a style-off but valid file lints clean.
2. **Schema** — a JSON Schema associated by taplo (a `[schema]` table
   in `taplo.toml`, a `[[rule]]`-scoped schema, or a schema-store
   association) or the loader's typed decoding proves types, required
   keys, and ranges. Schema-asserted formats are only as strong as
   the validator configured to assert them — state which.
3. **Semantics** — cross-key rules ("`tls_cert` required when
   `scheme` is https"), filesystem consequences, and bounds, in the
   loader's code under that language's guide, with tests (§12).

Unknown keys: **reject** for hand-edited service configuration (a
typo'd key silently ignored is a configuration that lies); **ignore**
only where forward compatibility is a designed feature. The decision
is written in the header.

The loader bounds what the document may demand, with named constants
(restated in the schema where it can express them). Example ceilings:

| Bound | Ceiling | Why |
| --- | --- | --- |
| Document size | 1 MiB | Larger is data, wrong format |
| Tables / keys per table | 512 / 256 | Bounds parser, review |
| String length | 16 KiB | Longer prose: file the key points to |
| Array items | 1,024 | As tables |
| Inline nesting depth | 8 | Deeper is unreadable, parser-hostile |

Exceeding a bound is a **rejection with the bound named**, never a
truncation. Size-encoding values (buffer sizes, retention, replicas)
are bounded by the schema range, and the comment at the key states
that range so the editor learns the contract at the point of edit.

Three failures, each stopping the load: **parse** (line/column;
never lenient/partial — half a configuration is a wrong one);
**schema** (key path, expected and offending shapes, not any secret);
**semantic** (the rule, not just the key). No "warn and continue with
defaults": defaults are for *absent* keys; substituting one for a
present-but-invalid value makes a loud error silent behaviour. Errors
name file, key path (`server.tls.cert_path`), constraint.

## 5. Absence and Defaults

- **No `null`.** Designs needing "present but empty of meaning" use
  absence, full stop.
- **Absent means the consumer's default applies**, and the default
  lives in exactly one place (schema or loader contract), documented
  in example-file comments and the schema's `description`/`default`.
  A default duplicated into every environment file drifts into three.
- **Present-but-empty is a different statement.** `""`, `[]`, and an
  empty `[table]` are values: an empty allowlist denies everything;
  no allowlist key may mean the platform default list. The schema
  decides which a key permits; editors never blur them.
- **Commented-out keys are documentation** in example files (shape
  and default) and deleted or promoted in live files — a live file
  depending on uncommenting the right line has two sources of truth.
- Optional sections are omitted entirely when unused; an empty
  `[tls]` kept "for later" may read as "TLS enabled, no certificate".

## 6. Numbers, Units, Datetimes, Strings

- Integers are signed 64-bit (−2^63…2^63−1). Loaders on narrower
  numbers (JavaScript, some JSON bridges) lose exactness at 2^53:
  IDs that can grow are **strings**; counters exact across a JSON
  boundary stay under 2^53 or are strings. Versions are strings,
  always (`version = 1.10` parses as `1.1`).
- Underscores group long literals (`1_000_000`), between digits only.
  Hex/octal/binary (`0x`, `0o`, `0b`) only where the base is the
  meaning (bit masks, file modes); ports, counts, sizes are decimal.
  A leading sign is permitted (`+99`); leading zeros are forbidden
  except zero itself (`01` is invalid).
- Floats are IEEE 754 doubles including `inf`/`nan`, which
  configuration must not use where a schema compares (`nan != nan`
  makes validation order-dependent). Money is a string decimal or
  integer minor units; exact durations and ratios are integers in a
  named unit.
- Units ride in key names: `timeout_ms`, `budget_mib`,
  `retention_days`. A bare `timeout = 30` is a defect the schema
  cannot catch.
- Datetimes are values, not strings — a schema accepting
  `start = "2026-10-01"` has given up the type the format provides.
  Four kinds are four types: offset date-time, local date-time,
  local date, local time. They do not compare equal across kinds,
  and normalising a local time into an instant invents a time zone;
  key names and comments declare the kind.
- Strings have four forms for four jobs: basic (`"…"`, escapes) for
  text, literal (`'…'`, no escapes) for paths/regexes/Windows paths,
  and the two multi-line forms for prose — where first-newline trim
  and line-ending-backslash are spec behaviour to use deliberately.

## 7. Tables, Arrays, Dotted Keys, Scope

- Standard tables are the default shape (`[server.tls]`); nesting
  beyond three levels is a data model asking for its own file.
- Inline tables are small, closed leaf records (`point = { x = 1,
  y = 2 }`): in v1.0.0 one line, fully self-contained, nothing added
  later (§11). A record that might grow gets a standard table. Key
  order inside follows the schema's field order.
- Arrays are homogeneous by policy though v1.0.0 permits mixed
  types; the schema states the element type. Repetition is
  `[[array-of-tables]]` — countable, diff-friendly, commentable per
  element — never nested inline tables three brackets deep.
  Primitive arrays past ~8 elements or 100 columns expand one element
  per line with a trailing comma (§10), so adding one is a one-line
  diff.
- Dotted keys sparingly (`physical.color = "x"`): ≤1 dot, ≤3 keys per
  group, never with a later header for the same table, never a whole
  headerless document. They reach *down* only — no parent, import, or
  interpolation. A value needed twice is written twice (comment naming
  the twin) or loader-derived; needing variables outgrows TOML.
- A table's scope runs from its header to the next header of equal or
  higher level; indentation is not scope (§10), so headers must stay
  findable. Defining `[a.b.c]` implies `a` and `a.b`; define parents
  before children in authored files and the redefinition edge (§11)
  never appears.
- Renaming or deleting a key is a breaking change: ship a loader
  accepting the old key for one release (and warning) or a migration
  note in the header. TOML has no alias mechanism to hide behind.

## 8. Ownership, Mutation, Concurrency

- Owner class in every header — human, tool, or generator.
  Tool-owned files change via the tool's verb (`cargo add`, not
  hand-editing its dependency table), by hand in author sections
  only. Schema/loader versioned; a document needing newer says so
  (`#:schema`, or a defined `version` key).
- One owner mutates a file, by whole-file atomic replacement (§9).
  Comments and formatting are state: a tool round-tripping a
  hand-edited file through a bare parser destroys both, so tools
  editing human files use a comment-preserving library (taplo's DOM,
  `toml_edit`) or decline. Generated files are regenerated, never
  patched — a human edit there dies silently at next generation.
- Environment differences live in separate files or a documented
  loader overlay, never one file edited back and forth (how
  production values reach the staging commit).
- One writer at a time, enforced by process and repository workflow
  (review and merge is this lane's lock), not hope. Readers never see
  torn state because writers replace atomically; a loader that
  stats-then-reads across a replacement re-reads and re-validates
  rather than merging two versions. A second process "also
  generating" the same path is a deployment bug, not a race to win.

## 9. Determinism, Performance, Filesystem, Processes

- Hand-edited: `taplo fmt --check` makes committed bytes canonical.
  Generated: serializer, schema key order, LF, one trailing newline,
  byte-identical everywhere — no map order, locale, or timestamps
  except data values. Round-trip: parse(emit(model)) = model;
  emit(parse(file)) is a fixed point. Comments don't survive
  generation; explain in the generator's header. Never concatenate
  unescaped values into TOML.
- Parsing ∝ size (≤1 MiB): whole-document DOM preferred (order and
  positions for errors); bulk TOML-shaped data is not configuration —
  bound/stream it or use a data format. Parse once at start-up or
  explicit reload, never per request/packet/frame (every edit would
  be a live unvalidated deploy). Reload validates fully, swaps
  atomically; failure keeps the previous document and reports (§4).
- Atomic replacement: temp file in the destination directory, fsync
  where platform guidance requires, rename over the target. A TOML
  file is never a lock, pidfile, queue, or database. Symlinked
  configuration is read through deliberately: the loader documents
  whether it follows symlinks for the file and included paths,
  because a symlink swap is a deployment mechanism in some setups and
  an attack in others.
- Gates, exit-checked: `taplo fmt --check <file>`, `taplo lint
  <file>`, `taplo get <pattern> -f <file>` (pattern argument, file
  option). Bare `taplo fmt` **rewrites**; pipelines use stdin
  (`taplo fmt - --stdin-filepath …`) and own the write. Extracted
  values are single argv elements, never interpolated into command
  strings. Never parse TOML with regex/split/`grep`/`awk`.

## 10. Security, Formatting, Comments, Dependencies

- A TOML file is untrusted input until the §4 chain passes: bounded
  size before parse, a maintained parser, schema validation before
  any value drives behaviour. Parser differentials (two parsers
  disagreeing on one file) are a real vulnerability class; the
  strictest parser in a chain validates at the boundary.
- No interpolation exists in TOML — a security property. Tools
  layering environment expansion or templating over it reintroduce
  injection through the config file; expanded values are
  code-adjacent and reviewed as such.
- Real secrets never sit in committed TOML; the file names the
  secret's *source* (environment variable, secret-store path) and
  the loader resolves it. Examples use `example.invalid` and TEST-NET
  addresses. Secret-reference config is world-readable normally;
  config with resolved secrets (which should not exist) is `0600`,
  owned by the service user. Path values are capabilities
  (`cert_path`, `plugin_path`): schemas constrain them to a known
  root where deployment allows, and review treats a changed path key
  like a changed dependency.
- Formatting is taplo's job only, pinned in `taplo.toml` (or
  `.taplo.toml`) at the repository root so CLI, LSP, and Diver's
  formatter apply identical rules:

```toml
[formatting]
array_auto_collapse = true
array_auto_expand = true
array_trailing_comma = true
column_width = 100
indent_string = "  "
reorder_arrays = false
reorder_keys = false
```

  The table is `[formatting]`, not `[formatter]` — the latter is an
  unknown field and taplo rejects the config. Expand and collapse
  both on makes formatting a fixed point. `reorder_keys = false`
  and `reorder_arrays = false` are policy (order is authored, §3); a
  project wanting machine ordering sets them `true` deliberately and
  says so in a comment. `indent_entries`, `align_entries` stay
  `false` (the header is the scope; aligned `=` makes one long key
  reformat a table's diff); `compact_entries = false` — one space
  around `=`. Gate: `taplo fmt --check` (`--diff` while fixing); a
  file the formatter would change is not committed.
- A comment answers **why this value**: the constraint, the incident
  or measurement that chose it, the consumer that reads it. One
  restating the key (`# port` above `port = 443`) is deleted.
  Comments sit above what they explain; trailing comments are for
  one-line units (`= 30 # seconds`), aligned by taplo
  (`align_comments`, default true). Schema `description` fields and
  file comments serve two audiences — write both.
- Parser is a versioned dependency: name and pin it and its baseline;
  moving it is a tested change, not a routine bump. Taplo pinned
  (0.10.0 reference); upgrades validated over the whole TOML corpus
  (`fmt --check` + `lint`) — formatting drifts between versions.
  Schema dependencies fetched/cached/pinned where allowed, version
  recorded at the association, so upstream changes can't silently
  re-mean a committed file. `Cargo.toml` `[dependencies]` are Rust's
  (Rust guide); this guide governs file shape.

## 11. Format Traps

- **Redefinition is illegal three ways**: a key defined twice; a
  table header repeated (`[a]` … `[a]`); a table created by dotted
  keys opened by a header later (`a.b = 1` then `[a]`). All parse
  errors — structure files §3's way and they become free assertions.
- **Inline tables are closed** in v1.0.0: nothing added after
  definition, dotted keys inside belong to it alone.
- **Bare keys are ASCII** letters, digits, `_`, `-`; anything more is
  quoted, and a schema full of quoted keys models something TOML is
  bad at.
- Stringly-typed values (`port = "443"`, `enabled = "true"`) let
  loader coercion do the schema's job silently. Types are the
  contract; the loader must not rescue a string by parsing it.

## 12. Testing, Checklist, Anti-Patterns

Half validation, half adversarial: gates over every `.toml`;
loader contract (boundaries accepted, bound+1 rejected naming the
bound; absence vs `""`/`[]`/empty table separate); adversarial corpus
asserted *rejected*; generated round-trips. Detail Files has levels.

Review checklist:

- [ ] Lane, spec baseline, owner, unknown-key policy in the header.
- [ ] Owning schema identified; loader bounds named; schema ranges
      stated at the keys they bound.
- [ ] Absence is omission; no commented-out keys carrying meaning.
- [ ] Every key and table defined exactly once, tables by header.
- [ ] Integers in range, decimal where meant; money not a float;
      datetime kinds deliberate and named.
- [ ] Arrays homogeneous; repetition as arrays of tables.
- [ ] No secrets in the file; paths reviewed as capabilities.
- [ ] `taplo fmt --check` (pinned config) and `taplo lint` pass.

Anti-patterns: stringly-typed values; dotted-key documents; the
commented-out config block in a live file; deep inline nesting
(`{ a = { b = { c = … } } }`); copy-per-environment files drifted
apart; parsing TOML with regex/split; a `version` float; treating
`taplo lint` as a style gate.

**Final rule:** a reviewer should be able to state, from the file and
its schema alone, every key's type, range, default-on-absence, and
owner — and `taplo fmt --check` plus `taplo lint` should have
nothing left to say.

## Detail Files

- `references/REFERENCE_AND_LAYOUT.md` — worked `beacon.toml` +
  `taplo.toml`, extraction contract, repo layout, sources [T1]–[T5].
  Open with `muse.read` when writing a file from scratch or
  checking provenance.
- `references/TOOLCHAIN_AND_TESTING.md` — pairing table, verified
  Arch/Diver wiring (2026-10-17), three-level testing. Open with
  `muse.read` when setting up taplo or writing loader tests.
