<!-- TIGER_STYLE_JSON.md — Independent language adaptation; no active scripts. -->
# Tiger Style for JSON

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** RFC 8259 JSON, I-JSON profile (RFC 7493); schemas in
JSON Schema Draft 2020-12
**Line-width review target:** 100 columns, subject to the formatter
**Platform:** Arch Linux; jq 1.8.x terminal, jsonls
(vscode-json-language-server) editor

Tiger Style adapted to a data format: contract, schema, determinism, and
parser-boundary rules carry the weight, because the document *is* the
program's public behavior. Plain Markdown; no remote assets/scripts. Detail
not needed every session is under [Detail Files](#detail-files).

## 1. The Contract

An independent adaptation of TigerBeetle's Tiger Style — not an official
TigerBeetle standard. Hierarchy: (1) correctness, invariants, bounds,
authority boundaries; (2) predictable resource use, measured costs;
(3) documents easy to read, review, diff, and test.

A document crossing a trust boundary is a contract, not a convenience. It
states: fields, required fields, allowed values, maximum size, what absence
means, and what consumers do with violations. Anything unstated, two
implementations will decide differently — usually in production.

**MUST** = safety requirement; **SHOULD** = default changeable with a
documented reason. Format facts and project policy are separate: JSON permits
far more than this guide allows.

At each boundary: **bytes → bounded read → strict parse → schema validation
→ computation → canonical emission**. Failure at any stage rejects the whole
document; no partial credit, no best-effort parse.

## 2. Format and Toolchain

Declare in every project producing/consuming JSON as a contract:

- **Grammar:** RFC 8259; top-level may be object/array/string/number/
  `true`/`false`/`null` — contracts SHOULD name the expected one (almost
  always an object).
- **Encoding:** UTF-8, no BOM (RFC 8259 requires UTF-8 between systems).
  Parsers that auto-detect
  UTF-16/32 are a differential waiting to happen (§11).
- **Profile:** I-JSON (RFC 7493) for anything interoperable: unique names,
  numbers in §7's exact range, no unpaired surrogates. Exceptions say why.
- **Schema dialect:** JSON Schema Draft 2020-12, named in every schema via
  its `$schema` URI. At the 2026-10-14 source review 2020-12 was the latest
  released draft; a successor is not a target until it releases and the
  project's validator supports it. [J2, in SOURCES.md]
- **Editor:** jsonls with schema association (editor shows what CI
  enforces; also covers JSONC).
- **Terminal:** jq, pinned (1.8.x) — inspection/gate/canonicalization, and a
  filter runtime, so its filters are code (§9).

No debugger exists for a data format (DAP seat honestly empty); debugging
means reproducing exact bytes, parser, and filter — pin all three.

## 3. Layout and Lanes

- One document per file, one contract per document; "a few related objects"
  is an unnamed contract nobody can validate.
- Schemas live beside the data (`schemas/`, or `receipt.schema.json` beside
  its producer), associated by name and enforced in CI. A schema in a wiki is
  documentation, not a contract.
- Name files for the contract (`build-receipt.json`, not `output2.json`).
  Generated artifacts carry schema name/version inside when the medium allows
  (`"schema": "build-receipt/1"`), so a bare file identifies its contract.
- Record streams are NDJSON (DIALECTS_AND_STREAMS.md), never concatenation
  or an array closing only at end-of-job.

Confusing lanes is the root of most JSON grief. State a file's lane in
project documentation like a language version; "JSON-ish" is not a lane.

| Lane | Grammar | Who writes it | Non-negotiables |
| --- | --- | --- | --- |
| **Wire** (APIs, IPC, interchange) | Strict RFC 8259 / I-JSON | Machines | Schema-validated both directions; no comments, no trailing commas, ever. |
| **Config** (hand-edited) | JSONC or JSON5 where the tool defines it | Humans, then machines | Dialect named in project docs; convert to strict JSON at any boundary where the file leaves the owning tool. |
| **Storage** (artifacts, state, lockfiles) | Strict, canonical (§10) | Machines | Sorted keys, fixed rendering, atomic replacement; diffs are a feature. |

## 4. Assertions: The Schema Is the Assertion System

JSON has no code, so the schema asserts invariants, completely:

- **Schema-first:** before or with the producer, never reverse-engineered
  from current output — a schema fitted to output asserts nothing.
- **Every contract object is closed** (`additionalProperties: false` by
  default). An open object accepts typos as data: a misspelled key becomes a
  silently missing field, then a wrong default (§6).
- **Every field typed and bounded:** `type` plus tightest honest
  `maxLength`/`maximum`/`maxItems`; `pattern` only where truly fixed —
  prefer `enum`/`const` (regex is the weakest, priciest "one of five", and a
  security surface, §11).
- **The draft is part of the contract:** `$schema` =
  `https://json-schema.org/draft/2020-12/schema`. Keyword meaning changed
  between drafts (`items` is the classic case); no declared draft means the
  validator's default decides — no fixed meaning.
- **Formats assert only if you make them:** under 2020-12 `format` is an
  annotation by default, asserting only with the format-assertion vocabulary
  or equivalent. State per project, and test it; validators differ.
- **Validation is a gate:** every committed/shipped/accepted contract
  document validated in CI, pinned validator, build fails on any error.
  Validation that cannot fail the build is a comment.

## 5. Bound Everything

Unbounded input converts a small hostile file into a large memory, stack, or
time bill. Every contract/parser configuration names its bounds, e.g.:

| Bound | Example constant | Why |
| --- | --- | --- |
| Document bytes | `MAX_DOCUMENT_BYTES = 1_048_576` | Rejects the 2 GB "config file" before parsing. |
| Nesting depth | `MAX_DEPTH = 64` | Recursive-descent parsers die by stack; deep nesting is denial of service, not data. |
| Object keys | `MAX_KEYS = 256` | Key count drives hash-table and validation cost. |
| Array items | `MAX_ITEMS = 10_000` | Per-collection bound, separate from total bytes. |
| String length | `MAX_STRING_BYTES = 65_536` | One field must not smuggle the whole payload. |
| Total numbers/strings | derived | Counted during validation when a consumer loops per value. |

- Enforce before/during parsing where supported, immediately after where
  not. Reading an unbounded stream into memory "to check its size" is not a
  bound. Size bounds from *parsed* cost: DOM parsing costs multiples of
  document size (200 MB in, multi-gigabyte problem).
- Tool limits are not contract limits. jq 1.8 raised its internal maximum
  parsing depth to 10000 and caps arrays/objects at 2^29 elements — that is
  when jq falls over, not what your contract accepts. [J4]
- A bound exceeded is a rejection with a named error, never silent
  truncation. Truncated JSON parses differently downstream instead of
  failing where it was cut.
- **Slurping is a memory decision.** `jq -s`/`--slurp` over input whose size
  the caller does not control is forbidden; process value-by-value or with
  `--stream`. Prefer NDJSON at design time over `--stream` at incident time.

## 6. Pipeline, Errors, and Absence

Stages explicit and ordered: read → parse → validate → transform → emit. A
stage doing two hides each failure mode; transforming unvalidated data lets
hostile input reach the path that trusted it. Transforms are total over
validated input — erroring on a valid document is a bug; guessing at missing
fields compensates for a schema that didn't do its job. Pretty-printing, key
sorting, number rendering are stages too: name any byte change between
validation and storage, because stored bytes are what the next reader
validates and hashes. Cheapest first: size, parse, schema, semantics.

Errors:

- Parse errors carry position (line/column or byte offset), reported against
  the artifact. Turning "unparseable" into "empty object" manufactures data.
- Validation errors are the validator's structured output — which field,
  which constraint — not collapsed to "invalid".
- jq gates use `--exit-status` (`-e`): exit 1 when the last output is
  `false`/`null`; 2 usage/input errors; 3 filter compile errors; 5 runtime
  errors; 4 when no valid result was ever produced (empty input, or a filter
  such as `empty`) — the no-result case, not a parse failure. Grepping jq
  output for "error" instead of checking status is not a gate. [J4]
- Failure leaves state unchanged: write only after full validation, replace
  atomically (temp file in destination directory, validate, rename), so no
  reader observes a half-updated contract file.

Absence — three states casual code merges into one bug:

| State | Meaning |
| --- | --- |
| **Missing** (key absent) | "Not provided." The schema's stated default, if any, applies. |
| **`null`** | "Explicitly no value." Permitted only where the schema declares the field nullable. |
| **Empty** (`""`, `[]`, `{}`) | A real value; an empty list was counted and found zero. Never a synonym for missing or null. |

Producers omit optionals they have no value for; `null` is no placeholder
unless the schema defines its promise ("don't know yet" ≠ "cleared").
Consumers distinguish the three wherever the schema does; `value || default`
corrupts empty and explicit-null oppositely. `false`/`0` are values. Write
the policy in: `required`, nullable types (`"type": ["string", "null"]`),
`default` as documentation only — it fills nothing in.

## 7. Numbers, Counts, and Units

The number grammar is arbitrary-precision decimal text; almost no consumer
implements that. Money and identifiers die in the gap.

- **Interoperable range is IEEE 754 double.** Integers are exact across
  mainstream consumers only to 2^53 − 1 (`9007199254740991`) in magnitude;
  `9007199254740993` is different values to different readers (I-JSON,
  RFC 7493).
- **Identifiers are strings** if they can exceed 2^53 (snowflakes, 64-bit
  keys, whole nanosecond timestamps). "Fits our int64" describes one
  producer; the first JavaScript consumer rounds it.
- **Money is never a bare float:** string decimal (`"amount": "19.99"`) or
  integer minor units with unit in the key (`"amount_minor": 1999,
  "currency": "USD"`). `0.1 + 0.2` is not a rounding strategy.
- **Units in key names:** `timeout_ms`, `size_bytes`, `retention_days`. A
  bare `"timeout": 30` is a future incident report.
- **Exponents are a hazard:** `1e400` is grammatical; several parsers
  (JavaScript `JSON.parse` among them) evaluate it to `Infinity`, not a JSON
  value and not re-emittable. Bound magnitude and probe in tests.
- **`NaN`/`Infinity` are not JSON.** Some emitters produce them anyway —
  Python's `json` accepts and emits them by default. Strict consumers reject
  (Python: `parse_constant` that raises, `allow_nan=False` on output);
  strict producers never emit them.
- `-0`, `1.0`, `1e0` are one number and different bytes to a hash; contracts
  that hash documents fix rendering via canonical form (§10).

## 8. Objects, Arrays, and Data Shapes

- **Key order is unordered; array order is data.** Never assign meaning to
  key order in a contract (canonical emission is a separate deliberate act).
  Never "normalize" array order unless the schema says the array is a set.
- **Duplicate keys are rejected.** RFC 8259: names SHOULD be unique,
  duplicate behavior unpredictable; parsers commonly resolve last-value-wins
  silently, so conforming readers can disagree on one document. Use
  duplicate-detecting boundary parsers where available (Python
  `object_pairs_hook` that raises). jq does not detect them — never the only
  gate where they matter.
- **Arrays are homogeneous.** Elements changing shape by position are a tuple
  in array's clothes: model as an object with named fields, or declare the
  tuple (`prefixItems` in 2020-12).
- **Nesting is a cost.** Depth is bounded (§5); schemas reuse subtrees via
  `$defs`/`$ref` instead of copying a shape, because the copy that doesn't
  get updated becomes a second contract.

## 9. Filters and Transforms

jq filters are code, held to code standards:

- Nontrivial filters live in files (`filters/receipt-gate.jq`), version-
  controlled, reviewed, tested, run with `jq -f`. In shell string literals,
  quoting mangles them and review skips them.
- Data via `--arg`/`--argjson`/`--slurpfile`, never shell interpolation
  into filter text — the pipeline's SQL injection: data becomes code.
- Filters are total over schema-valid input and fail loudly otherwise; a
  filter quietly emitting nothing for malformed input turns a data bug into
  missing output. Gates use `-e` and end in an explicit boolean.
- Name reusable filters with `def`, keep them small, header stating input
  contract, output contract, and assumed bounds. Anonymous 200-token
  pipelines are the shell's unreviewed function.

## 10. Determinism and Canonical Form

Same value, same bytes wherever bytes are diffed/reviewed/cached/hashed. The
grammar fixes none of: key order, whitespace, number rendering
(`1`/`1.0`/`1e0`), string escaping (`/` vs `\/`, UTF-8 vs `\uXXXX`).

House canonical form for owned artifacts:

1. UTF-8, LF newlines, exactly one trailing newline, no BOM.
2. Keys sorted recursively (`jq --sort-keys` / `-S`) for stored artifacts,
   manifests, lockfiles, fixtures. Wire payloads MAY keep producer order
   where a contract says so.
3. Two-space indentation for stored text (jq default, `--indent 2`; tabs and
   4-space are other languages' customs); compact only where a machine format
   demands it (NDJSON lines, hashed payloads). Formatting never reorders
   arrays.
4. Numbers rendered by one tool with one setting project-wide — never by
   hand, never by two serializers in one pipeline.
5. One formatter per repository, pinned: jq for terminal/CI, editor jsonls
   agreeing. Two formatters in sequence produce a third, undocumented format.

**Where a hash or signature touches JSON, use JCS.** The JSON
Canonicalization Scheme (RFC 8785): I-JSON input, keys sorted by UTF-16 code
units, ECMAScript-compatible number/string serialization, no insignificant
whitespace. Use a reviewed implementation and cite the RFC. Hand-rolled
"sort keys and stringify" is a future cross-implementation mismatch with a
hash on it. [J3]

Decide canonical form per artifact class, record it with the schema; two
producers emitting "the canonical form" differently is the failure mode.

## 11. Security

- **Parser differentials are the core vulnerability:** two parsers on the
  same bytes (gateway/backend, linter/runtime) disagreeing — duplicate keys,
  oversized numbers, encoding detection, lenient `NaN` — is attack surface.
  **The boundary validates with the strictest parser in the chain;
  downstream re-parses only boundary-emitted bytes**, or standardize on one
  parser/version. Test cross-parser corpora.
- **Prototype pollution (JS consumers).** `__proto__`, `constructor`,
  `prototype` are inert in JSON and live ammunition merged into JS objects
  by naive recursive assignment. Forbid them at the schema
  (`propertyNames`/explicit enumeration) for JS-bound contracts; JS merges
  use `Object.create(null)`, maps, or a reviewed merge rejecting them.
- **Embedded JSON in HTML** escapes `<` (as `\u003c`) — at minimum
  `</script>` — plus `>`, `&`, and U+2028/U+2029 where older JS parsers are
  in scope. Prefer `application/json` script blocks plus escaped content, or
  don't inline.
- **Never assemble JSON by string concatenation** — breaks on the first
  quote/backslash/control character; correctness bug and injection hole at
  once. Use a serializer, always.
- **Schema `pattern` is a regex surface** run against attacker strings;
  catastrophic backtracking is denial of service shipped in the contract.
  Keep patterns anchored, simple, tested against hostile inputs — or use
  `enum`/`maxLength`.
- **Secrets in JSON are still secrets:** not in version control, restrictive
  permissions (`0600` for credential/authority config, created so — never
  world-readable-then-chmod), never in fixtures. A fixture with a real token
  is a published token.
- **Tool currency is security.** jq 1.8.2 was largely security fixes —
  depth limits in path/merge/equality, NUL handling, hash-seed randomization
  against collision denial of service. Pin a *current* release and revisit
  the pin on security releases. [J4]

## 12. Naming

- One case convention per contract, declared in schema docs; default
  `snake_case` (`created_at`, `retry_count`), matching the wider family.
  Mixed conventions in one object are a defect.
- Names, not abbreviations (`configuration` over `cfg`); units in the name
  (§7). Space is cheap; archaeology is not.
- Booleans read as assertions (`enabled`, `is_canonical`, `has_children`),
  never inverted (`"no_cache": false`).
- Avoid reserved/dangerous names (§11) and host-language collisions in the
  primary consumer (`class`, `$schema` outside a schema).

## 13. Review Checklist

- [ ] Lane declared (wire/config/storage); strict RFC 8259 on wire/storage,
      dialect named where used.
- [ ] Schema exists, declares Draft 2020-12 via `$schema`, contract objects
      closed with `additionalProperties: false`.
- [ ] Bounds named for bytes, depth, keys, items, string length; violations
      reject rather than truncate.
- [ ] Absence policy explicit: missing vs `null` vs empty vs `false`
      distinguished in schema and consumers.
- [ ] No bare-float money; IDs that can exceed 2^53 are strings; keys carry
      units.
- [ ] Duplicate keys forbidden by contract and detected at the boundary
      where the parser supports it.
- [ ] Canonical form defined per artifact class; JCS (RFC 8785) wherever a
      hash or signature touches the document.
- [ ] jq filters in files, data via `--arg`/`--argjson`, gates use `-e` and
      statuses are checked.
- [ ] Large inputs stream (NDJSON / `--stream`); no `--slurp` over
      unbounded input.
- [ ] JS-bound data rejects `__proto__`/`constructor`/`prototype`; embedded
      JSON escapes `</script>`; no string-concatenated JSON.
- [ ] Files replaced atomically after validation; secret-bearing JSON is
      `0600` and uncommitted.
- [ ] Toolchain pinned (jq, validator, schema dialect); schema associations
      committed; tests half validation / half adversarial, corpus green.

**Final rule:** for every document a system touches, a reviewer can identify
its schema, lane, bounds, absence policy, canonical form, and exact boundary
bytes. Any "whatever the producer felt like" means it is not yet a contract.

## Detail Files

In `~/workspace/custom-skills/local-tiger-style-json/references/`; open
with `muse.read` when relevant. Rules above govern conflicts.

- `OPERATIONS.md` — mutation/patches (RFC 6901/6902/7386),
  schema lifetime/deprecation, memory/performance, filesystem, shells,
  concurrency, comments/docs, dependencies/vendoring, repo layout. Open when
  updating documents, versioning schemas, or handling large files.
- `DIALECTS_AND_STREAMS.md` — JSONC, JSON5, NDJSON (empty-line
  policy, CRLF), pointers/patches, media types. Open for dialects/streams.
- `TOOLCHAIN_AND_TESTING.md` — Arch install, Neovim/jsonls
  association, jq/validator gates, differential check, full validation +
  adversarial corpus. Open when setting up a project or writing tests.
- `REFERENCE_CONTRACT.md` — build-receipt schema, canonical
  instance, jq gate with rationale, anti-patterns table. Open when authoring
  a contract or reviewing against known traps.
- `SOURCES.md` — [J1]–[J7] with URLs (reviewed 2026-10-14),
  companion RFCs, policy-vs-specification note. Open to verify a claim.
