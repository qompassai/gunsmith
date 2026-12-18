<!-- TIGER_STYLE_RON.md — Independent language adaptation; no active scripts. -->
# Tiger Style for RON

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** Rust `ron` crate 0.12, serde-derived types
**Line-width review target:** 100 columns, subject to the canonical emitter
**Function review threshold:** 70 lines (loader code)
**Platform:** Arch Linux; portable documents, explicit Rust loader

Independent adaptation of TigerBeetle's Tiger Style and **Tiger
Style for Lua v1.0** — not official. Hierarchy: (1) correctness,
invariants, bounds, authority; (2) predictable resource use,
measured costs; (3) readability, review, testing. Plain Markdown,
no required assets or scripts.

Implementation is split in two: the text a human reviews and the
Rust type giving it meaning. The document reveals permitted values,
failure outcomes, maximum sizes, defaults, and extension flags; the
loader reveals what it validates, bounds, and errors on.

**MUST** is a safety requirement; **SHOULD** a default changeable
with a documented reason. The 70-line/100-column targets apply to
loader code; document lines follow the canonical emitter.

At each load, record: **input bytes → size bound → parse → type
validation → domain validation → commit**. A failed load leaves the
previous configuration in force for any long-lived consumer.

**Final rule:** a reviewer can identify a document's target type,
bounds, extension flags, defaults, and failure behavior — and a
loader's validation, ownership, and commit rule — without
reverse-engineering either one.

## Language and Toolchain

