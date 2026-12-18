<!-- TIGER_STYLE_PROTO.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Proto

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** proto3 house dialect; protoc 36.1, buf 1.73 (primo census, 2026-10-17) · **Width:** 80 columns, subject to `buf format` · **File threshold:** one package concern per file; split unrelated aggregates · **Platform:** Arch Linux; schemas platform-neutral, toolchain pinned per repository

Independent adaptation of TigerBeetle's Tiger Style, following the Lua
and Python guides' structure — not an official TigerBeetle standard.
Plain Markdown, no scripts.

## 1. The contract

1. Preserve correctness, invariants, resource bounds, and authority boundaries.
2. Make resource use predictable and optimize measured costs.
3. Make the implementation easy to read, review, test, and maintain.

A `.proto` file is a **published contract**, not implementation:
readers may be older, newer, or another team's, in another language. It
must reveal permitted shapes, presence semantics, maximum sizes,
reserved history, and compatibility postconditions. A clean `protoc`
run is evidence, not a replacement for the breaking-change gate.

**MUST** = safety requirement; **SHOULD** = default changeable with a
documented reason. Language facts and project policy are separate: the
limits, naming, formatter, and proto3 dialect below are policy, not
specification mandates. The specification mandates the wire; the policy
keeps it safe to change.

Per change record: **current → proposed → compatibility class
(wire-safe / wire-breaking / semantics-breaking) → reservations → gate
results**, and whether old/new/both/neither readers can misread data.

## 2. Dialect and toolchain

House dialect **proto3**: `syntax = "proto3";` first in every file. Not
deprecated; protoc compiles it unchanged, estate runtimes support it.

**Editions** succeed it: 2023 (min protoc 27.0), 2024 (32.0), 2026
(36.0), replacing the proto2/proto3 split with per-file/message/field
**features**. Defaults differ — presence `EXPLICIT` vs proto3 implicit —
so editions files MUST state relied-on features. Adopt per package,
never file by file (§14).

Census (primo, 2026-10-17, Arch): `libprotoc 36.1`, `buf 1.73.0` — the
versions this guide is written against. Pairing: LSP
entry `proto` in LANG_TODO (young — navigation only, the compiler is
the gate); `buf format` formatting, clang-format also catalogued, one
per repository (§12); `buf lint` and protolint linting — protolint's
binary was **absent on primo** at census, so `buf lint` is the runnable
gate there; compile gate `protoc --descriptor_set_out`; breaking gate
`buf breaking`; no DAP. A missing tool is a missing gate, not a passed one.

## 3. File and package layout

One file, one aggregate and its owning service. Top to bottom:

1. `syntax`/`edition` declaration — first statement, always.
2. `package` — versioned: `qompass.telemetry.v1`, never bare `telemetry`.
3. `import` statements, sorted, only what the file uses. Never
   `import public` for convenience; direct imports, a shim only by design.
4. File options, sparingly.
5. Messages, then enums, then services; alphabetical within each group
   unless a nested type must precede its only user for readability.

File names are `lower_snake_case.proto`, matching the principal
message or aggregate (`telemetry.proto`, not `types.proto`). Under buf's
default lint the directory must match the package
(`qompass/telemetry/v1/telemetry.proto`) — layout law, not lint noise.
Generated code and descriptors are build artifacts, out of the review surface.

## 4. Assertions: the three gates

A schema language has no runtime `assert`. Its assertion system is
three gates, each able to fail the build:

1. **`protoc` compiles the file** — type errors, duplicate field
   numbers, unresolvable imports, edition/feature mistakes stop here.
2. **`buf lint` accepts the shape** — naming, package layout, enum zero
   values, import hygiene are contract properties, not taste.
3. **`buf breaking` vs the recorded baseline** — deletions, type/number
   changes, renames (JSON-name breaks), tightened reservations detected
   mechanically, if the baseline was recorded before the change, in-repo.

A gate that cannot fail is a comment. Run all three on every change
(recipe in OPERATIONS.md); record commands and versions with it.
Invariants tools cannot check go in comments at the field they govern
("consumers MUST reject more than 1024 entries") and are enforced by
consumer validation tests.

## 5. Bound everything

A length-delimited field announces length as a varint up to 2^63; a
hostile or buggy producer can declare a size the consumer then tries to
allocate. Schema states bounds, consumer enforces before/during parsing.

| Resource | Example policy | Exhaustion behavior |
| --- | --- | --- |
| Serialized message size | 1 MiB per message | Reject before decode completes. |
| Repeated field items | 1,024 entries | Reject the message as contract-invalid. |
| Map entries | 256 entries | Reject; maps are not bulk storage. |
| String field length | 4,096 bytes UTF-8 | Reject; names and IDs are short. |
| Bytes field length | 64 KiB inline | Larger payloads move by reference (§13). |
| Nesting depth | 32 messages | Reject; parser recursion is bounded. |
| Stream messages | 10,000 per call | Close the call with a resource error. |

