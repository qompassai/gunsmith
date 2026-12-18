---
name: local-tiger-style-proto
description: >
  Write or review Protocol Buffers schemas in the Owner's Tiger Style: safety-first
  standard treating .proto files as wire contracts with explicit presence
  semantics, reserved-number discipline, and bounded message shapes. Use when
  writing, regenerating, reviewing, or debugging .proto schemas, buf
  workspaces, or generated-code boundaries. Toolchain pairing: proto for LSP
  (per Diver's LANG_TODO tracker; server support for proto is young, so the
  compiler is the gate), buf format for formatting (clang-format also
  catalogued in Diver), buf lint and protolint for linting; no DAP - a schema
  language has no debugger. Covers proto3 house dialect with editions
  awareness, field-number allocation and reservation, implicit vs explicit
  presence, packed repeated fields, map and oneof discipline, breaking-change
  gates with buf breaking, and half-adversarial test splits. Trigger keywords:
  proto3, editions, field number, reserved, oneof, buf lint, buf breaking,
  protoc, wire compatibility.
license: Apache-2.0
compatibility: >
  Requires protoc (36.1 on primo at census) for the compile gate and buf 1.73+ for formatting, lint, and breaking-change checks. Built for Neovim with the Owner's diver config (LSP per LANG_TODO; formatters/buf_format, formatters/clang_format; linters/buf_lint, linters/protolint); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: proto
    lsp: proto
    formatter: buf
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Proto

## Purpose

Apply the Owner's Tiger Style standard to Protocol Buffers schemas.
Priority order, always: **Safety > Performance > Developer Experience.**
The full guide lives in
[references/TIGER_STYLE_PROTO.md](references/TIGER_STYLE_PROTO.md); this
file is the operational core. When the two disagree, the full guide wins.
A `.proto` file is a wire contract that other people's binaries depend
on: the schema is the assertion system, and `protoc` plus `buf breaking`
are the gates that keep a careless edit from becoming a silent data loss.

**Estate consumer of record:** rose's protocol shape is decided —
gRPC-primary, package `rose.core.v1`, with WebTransport as a second,
explicitly experimental adapter (ALIGNMENT_SYNTHESIS / MEMORY.md).
Estate proto work names that package shape; do not invent a competing
package or transport for rose.

## Workflow

1. Declare the dialect before editing: house default is proto3 with a
   `syntax` line; editions files declare `edition` and pin features
   explicitly. Never mix dialects in one package. State the protoc and
   buf versions the change was validated with.
2. Lay out the file in canonical order: syntax/edition, package,
   imports, file options, then messages, enums, and services in
   dependency-light alphabetical order within each group.
3. Allocate field numbers deliberately: 1–15 for the hottest fields
   (one-byte tags), never reuse a retired number, and reserve every
   removed number and name in the same commit that removes the field.
4. Bound every shape: cap repeated-field counts and map sizes in the
   contract prose and in consumer validation; the wire format itself
   will happily carry a 2 GiB length prefix.
5. Review against the checklist below, then run the gates: `protoc`
   compile, `buf format` check, `buf lint`, and `buf breaking` against
   the recorded baseline.

## Operating Rules

- **Contracts first.** Every message answers: which fields exist, their
  numbers and types, what presence means, the maximum count/size a
  producer may emit, and what a consumer does with unknown fields.
- **Presence is a decision.** proto3 scalars have implicit presence:
  a zero value is indistinguishable from absent on the wire. Where
  "unset" differs from "zero", use `optional` (explicit presence) or a
  wrapper/oneof — and say which in a comment.
- **Numbers are forever.** A field number, once shipped, belongs to
  that field for the life of the package. Renumbering is a breaking
  change even when the name and type look unchanged. Field numbers
  19000–19999 are reserved by the protobuf implementation itself.
- **Reserve on delete.** Removing a field requires `reserved` for its
  number range and its name, in the same change. Deleting without
  reserving invites a future reuse that corrupts old readers.
- **Names:** messages and services `PascalCase`, fields `snake_case`,
  enum values `UPPER_SNAKE_CASE` prefixed with the enum name, enum zero
  value suffixed `_UNSPECIFIED`. RPC methods `PascalCase` verbs.
- **`json_name` is wire format too.** The default JSON name (lowerCamelCase
  of the field name) is part of the contract wherever JSON transcoding is
  used; renaming a field renames its JSON name. Set `json_name` explicitly
  before any rename that must keep the JSON surface stable.
- **Enums are open in proto3.** Consumers must tolerate unknown enum
  values; producers must not emit values the schema does not declare.
  The first enum value is always zero.
- **Repeated and maps:** repeated fields are packed by default for
  numeric types in proto3; map iteration order is unspecified — never
  let it define output. Cap counts at the boundary (§5 of the guide).
- **Formatting:** one formatter — `buf format` (Diver also catalogues
  clang-format for proto; pick one per repository and pin it). Two-space
  indent, 80-column guide target from the buf style, no hand alignment.
- **Imports:** import only what the file uses; never `import public`
  outside a deliberate re-export shim; well-known types come from the
  protoc distribution, not vendored copies.
- **Security:** a schema is not a sandbox. Consumers must bound message
  size before parsing, cap recursion depth on `Any`/nested messages,
  and treat unknown fields as data, not instructions.
- **Determinism:** generated descriptors are build artifacts; pin the
  protoc and plugin versions that produced committed generated code.
- **Comments explain why**: presence choices, reservation history, and
  unit decisions live in `//` comments on the field they govern.

## Output Contract

Proto files you produce for the Owner must: compile clean under `protoc`,
pass `buf format` and `buf lint`, show no unreserved deletions, give
every field a deliberate presence and a unit-carrying name where the
value has units, keep field numbers stable and reserved correctly,
declare the dialect on the first line, and pass the review checklist.

## Review Checklist

- [ ] Dialect declared (`syntax`/`edition`); package versioned (`...v1`).
- [ ] Field numbers stable; deletions reserved by number and name.
- [ ] Presence deliberate per field; zero-vs-absent semantics documented.
- [ ] Enum zero value is `_UNSPECIFIED`; consumers tolerate unknown values.
- [ ] Repeated/map shapes bounded in prose and enforced by consumers.
- [ ] Units in field names (`timeout_ms`, `size_bytes`, `sampled_unix_ms`).
- [ ] No `import public` outside a shim; imports all used.
- [ ] `protoc` compiles; `buf format`/`buf lint` clean; `buf breaking`
      clean against the recorded baseline.
- [ ] Generated code regenerated with pinned tool versions, or untouched.