RON is a data serialization format supporting all of Serde's data
model: structs, enums, tuples, arrays, generic maps, ranges, and
primitives. It looks like Rust syntax because it was made for Rust
programs — game and engine configuration is its home territory — but a
document is not Rust code and must never be treated as executable.
The grammar is defined by the `ron` crate's documentation and formal
grammar; there is no separate standards body. Pin the crate version
(`ron = "0.12"` at this guide's writing) and re-check the syntax
surface on upgrade: 0.12 covers numbers (`42`, `3.14`, `0xFF`,
`0b0110`), strings with escapes and raw strings (`r#"..."#`), byte
strings (`b"..."`), booleans, chars, optionals (`Some`/`None`),
tuples, lists, structs with named fields, maps, and ranges (`3..5`,
`..=13`). [R1] Versioned behavior — which extensions exist, the
default recursion limit (`Some(128)`), error text — is named wherever
it matters. [R2]

- **LSP:** ron-lsp (Diver: `lsp/ron_ls.lua`, `cmd = { 'ron-lsp' }`,
  root markers `Cargo.toml`, `.git`; `cargo install ron-lsp`).
- **Formatting:** none catalogued in Diver for RON; canonical form
  is the crate emitter, `ron::ser::PrettyConfig` pinned. Never
  hand-format into a shape the emitter would not produce.
- **DAP:** not applicable (data format; debug the loader).
  **SCIP:** not configured in Diver for RON.

A missing tool is a missing gate: validation is a pinned-loader
parse (Testing), never eyeballing.

## File Layout and the Document Contract

One document, one root value, one target type. The root value's struct
name, when written, names the Rust type it loads into. Header
information goes at the top as ordinary fields (`schema_version`
first), not a comment convention the loader cannot check. Loader code
lives with the type it loads: a `config.rs` beside the `config.ron`
it owns, validation in the same module, no global "formats" package
loading every document through one untyped door.

Per document, declare in one place (README table or doc comment on
the type): target type, extension flags, byte/depth bounds, owner.
Tool-generated documents are marked generated in a leading comment
and never hand-edited.

In documents, prefer the explicit construct where a human reviews:
named struct fields over positional tuples beyond two elements,
explicit `Some(...)` over `implicit_some`, explicit enum variant
names over bare values whose meaning lives in another file.

## Assertions: the Type Is the Schema

Field presence, value types, enum variants, and integer ranges are
checked by deserialization itself. `#[serde(deny_unknown_fields)]`
MUST be present on structs at trust boundaries, so an unknown field
is a parse error with a position, not silently ignored data. [R2]

Domain rules the type cannot express (a count that must be positive,
an endpoint that must name a known entry) are post-parse validation
returning the loader's own error type with the field named.
`assert!` is for loader invariants only — a parsed document is
external input and its rejection must be a `Result`, never a panic.
A loader crashable by a text file has failed its contract.

State postconditions per document: after a successful load, which
values the consumer may rely on (ranges checked, cross-field rules
enforced), so call sites neither re-validate defensively nor assume
checks that never ran.

Loader APIs are small and total: `load(path) -> Result<Config,
LoadError>`. Separate reading, parsing, validation — `&str`
functions are the testable core, path functions thin wrappers. Build
`ron::Options`/`PrettyConfig` in one place (`fn ron_options()`),
never ad hoc: flags are part of the contract. Flow: read (bounded)
→ parse → validate → commit, one early return per failure class, no
partial commits, parse never interleaved with live-state mutation;
early returns, no clever combinator chains at trust boundaries
(Rust guide).

## Bound Everything

Bound the document and each shape inside it separately; a count bound
alone is not a resource budget.

| Resource | Example policy | Exhaustion behavior |
| --- | --- | --- |
| Document bytes | 1 MiB before parsing | Reject before the parser runs. |
| Nesting depth | recursion limit 128 or lower | `ExceededRecursionLimit` parse error. |
| Map entries | 4,096 | Domain validation error. |
| List items | 1,024 | Domain validation error. |
| String length | 64 KiB per string | Domain validation error. |
| Distinct documents loaded at startup | reviewed count | Refuse new unregistered loaders. |

Examples, not universal defaults — derive limits from workload and
deployment budgets. The byte bound MUST be enforced before parsing
(`metadata.len()` or a counted read): a hostile or corrupt 2 GiB
document fails at the byte gate, not inside `from_str`.

Set the recursion limit explicitly with
`Options::with_recursion_limit`. Default `Some(128)`; lowering it
for shallow documents is encouraged, disabling it (`None`) is
forbidden — infinite recursion in a parser is a stack overflow with
extra steps. The escape hatch for genuinely deep data is wrapping
the parser with `serde_stacker`, a deliberate reviewed decision. [R2]

No parse retries — a failing document fails every time. Retries
belong to the *source* fetch, under its own deadline/attempt bounds.

## Error Handling

Two families, never merged:

- **Parse errors** — `ron::Error` / `ron::de::SpannedError`, carrying
  a `Position` (line, column). Surface them with position and the
  crate's message intact; collapsing to "invalid config" destroys
  the only useful information the format provides. [R2]
- **Domain errors** — the loader's own type. Name field and rule
  ("limits.item_count_max must be >= 1"); never dump the whole
  document into the message.

Trailing content after the root value is an error: use a whole-input
entry point (`ron::from_str` rejects it), not a streaming
deserializer that stops at the first value. A file that parses "if
you stop early enough" is two documents, the second unreviewed.

Distinguish in logs and tests: unreadable file (I/O), oversize
document (byte bound), parse failure (position + message), domain
failure (field + rule). Each has a different operator response.

## Absence, False, and Defaults

Three distinct states, kept distinct:

- **Missing field** — legal only where the field is `Option<T>` or
  carries `#[serde(default)]`. Missing means "not stated"; the
  contract says what "not stated" does.
- **Explicit `None`** — present, value is absence. Producers writing
  a full document write `None` explicitly rather than omitting, so a
  reader sees the decision.
- **Serde default** — a Rust-side fallback, reviewed like code. A
  behavior-changing default is policy, named in the type's
  documentation, not discovered by document readers.

`false`, `0`, `""`, and `[]` are values, never absence; treating an
explicitly empty list as "use the default list" merges two states.
Serde fixed-size arrays deserialize from tuples, not lists — `[...]`
for an array field is a type error, fixed in document or type, not a
coercion layer. [R1]

## Numbers, Counts, and Units

Integers are decimal by default with `0x`/`0b`/`0o` radix forms; they
parse into the target field's Rust type and overflow is a parse
error.

- Field types as wide as the domain: byte counts and sizes `u64`;
  counts of bounded things `u32` only with the bound named;
  identifiers that can grow `u64` or strings — never narrow because
  today's values are small.
- Floats are IEEE 754 (`f32`/`f64` by field type). Text can carry
  `inf`, `-inf`, `NaN`; loaders MUST reject non-finite values at
  domain validation wherever ordering, ranges, or arithmetic assume
  finite inputs.
- Money is integer minor units or a decimal string, never bare float.
- Units ride in field names: `timeout_ms`, `input_bytes_max`,
  `backoff_ms`. A field named `timeout` with undocumented unit is a
  defect in the type, inherited by every document.
- Ranges (`3..5`, `..=13`) are values in the Serde model; encoding a
  range as `min`/`max` fields needs a domain rule `min <= max` — the
  type alone will not check it.

## Collections and Data Shapes

- **Structs** are the default for anything human-reviewed. Optional
  struct names (`GameConfig(...)`) aid readability; requiring them
  is the `explicit_struct_names` decision (Extensions).
- **Maps** carry string keys by default; stored key order is the
  writer's, kept stable. Deterministic iteration means `BTreeMap`
  or sorting, not document order. Duplicate keys are a defect: where
  the type cannot detect them, a duplicate-key test proves the
  behavior is known, not accidental.
- **Lists** are homogeneous in practice; elements changing type by
  position are a tuple wearing a list's clothing — remodel it.
- **Enums** are RON's advantage over JSON: variants in
  `UpperCamelCase`, struct or newtype variants over bare unit
  variants carrying meaning in a sibling field. Every added variant
  is a format change for every older loader.
- **Chars and byte strings** (`'e'`, `b"..."`) only where the Rust
  type is genuinely `char`/`Vec<u8>` — a byte string smuggling
  unvalidated text past string checks is a finding.

## State, Mutation, and Filesystem Safety

A document is immutable input; the loaded value is the state.
Consumers hold one owned value per document and replace it atomically
on reload — nobody mutates a loaded configuration field-by-field.
Runtime overrides are a separate, explicitly merged value with its
own provenance; merge rules (which layer wins, per field) are written
next to the type. On disk, a document changes by editing and
re-validating the whole file, or its owning tool rewriting the whole
file. No in-place patching by string surgery: a replacement that is
not a parse is not a write.

Replacing a document is a write protocol: write to a temporary file
in the destination directory, parse the temporary file through the
real loader, flush and close, then rename over the destination.
Readers only ever observe a complete valid document or the previous
one. Check the byte bound before writing too — a generator bug must
not write a document its own loader would reject. Document paths
come from program configuration, not other documents. A loader given
a directory walks it only under a stated policy (extension filter,
count bound, no symlink following by default). Destination
permissions are preserved or deliberately set; widening a `0600`
secret file to the umask default is a security regression.

## Determinism and Formatting

For the same input bytes, pinned crate version, and flags, parsing is
deterministic. Emission is where determinism is won or lost:

- Map emission follows the value's map type: `BTreeMap` emits sorted
  keys; `HashMap` order is not a contract. Stored documents are
  built from sorted structures.
- `PrettyConfig` is pinned in code (`struct_names`, `indentor`,
  separators, extensions), so a crate upgrade changing defaults shows
  up as a test failure, not silent diff noise.
- Floats emit in the crate's shortest round-trip form; do not
  post-process float text.
- LF endings, exactly one trailing newline.
- Round-trip test (parse → emit → parse → equal) is the determinism
  gate; a corpus that cannot round-trip is not canonical.

Stored documents are `ron::ser::to_string_pretty` output under the
pinned `PrettyConfig` (4-space indent is the crate's flavor; pinning
matters). One field per line; trailing commas where the emitter puts
them. Comments only in hand-maintained documents, saying why — the
emitter drops them. 100-column
review target; an unbreakable long string is the exception. Another
language's formatter over `.ron` is a defect; check is emit-and-diff.

## Security

Threat model: the hostile or corrupted document.

- **Resource exhaustion** — oversized input, deep nesting, huge
  single strings: bounded before and during parse; recursion limit
  stays on.
- **Parser differentials** — two loaders (or loader and editor
  plugin) disagreeing on meaning is how invalid data gets reviewed
  as valid. The pinned crate is the only authority; editor
  highlighting is not validation.
- **Extension smuggling** — `#![enable(implicit_some)]` changes the
  document's own grammar. Loaders at trust boundaries pin flags
  through `Options` and reject documents enabling more, or accept
  in-document extensions as a named reviewed decision. Never flags
  by accident of whichever file opened first.
- **Type confusion by width** — a value overflowing `u32` tomorrow
  fails loudly at parse; that loudness is the feature. Never widen a
  field silently to "make a file load" without recording the format
  change.
- **No code path from data** — RON has no executable content; a
  loader that `eval`s, shells out to, or `include!`s document
  content built the vulnerability itself.
- **Secrets** — a `.ron` file holding a token is a secret file:
  `0600`, uncommitted, values never in error messages or logs.

## Naming

Field names are the document's API: `snake_case`, units suffixed
(`_ms`, `_bytes`, `_max`), booleans as assertions (`audit_enabled`;
a bare flag name's meaning goes in the type's doc comment). Struct/
enum names `UpperCamelCase`, matching the Rust type exactly —
`GameConfig` loading into `GameCfg` is drift, a finding. Acronyms
per Rust API guidelines (`HttpServer`, `url`). Serde `alias` only as
a migration bridge with a removal date. Map keys are data: a closed
set should be an enum or struct fields; open keys (feature, endpoint
names) have validated grammar (charset, length) in the contract.

## Extensions as Contract Decisions

Four extensions: `unwrap_newtypes`, `implicit_some`,
`unwrap_variant_newtypes`, `explicit_struct_names`. Each is enabled
in the document (`#![enable(implicit_some)]` at the top) or by the
loader (`Options::default().with_default_extension(Extensions::IMPLICIT_SOME)`),
in which case documents do not repeat the attribute. None are enabled
by default. [R2][R3]

- One flag set per document family, chosen once, recorded, shared by
  loader, emitter, and tests.
- `explicit_struct_names` is the recommended default for
  human-reviewed documents: structs carry their type names, so a
  document read out of context says what it is.
- `implicit_some` trades explicitness for brevity; acceptable for
  machine-generated documents, a smell in reviewed ones — it makes
  `None` unwritable as a bare value and hides field optionality.
- A document whose attribute lines disagree with the loader's pinned
  set is rejected, or the disagreement is itself the reviewed
  decision — never an accident.

## Testing

The corpus is a directory of documents, half valid and half
adversarial, each named for its expectation:

- **Valid:** the shipped documents themselves (parsed in tests, so a
  type change breaking one fails the build), minimal documents
  (every optional field absent), maximal documents (bounds at their
  limits), round-trip cases.
- **Adversarial:** unknown field (fails under `deny_unknown_fields`),
  duplicate map key, trailing content, wrong shape (list for tuple
  field), overflowed integer, non-finite float where forbidden,
  nesting past the recursion limit, document past the byte bound, an
  unagreed `#![enable(...)]`, and values that parse but violate
  domain rules (`min > max`, zero where positive is required).

Each adversarial case asserts the *class* of failure (parse vs
domain) and, for parse failures, that a position is reported. Run the
corpus under the exact `Options` the production loader uses; green
under different flags proves nothing.

## Review Checklist

- [ ] Target type, extension flags, and bounds named for the document.
- [ ] Bytes bounded before parsing; recursion limit set, never off.
- [ ] `deny_unknown_fields` at trust boundaries; unknown fields fail.
- [ ] Missing vs `None` vs serde default distinct, documented per field.
- [ ] Numeric types as wide as the domain; units in field names.
- [ ] Non-finite floats rejected where finite values are assumed.
- [ ] Stored form canonical emitter output; round-trip tests pass.
- [ ] Parse errors surface line/column; domain errors name field and rule.
- [ ] Replacement writes atomic (temp, validate, rename); secrets `0600`.
- [ ] Adversarial corpus covers duplicates, trailing content, bound overflow.
- [ ] No application config loaded through `ron::Value` string indexing.
- [ ] Exceptions name an owner, reason, evidence, and review date.

## Sources

From **TIGER_STYLE_LUA(8).md** v1.0 (adapted, not renamed) and
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).
References reviewed 2026-10-17; match your pinned version. Limits,
naming, thresholds, and the reference document are guide policy, not
spec mandates.