Examples, not defaults; derive limits from the workload. Every bound
names its unit and lives in prose next to the field, in the owning
service's guide, and in consumer tests — prose-only is a hope,
one-consumer-only is a fork.

RPC retries MUST be idempotent or carry an idempotency key — decided in
the schema, not client code.

## 6. Evolution, not editing

Every change is one of three kinds. There is no fourth category.

- **Additive** — new field (fresh number), enum value, message, RPC.
  Wire-safe when presence/defaults are respected.
- **Reserving** — remove a field, reserve number and name. Wire-safe;
  data gone by policy, not accident.
- **Transforming** — change type, number, name, or meaning. Breaking;
  ships as new field plus reservation, or new package version.

"Renaming is safe, the number stays" is false for JSON/text consumers.
"`int32`→`int64` is widening, therefore safe" is false for packed
repeated fields and several bindings.

Order: add the new shape, producers write both during migration, move
consumers, reserve the old. A half-migrated contract is a deliberate state.

A package version (`v1`) is a compatibility promise — only additive and
reserving changes inside it. A transforming change starts `v2` as a
**new package in a new directory** with a migration note, never an
in-place rewrite stranding deployed readers. Schema change and baseline
update land together; an ignored red gate is worse than none.

Generated code is regenerated, never hand-edited; fix binding bugs in
schema, plugin version, or runtime, in that order. Deprecation is dated:
`deprecated` option plus a comment naming replacement and reserving
version. Deprecated-and-still-written is a finding, not a phase.

## 7. What the wire does with bad input

Parsing is deliberately forgiving; error policy lives in the contract:

- **Unknown fields**: retained and re-emitted by conforming proto3
  runtimes. Never an error by default (that is what makes additive
  evolution work), never an instruction (§13).
- **Unknown enum values**: preserved numerically (open enums). Default
  arm logs and degrades; producers never emit undeclared values.
- **Malformed bytes** (truncated varints, impossible wire types,
  invalid UTF-8 in `string`): parse error, reject whole message, no
  partial success.
- **Parseable contract violations** (over-bound count, negative in a
  nonnegative domain): application errors. Proto3 cannot express
  "nonnegative int64" — prose states it, consumer validation enforces
  it; use unsigned types where the domain has no negatives.
- **RPC failures** are status, not payloads — no `string error = 99;`
  fields half the producers forget to clear.

Each RPC states whether failure leaves state unchanged; a stream
accepting 400 of 1,000 before failing reports it in the summary, the
commit record.

## 8. Absence, presence, and defaults

Proto3's trap: **scalars have implicit presence.** `count = 0`,
`name = ""`, `enabled = false` are wire-identical to absent; readers
reconstruct zero. Absent and zero are one state unless the schema makes two.

- If "not set" must differ from zero, say so in the type: `optional`
  scalar (explicit presence; house default for new fields), a
  `google/protobuf/wrappers.proto` wrapper (only where an existing
  contract uses them), or a `oneof`. One idiom per package.
- Repeated fields and maps: absent and empty are the same state; never
  design a contract where they differ. Message-typed fields DO have
  presence — document that asymmetry where a reader might rely on it.
- Defaults are zero, always; no custom defaults in proto3 (proto2 had
  them; editions use features). Never imply a nonzero default will be
  reconstructed. It will not.
- Editions: explicit by default, implicit opt-in
  (`features.field_presence = IMPLICIT`) — opposite default, same question (§14).

## 9. Numbers, units, and field-number discipline

- Numbers run 1 to 536,870,911 (2^29 − 1); 19000–19999 are
  implementation-reserved and protoc rejects them — do not design
  against that fence. Tags: 1–15 one byte, 16–2047 two. Spend 1–15 on
  near-every-message fields (IDs, timestamps, primary measurement);
  cold metadata starts at 16.
- **Never reuse a number** — not after a year or "everyone migrated".
  A fresh number costs one integer; reuse lets stale writers inject a
  field new readers reinterpret — a security failure, internal-only
  schemas included.
- **Reserve in the same commit.** Removing field `7` named `old_mode`
  adds, in that commit: `reserved 7;` and `reserved "old_mode";`
- **Reserve planned ranges sparingly**: `reserved 100 to 199` blocks
  everyone, including the future it imagined. Reserve history, not roadmaps.
- **Coordinate allocation** in the owning repo (the registry):
  concurrent branches take the next free number at merge time, not
  authoring time; the gate verifies uniqueness.
