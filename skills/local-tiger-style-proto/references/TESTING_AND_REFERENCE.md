# Tiger Style Proto — Testing, Reference Module, Sources

Detail for `TIGER_STYLE_PROTO.md`: the test split, the complete
reference schema, and the source list. Open when writing consumer
validation tests, when a worked example is needed, or when checking a
language fact against its primary source.

## Testing

Schemas are tested through their consumers and their gates, about half
validation and half adversarial:

Validation:

- Golden messages: checked-in example payloads (binary and JSON forms)
  that must decode to stated values with the current schema.
- Round-trip: encode → decode → encode on generated bindings is stable
  for the fields the contract owns (unknown-field behaviour stated
  separately).
- Old-reader/new-writer and new-reader/old-writer pairs at the supported
  version corners.

Adversarial:

- A payload with a retired field number carrying hostile content: the
  current reader must ignore or reject it per contract, never
  reinterpret it.
- Oversize and over-count payloads at each stated bound: rejection, not
  truncation, and not an allocation blow-up.
- Unknown enum values and unknown `oneof` arms: the default arm runs,
  and nothing panics.
- Truncated and mutated wire bytes: parse error, whole message rejected.
- A schema edit that deletes a field without reserving it: `buf
  breaking` must fail the build. Test the gate, not just the schema.

Property-style tests over generated messages need bounded generators and
recorded failing examples; unbounded random schemas test the fuzzer's
patience, not the contract.

## Reference module

One complete schema file: a versioned package, a measurement message
with deliberate presence, an enum that obeys the zero-value rule,
request/response wrappers with a reservation recording a removed field,
and a bounded client-streaming service. Field numbers 1–15 carry the
hot fields, units ride in names, the removed field 3 of `IngestResponse`
is reserved by number and name, and the ingest contract states its
bound and its commit record.

Contract summary: a producer emits at most **1,024** `DeviceReading`
messages per `Ingest` call; each reading's strings are at most **128
bytes**; the service summary is the commit record of the call.

The file lives at `qompass/telemetry/v1/telemetry.proto` inside its buf
module. Validation: `protoc --descriptor_set_out=/dev/null` compiles it,
`buf lint` (the standard rule set) accepts it, and `buf format` reports
no diff. Actual run results are recorded with the guide's validation
notes.

```proto
syntax = "proto3";

package qompass.telemetry.v1;

// Health of the device that produced a reading. Proto3 enums are open:
// consumers must tolerate values this version does not declare. The zero
// value is the unspecified sentinel, never a synonym for healthy.
enum Health {
  HEALTH_UNSPECIFIED = 0;
  HEALTH_OK = 1;
  HEALTH_DEGRADED = 2;
  HEALTH_FAILED = 3;
}

// One measurement from one bench device. Contract bounds: device_id is
// at most 128 bytes of UTF-8; consumers reject readings whose strings
// exceed the bound rather than truncating them.
message DeviceReading {
  // Emitting device's stable identifier.
  string device_id = 1;
  // When the sample was taken, milliseconds since the Unix epoch.
  int64 sampled_unix_ms = 2;
  // Sensor temperature. A NaN here is a contract violation, not data:
  // producers omit the reading instead of emitting NaN.
  double temperature_celsius = 3;
  // Relative humidity, 0 to 100 inclusive.
  double relative_humidity_percent = 4;
  // Device-reported health at sample time.
  Health health = 5;
  // Battery charge, 0 to 100 percent. Explicit presence: an absent
  // field means "no battery reporting", which differs from a true
  // reading of 0.
  optional int32 battery_percent = 6;
}

// One record of an Ingest stream. The wrapper exists so the call can
// grow metadata without a transforming change.
message IngestRequest {
  DeviceReading reading = 1;
}

// Commit record of an Ingest call: the counts are the call's outcome,
// including when the call ends early.
message IngestResponse {
  int64 accepted_count = 1;
  int64 rejected_count = 2;
  // Field 3 (legacy_note, a free-text note) was removed in v1.1. Its
  // number and name stay reserved forever.
  reserved 3;
  reserved "legacy_note";
}

// Telemetry ingest. Per-call bound: at most 1,024 IngestRequest
// messages; a producer that exceeds the bound gets a resource-exhausted
// status and an IngestResponse carrying the counts accepted before the
// failure. Ingest is not idempotent; a retried call must carry a fresh
// stream, and duplicate readings are the consumer's stated policy, not
// an accident of the retry.
service TelemetryService {
  rpc Ingest(stream IngestRequest) returns (IngestResponse);
}
```

This is a deliberately small reference for contracts and evolution, not
a claim to exercise the JSON mapping, custom options, or editions
features; the main guide's editions section states how those would be
adopted.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the
document structure and engineering priorities. Its language-specific
rules are adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching
your pinned version):

- **[S1]** [Protobuf version support](https://protobuf.dev/support/version-support/)
  — edition-to-protoc minimums: 2023 → 27.0, 2024 → 32.0, 2026 → 36.0.
- **[S2]** [Protobuf editions overview](https://protobuf.dev/editions/overview/)
  and [feature settings](https://protobuf.dev/editions/features/) —
  feature defaults (`field_presence`, `enum_type`,
  `repeated_field_encoding`, `utf8_validation`) and migration spelling.
- **[S3]** [Proto3 language guide](https://protobuf.dev/programming-guides/proto3/)
  — implicit presence, packed repeated fields, JSON mapping, field rules.
- **[S4]** [Buf documentation](https://buf.build/docs/) — `buf format`,
  `buf lint`, `buf breaking`, buf.yaml v2 workspace layout. Note from the
  validation runs: buf 1.73 deprecates the lint category name `DEFAULT`
  in favour of `STANDARD` (same rule set; `DEFAULT` keeps working).
  Primo census: buf 1.73.0, libprotoc 36.1 (Arch packages `buf 1.73.0-1`,
  `protobuf 36.1-1`, 2026-10-17).
- **[S5]** Diver catalogs in this workspace: LANG_TODO (proto LSP entry),
  `formatters/buf_format.lua`, `formatters/init.lua` (proto formatter
  list), `linters/buf_lint.lua`, `linters/protolint.lua`.