- **[R1]** [ron crate documentation, 0.12.2](https://docs.rs/crate/ron/latest) — syntax overview, quickstart (`ron = "0.12"`), extensions link.
- **[R2]** [ron `Options` API](https://docs.rs/ron/latest/ron/options/struct.Options.html) — `with_default_extension`, `with_recursion_limit`, default limit `Some(128)`.
- **[R3]** [ron extensions documentation](https://github.com/ron-rs/ron/blob/master/docs/extensions.md) — the four extensions, `#![enable(...)]` syntax, loader-side flags.
- **[R4]** [ron-lsp](https://github.com/jasonjmcghee/ron-lsp) — the language server Diver declares in `lsp/ron_ls.lua` (validated there 2026-10-04 against ron-lsp 0.1.4).

## Detail Files

Skill-root paths.

- `references/loader-operations.md` — scope (no includes), owned-type
  lifetime, memory, performance, processes, concurrency/reload,
  comments and documentation, dependencies, Arch Linux checks, and
  suggested repository layout. Open with `muse.read` when building or
  reviewing the Rust loader around a document.
- `references/serde-model-and-traps.md` — format traps (unit, tuple
  vs list, char vs string, `Value` number precision, raw strings,
  `#![enable]` placement), serde-model design (enums, newtypes,
  `Value`), and canonical-form diff review. Open with `muse.read`
  when modelling a new type or debugging a shape mismatch.
- `references/reference-module.md` — the reference job-runner
  document and complete Rust round-trip harness, with its run record.
  Open with `muse.read` when copying the parse/validate/round-trip
  shape into a loader.