- Order fields by number ascending, grouped gaps at reservations: a
  message reads top to bottom as its history.

Integer types are a contract decision: `int32`/`int64` (varint;
negatives ten bytes), `sint32`/`sint64` (zigzag, swinging around zero),
`uint32`/`uint64` (nonnegative), `fixed32`/`sfixed32` and 64-bit
siblings for dense arrays where varint does not pay.

`float`/`double` are IEEE-754 including NaN/infinities — forbid them
explicitly if the contract does; hashing float-bearing messages is a
determinism bug (§13). Money/exact decimals: minor-unit integers or
strings, never bare floats. Units ride in names (`sampled_unix_ms`,
`timeout_ms`, `size_bytes`, `temperature_celsius`); bare `timeout` is a defect.

Prefer `google.protobuf.Timestamp`/`Duration`; bare `int64 ..._unix_ms`
only for stated log/metric contracts. Never mix idioms for one concept
in a package.

## 10. Messages, enums, and data shapes

- One aggregate per message; two never-set-together field groups are
  two messages, or a `oneof` when exactly one arm is set. `oneof` fields
  cannot be repeated, a `oneof` of one is a smell, and setting one arm
  clears the others — state that for dynamic-language consumers.
- Nested types only when meaningless outside their message
  (`IngestRequest.Batch`); used by two messages means top-level.
- Enums: zero first, `_UNSPECIFIED`-suffixed, prefixed like siblings
  (`HEALTH_UNSPECIFIED`); open (§7). `allow_alias` off unless two names
  for one number is truly the domain. Bit flags are not enums — repeated
  enum or documented-bits integer, say which.
- Maps: integral/boolean/string keys only; lookup tables, not records;
  iteration order defines nothing. Accreting values want a repeated
  message with key field and explicit ordering.
- `Any` (type URL + serialized message) is a dynamic escape hatch: MUST
  bound depth and name the permitted type set (§13). Prefer `oneof`.
- `bytes`: opaque payloads, stated maximum. A `bytes` field everyone
  parses as JSON is a schema that gave up.

## 11. Services and streaming

- RPCs take/return messages named for the method (`IngestRequest`,
  `IngestResponse`), even for a single existing payload: the wrapper
  grows metadata (idempotency keys, cursors) without a transforming change.
- Pagination in the first design of any list RPC: bounded `page_size`,
  opaque `page_token`/`next_page_token`. "Return everything" is a bound
  violation waiting for data.
- Long-running operations return a handle, not progress strings.
  Services group by aggregate; three aggregates means three services.
- Streaming is a bound problem with an API shape: client-streaming states its cap and returns a commit
  summary; server-streaming states page/time window — prefer paginated
  unary unless ordering/liveness require a stream; bidirectional gives
  each direction its own bounds, failure semantics, and half-close meaning.
- **Deadlines are contract**: state the budget in the service comment
  (`deadline_ms` prose; no wire field), or production invents one badly.
- **Idempotency**: mutating RPCs accept `idempotency_key` in the wrapper
  or are naturally idempotent (set-to-value, not increment); state which.

## 12. Naming, formatting, comments

| Element | Convention | Example |
| --- | --- | --- |
| Package | lower snake, versioned | `qompass.telemetry.v1` |
| File | lower snake, matches aggregate | `telemetry.proto` |
| Message | PascalCase noun | `DeviceReading` |
| Field | lower snake, unit-suffixed | `sampled_unix_ms` |
| Enum type | PascalCase | `Health` |
| Enum value | UPPER_SNAKE, type-prefixed | `HEALTH_DEGRADED` |
| Enum zero value | prefix + `_UNSPECIFIED` | `HEALTH_UNSPECIFIED` |
| Service | PascalCase, ends in `Service` where Diver lint expects it | `TelemetryService` |
| RPC method | PascalCase verb phrase | `Ingest`, `GetReading` |
| Request/response | method name + suffix | `IngestRequest`, `IngestResponse` |

Names are forever in the JSON mapping; a rename is transforming (§6),
so the table is a commitment. Avoid target-language keywords as field
names (`type`, `class`, `package`); where unavoidable, document the
binding's escape.

One pinned formatter per repository: **`buf format`** house default
(two spaces; gate check, `-w` locally); **clang-format** only where a
repo already runs it for C-family code with explicit proto config.
Never both in sequence — diff noise hides semantic changes. Width
follows the formatter (buf: 80); indivisible tokens exceed it freely.

`//` comments carry presence, bounds, units, reservation history, and
deprecation replacements. Message comment: aggregate and owner. File
comment: compatibility promise. Never example secrets, real personal
data, or undated "temporary" semantics. First doc sentence is the
generated reference summary.

