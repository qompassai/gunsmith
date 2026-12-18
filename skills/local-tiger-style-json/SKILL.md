---
name: local-tiger-style-json
description: >
  Write or review JSON documents, schemas, and pipelines in the Owner's Tiger
  Style: safety-first standard treating JSON as a contract format (RFC 8259,
  I-JSON profile) with schema-first discipline, bounded parsing, and
  deterministic emission. Use when writing, regenerating, reviewing, or
  debugging JSON artifacts, JSON Schema, jq filters, NDJSON streams, config
  files, or lockfiles. Toolchain pairing: jsonls (vscode-json-language-server)
  for LSP with schema association, jq for terminal validation,
  canonicalization, and filters; no DAP - a data format has no debugger.
  Covers closed-object schemas on JSON Schema Draft 2020-12,
  missing-vs-null-vs-empty discipline, number precision limits (2^53, money as
  strings or minor units), duplicate-key rejection, JCS (RFC 8785)
  canonicalization for hashed or signed documents, parser-differential
  security, and half-adversarial test splits. Trigger keywords: JSON Schema,
  $schema, jq, canonical, JCS, NDJSON, JSONC, JSON5, duplicate keys, prototype
  pollution.
license: Apache-2.0
compatibility: >
  Requires jsonls (vscode-json-language-server, from the vscode-langservers-extracted package) for LSP and schema association, and jq 1.8+ for terminal validation, canonicalization, and filter work. Built for Neovim with the Owner's diver config (jsonls with committed schema associations; jq in the terminal); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: json
    lsp: jsonls
    formatter: jq
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style JSON

## Purpose

Apply the Owner's Tiger Style standard to JSON documents, schemas, and the
pipelines around them. Priority order, always: **Safety > Performance >
Developer Experience.** The full guide lives in
[references/TIGER_STYLE_JSON.md](references/TIGER_STYLE_JSON.md); this file
is the operational core. When the two disagree, the full guide wins. JSON
is a data format, so code-oriented rules from the language templates are
adapted to documents, schemas, and filters rather than copied or invented.

## Workflow

1. Declare the lane before touching a document: wire, config, or storage.
   Wire and storage lanes are strict RFC 8259 (I-JSON profile); the config
   lane may use a named dialect (JSONC/JSON5) only where its owning tool
   defines it. State the schema dialect — JSON Schema Draft 2020-12.
2. Lay out the contract: schema beside the data it governs, schemas closed
   with `additionalProperties: false`, generated artifacts carrying their
   schema name/version, record streams as NDJSON — never concatenated
   documents or close-at-the-end arrays.
3. Assert with the schema: write it before or with the producer, never
   fitted to current output. Validate in CI with a pinned validator;
   validation that cannot fail the build is a comment.
4. Bound everything with named constants: document bytes, nesting depth,
   object keys, array items, string length. A bound exceeded is a
   rejection, never a silent truncation.
5. Review against the checklist below before calling the document done.

## Operating Rules

- **Contracts first.** Every document answers: which fields exist, which
  are required, what each value may be, maximum size/depth, what absence
  means, and what a consumer does with violations.
- **Schema is the assertion system.** Draft pinned via `$schema`; formats
  asserted only if the validator is configured to assert them — under
  2020-12 `format` is an annotation by default. State which, and test it.
- **Absence discipline:** missing, `null`, and empty (`""`/`[]`/`{}`) are
  three distinct states. Producers omit optionals they have no value for;
  `null` appears only where the schema declares the field nullable;
  `false` and `0` are values, never absence.
- **Numbers:** interoperable range is IEEE 754 double; integers exact
  only to 2^53 − 1. IDs that can exceed that are strings. Money is a
  string decimal or integer minor units — never a bare float. Units ride
  in key names (`timeout_ms`, `size_bytes`).
- **Keys:** object names unique — duplicates are rejected, not resolved
  last-value-wins. One case convention per contract (`snake_case` by
  default); dangerous names (`__proto__`, `constructor`, `prototype`)
  are forbidden in JS-bound data.
- **Determinism:** stored artifacts are canonical — UTF-8, LF, one
  trailing newline, keys sorted (`jq -S`), 2-space indent. Where a hash
  or signature touches JSON, canonicalize with JCS (RFC 8785), never a
  hand-rolled sort-and-stringify.
- **jq discipline:** filters are code — nontrivial filters live in files
  (`-f`), reviewed and tested. Data enters via `--arg`/`--argjson`,
  never shell interpolation into filter text. Gates use `--exit-status`
  and the shell checks the status. `-r` output is text, not JSON.
- **Bounded memory:** no `--slurp` over input whose size the caller does
  not control; stream large documents (`--stream`) or design them as
  NDJSON, one schema-valid record per line.
- **Security:** the strictest parser in a chain validates at the
  boundary; downstream re-parses only bytes the boundary emitted. Never
  assemble JSON by string concatenation. JSON embedded in HTML escapes
  `<` so `</script>` cannot terminate the block. Schema `pattern`
  regexes are a denial-of-service surface — keep them simple or use
  `enum`.
- **Files:** replace atomically (temp file in the destination directory,
  validate, rename) so readers never observe a partial document.
  Secret-bearing JSON is `0600` and never committed. Generated artifacts
  (lockfiles, manifests) are written by their owning tool only.
- **Comments explain why** — and live in the schema (`description`,
  `$comment`) or its prose companion, never as smuggled keys in data.
  Strict JSON has no comments; hand-edited files that need them belong
  to the config lane's named dialect.

## Output Contract

JSON you produce for the Owner must: parse as strict RFC 8259 in its lane,
validate against a Draft 2020-12 schema with closed contract objects,
respect named bounds for bytes/depth/keys/items, encode absence exactly
as the schema declares, carry IDs as strings and money as string or
minor units, be canonically formatted when stored (sorted keys, 2-space
indent, trailing newline), and pass the review checklist.

## Review Checklist

- [ ] Lane declared; strict grammar on wire/storage, dialect named where used.
- [ ] Schema present, declares 2020-12 via `$schema`, objects closed.
- [ ] Bounds named (bytes, depth, keys, items, strings); violations reject.
- [ ] Missing vs `null` vs empty vs `false` handled as distinct states.
- [ ] No bare-float money; large IDs are strings; units in key names.
- [ ] Duplicate keys forbidden; boundary parser detects them where supported.
- [ ] Stored form canonical; JCS used wherever a hash/signature applies.
- [ ] jq filters in files, `--arg`-fed, gates run with `-e` and checked.
- [ ] Large inputs stream; embedded JSON escapes `</script>`; no string-built JSON.
