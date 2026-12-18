# Tiger Style JSON — Sources

Detail for [TIGER_STYLE_JSON.md](TIGER_STYLE_JSON.md). Format and tool
references reviewed 2026-10-14; use documentation matching your pinned
versions. Date-bound claims below (latest schema draft, current jq release)
are as of that review.

The supplied family guides (notably **TIGER_STYLE_PYTHON.md** and the Lua
template behind it) supply the guide's structure and engineering priorities;
format-specific rules are adapted, not mechanically renamed. Primary
conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

- **[J1]** RFC 8259, *The JavaScript Object Notation (JSON) Data Interchange
  Format* — the grammar; §4 on name uniqueness, §8 on string/surrogate
  interoperability, §12 of the I-JSON companion below.
  https://www.rfc-editor.org/rfc/rfc8259
- **[J2]** JSON Schema, *Specification* — "The current version is 2020-12"
  (as of the 2026-10-14 review); Core and Validation, published as
  draft-bhutton-json-schema-01 / draft-bhutton-json-schema-validation-01.
  The 2020-12 meta-schema URI is
  `https://json-schema.org/draft/2020-12/schema`.
  https://json-schema.org/specification
- **[J3]** RFC 8785, *JSON Canonicalization Scheme (JCS)* — canonical form
  built on I-JSON with deterministic property sorting.
  https://www.rfc-editor.org/rfc/rfc8785
- **[J4]** jq releases, jqlang/jq — 1.8.2 was the current release at review
  (security-fix patch over 1.8.1); the 1.8.0 limits and 1.8.2 fixes the guide
  relies on are stated in the main guide (§5, §11). Manual and downloads via
  https://jqlang.org.
  https://github.com/jqlang/jq/releases
- **[J5]** NDJSON Specification, version 1.0.0 — serialization and parsing
  rules quoted in [DIALECTS_AND_STREAMS.md](DIALECTS_AND_STREAMS.md).
  https://github.com/ndjson/ndjson-spec
- **[J6]** vscode-json-languageserver (Microsoft) — server capabilities for
  `json` and `jsonc` documents; JSONC described there as a VS Code–specific
  format. Distributed standalone in the `vscode-langservers-extracted` npm
  package; Neovim server name `jsonls`.
- **[J7]** JSON5, *JSON5 — JSON for Humans* — the JSON5 Data Interchange
  Format as an ECMAScript 5.1 superset of JSON, intended for human-authored
  files rather than machine-to-machine communication.
  https://github.com/json5/json5

Companion RFCs named in the guide: RFC 7493 (I-JSON), RFC 6901 (JSON
Pointer), RFC 6902 (JSON Patch), RFC 7386 (JSON Merge Patch) — same
publisher, https://www.rfc-editor.org/rfc/rfcNNNN.

The numeric bounds, naming choices, canonical-form profile, and example
contracts in the guide are the guide's policy choices, not claims that the
specifications mandate them.