## 13. Determinism, security, format specifics

- **Binary encoding is not canonical**: field order, unknown-field
  retention, and map ordering vary. Hash/signature MUST NOT cover raw
  bytes unless a deterministic mode is pinned for every producer (most
  runtimes offer one; maps are the usual exception). Sign a
  contract-defined canonical form — named fields in named order — not
  "the bytes we happened to emit".
- Text/JSON are presentation forms. JSON mapping is specified
  (lowerCamelCase names, 64-bit integers as strings, enums as names);
  JSON-exposing contracts state it explicitly. Explicit `json_name` is
  a contract decision, versioned like a rename.
- **A schema is not a sandbox**: untrusted parsing needs §5 bounds
  enforced consumer-side (size before decode, depth/count caps).
  Forgiveness is compatibility machinery, not trust.
- **Unknown fields are data**: gateways neither silently strip (breaks
  retention) nor silently honour (invents a control channel); the
  contract states which.
- **`Any` is type confusion**: resolve type URLs only against a named
  allowlist under the nesting bound; arbitrary wire URLs are remote
  code selection.
- **No secrets in schemas**: no example credentials, no token-bearing
  endpoints in option defaults; private descriptors are sensitive
  metadata enumerating your data model. At JSON endpoints, field names
  are safe, field *content* is untrusted text.
- **Packed** is the proto3 repeated-numeric default (editions:
  `features.repeated_field_encoding = PACKED`). Flipping it is
  wire-compatible for singular readers in most runtimes but changes
  bytes — determinism, not evolution. Know your class before claiming "safe".
- **Groups/extensions** (proto2) are legacy; never in proto3/editions
  (extensions there are a dialect error the compiler catches). Nested
  messages replace groups; custom options/`Any` cover extension needs.
- **Large payloads by reference**: `payload_uri` + `payload_sha256`
  beats 40 MiB `bytes` on bounds, memory, retries, partial failure.
  Digest algorithm in the field name, not by convention.
- `reserved 4 to max;` seals a message — only when truly closed;
  unsealing is a policy fight, not an edit.

## 14. Presence and editions

| Behaviour | proto3 | Editions (2023/2024 defaults) |
| --- | --- | --- |
| Scalar presence | implicit | explicit (`EXPLICIT`) |
| Enum openness | open | open (`OPEN`) |
| Repeated numeric encoding | packed | packed (`PACKED`) |
| UTF-8 validation on `string` | verified | verified (`VERIFY`) |

- Migrate: make proto3 presence explicit first (`optional` where zero
  ≠ absent), then flip the declaration, pinning must-keep proto3
  behaviour with file-level `option features.…`.
- No `optional` keyword in editions — feature spelling replaces it. A
  mechanical flip without the presence audit silently changes absence.
- Symbol visibility (2024 `export`/`local`,
  `features.default_symbol_visibility`) stops internal messages being
  importable and breaks importers by design: schedule as transforming.
- Edition 2026 (min protoc 36.0; primo's 36.1 accepts it) exists, but
  examples stay proto3 for widest tool range. New packages MAY choose
  edition 2024 with the audit done up front.

## 15. Review checklist

- [ ] Dialect, package, and supported tool versions explicit.
- [ ] Every field number stable; deletions reserved by number and name.
- [ ] Presence deliberate per field; zero-vs-absent documented.
- [ ] Bounds (size, count, depth, string/bytes length) stated and consumer-enforced.
- [ ] Units in field names; money minor units or string, never float.
- [ ] Enum zero `_UNSPECIFIED`; consumers tolerate unknown enum values.
- [ ] Map order defines nothing; `Any` allowlisted and depth-bounded.
- [ ] No hash/signature over raw serialized bytes without a determinism plan.
- [ ] Imports used, minimal, resolved from declared roots only.
- [ ] `protoc` compiles; `buf format`/`buf lint` clean; `buf breaking` clean against the recorded baseline.
- [ ] Generated code regenerated with pinned tools or left untouched.
- [ ] Exceptions name an owner, reason, evidence, and review date.

**Final rule:** a reviewer should be able to identify the schema's field
history, presence semantics, bounds, compatibility class, and gate
results without reverse-engineering hidden conventions.

## Detail Files

- `references/OPERATIONS.md` — generated-code/descriptor lanes and
  lifetime, memory/performance,
  filesystem/process/concurrency, dependencies, Arch validation recipe,
  repository layout. Open with `muse.read` when setting up a repo/build.
- `references/TESTING_AND_REFERENCE.md` — half-validation/half-adversarial
  tests, complete reference schema, sources [S1]–[S5]. Open with
  `muse.read` for consumer tests, a worked example, or primary sources.
