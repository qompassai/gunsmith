---
name: local-tiger-style-toml
description: >
  Write or review TOML documents and the loaders that consume them in the Owner's Tiger Style: safety-first standard treating TOML as a contract format (spec v1.0.0 baseline; v1.1.0 syntax only where every consumer is verified) with schema-first discipline, bounded parsing, and deterministic emission. Use when writing, regenerating, reviewing, or debugging TOML configuration files, Cargo and tool configuration, taplo setup, or TOML-generating pipelines. Toolchain pairing: taplo for LSP (diagnostics, schema association), taplo for formatting (taplo fmt) and validation (taplo lint); no DAP - a data format has no debugger. Covers absence-is-omission discipline (TOML has no null), dotted-key and table-definition traps, datetime kind discipline, 64-bit integer and float precision limits, and half-adversarial test splits. Trigger keywords: TOML, taplo, Cargo.toml, dotted keys, inline table, datetime, config file. See references/TIGER_STYLE_TOML.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires taplo 0.10+ for LSP, formatting, and lint gates (verified: taplo 0.10.0 on the reference machine, 2026-10-17). Built for Neovim with the Owner's diver config (lsp/taplo_ls, formatters/taplo, config/lang/toml module); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: toml
    lsp: taplo
    formatter: taplo
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style TOML

## Purpose

Apply the Owner's Tiger Style standard to TOML documents, their schemas, and
the loaders that consume them. Priority order, always: **Safety >
Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_TOML.md](references/TIGER_STYLE_TOML.md); this
file is the operational core. When the two disagree, the full guide
wins. TOML is a configuration format, so code-oriented rules from the
language templates are adapted to documents, keys, and loaders rather
than copied or invented.

## Workflow

1. Declare the lane before touching a document: hand-edited
   configuration, tool-owned configuration (Cargo.toml, taplo.toml,
   pyproject.toml), or generated output. State the spec baseline —
   TOML v1.0.0 — and name any v1.1.0 syntax the document uses, with the
   consumers that were verified to accept it.
2. Lay out the contract: the owning schema (JSON Schema, the tool's own
   documentation, or the loader's types) beside the document; tables
   grouped by subject; keys alphabetical inside a table where the
   owning tool does not prescribe an order.
3. Assert with validation, because TOML cannot assert: the document
   passes `taplo lint` (syntax and schema association) and the
   consumer's own schema or typed loader before it is treated as
   configuration. Validation that cannot fail the build is a comment.
4. Bound everything with named constants on the *loader* side:
   document bytes, table count, key count, string length, array items.
   A bound exceeded is a rejection, never a silent truncation.
5. Review against the checklist below before calling the document done.

## Operating Rules

- **Contracts first.** Every document answers: which tables and keys
  exist, what each value may be, maximum size, what absence means, and
  what the consumer does with unknown keys (reject or ignore — decided,
  not discovered).
- **Absence is omission.** TOML has no `null`. A key with no value is
  left out entirely; a commented-out key is documentation, never a
  value. Empty string, empty array, and empty table are present values
  with their own meanings — never stand-ins for "unset".
- **One definition per key.** Duplicate keys are spec-illegal, and so
  is defining a table twice or extending a table defined by dotted
  keys. Structure documents so each table is defined exactly once, by
  its header; dotted keys are for small leaf groups only.
- **Types are the contract.** Strings quoted (basic strings for
  escapes, literal strings for paths and regexes), integers decimal
  unless the base is the meaning (ports and counts never wear `0x`),
  booleans real booleans. A string that "looks like a number" is a
  string, and the loader must not rescue it by parsing.
- **Numbers:** integers are signed 64-bit — IDs that can exceed that,
  or that must round-trip exactly, are strings. Floats are IEEE 754
  doubles; money is a string decimal or integer minor units, never a
  bare float. Units ride in key names (`timeout_ms`, `budget_mib`).
- **Datetimes carry their kind.** Prefer offset date-times
  (`2026-10-01T00:00:00Z`) for anything that crosses machines; local
  date-times and local times are for wall-clock schedules only, and
  the key name or a comment says which. Never mix kinds in one field
  across environments.
- **Arrays are homogeneous by policy** even though the spec permits
  mixed types: one element type per array, enforced by the schema.
  Nested arrays and arrays of inline tables are data modelling smells
  in configuration — use `[[table]]` arrays of tables instead.
- **Formatting is taplo's.** One `taplo.toml` (or `.taplo.toml`) per
  repository with the project's formatter options pinned
  (`column_width = 100` for this family, `reorder_keys = false` —
  order is authored, not machine-imposed). Gates run
  `taplo fmt --check` and `taplo lint`; hand-formatting that fights
  taplo is a defect.
- **Determinism:** generated TOML is emitted by a real serializer, keys
  in the schema's declared order, LF endings, one trailing newline.
  Never assemble TOML by string concatenation or template interpolation
  of unescaped values.
- **Security:** a TOML file is input, not code — but loaders treat it
  as hostile until validated: bounded size before parse, no
  environment-variable interpolation surprises (TOML has none; tools
  that add it own that risk), secrets in files are `0600` and never
  committed with real values.
- **Comments explain why**: the range a value must stay in, the
  incident that chose the default, the consumer that reads the key.
  Comments never carry configuration meaning (see absence, above).

## Output Contract

TOML you produce for the Owner must: parse as TOML v1.0.0 (v1.1.0 syntax
only where named and verified), define every key exactly once, encode
absence by omission, carry IDs as strings and money as string or minor
units, keep arrays homogeneous, pass `taplo fmt --check` under the
project's pinned taplo config and `taplo lint` clean, and pass the
review checklist.

## Review Checklist

- [ ] Lane and spec baseline declared; any v1.1.0 syntax named with its verified consumers.
- [ ] Owning schema identified; unknown-key behaviour decided (reject or ignore).
- [ ] Bounds named on the loader (bytes, tables, keys, strings, array items).
- [ ] Absence is omission; no commented-out keys carrying meaning; no null stand-ins.
- [ ] Every key defined once; tables defined once, by header; dotted keys leaf-only.
- [ ] Datetimes kind-disciplined; integers within 64-bit; money never a bare float.
- [ ] Arrays homogeneous; arrays of tables preferred over nested inline tables.
- [ ] `taplo fmt --check` (pinned project config) and `taplo lint` both pass.
