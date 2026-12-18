# Tiger Style JSON — Dialects, Streams, Pointers, Media Types

Detail for [TIGER_STYLE_JSON.md](TIGER_STYLE_JSON.md). Source keys [J5]–[J7]
are in [SOURCES.md](SOURCES.md).

## Dialects — Related Formats, Separate Lanes

- **JSONC** is JSON with `//` and `/* */` comments (and, in common
  implementations, trailing commas). It is a VS Code–specific format, defined
  by Microsoft's tooling rather than a standards body — its own language
  server describes it as having no aspiration to be a common format. It is
  legitimate exactly where a tool defines it (editor settings,
  `tsconfig`-style files) and nowhere else by default. [J6]
- **JSON5** is a formal superset of JSON drawing on ECMAScript 5.1: unquoted
  identifier keys, single-quoted strings, trailing commas, comments,
  hexadecimal and signed numbers, `Infinity`/`NaN`. Its own project states
  it is for human-authored files and *not* intended for machine-to-machine
  communication. Config lane only, converted to strict JSON at the
  boundary. [J7]
- Neither dialect is ever accepted on the wire lane "because the parser
  tolerated it" — a tolerant parser at a boundary is how a config dialect
  becomes an unowned second grammar for the API.

## NDJSON — The Streaming Lane

- Format per the NDJSON specification (version 1.0.0): each line is one
  complete RFC 8259 JSON text followed by `\n`; UTF-8 throughout; the
  serialized text itself contains no newlines. Media type
  `application/x-ndjson`, extension `.ndjson`. [J5]
- Parsers must accept `\r\n` as well as `\n`; producers emit `\n` only.
- Empty lines: the specification permits parsers to ignore them if the
  behavior is documented and configurable. This guide's position: consumers
  **skip** empty lines, producers **never emit** them, and the choice is
  written into the stream's contract — an undocumented ignore-empty-lines
  default is how a truncated final record vanishes quietly.
- Every line validates against the record schema independently; a stream is
  a sequence of contracts, not one contract with newlines.
- jq processes NDJSON natively — each line is one input value — which is why
  NDJSON plus jq is this guide's default large-data pipeline, with
  `--slurp` forbidden over input whose size the caller does not control.

## Pointers and Patches

JSON Pointer (RFC 6901) is the addressing scheme for values inside a
document; JSON Patch (RFC 6902) and JSON Merge Patch (RFC 7386) are the
patch formats (see [OPERATIONS.md](OPERATIONS.md) for the Merge Patch
null-means-delete collision). Name the one a contract uses; "send a diff" is
not a specification.

## Media Types

`application/json` for documents; the `+json` suffix for contract-specific
types (e.g. `application/vnd.example.receipt+json`) when a contract is
stable enough to deserve one. Charset parameters on JSON media types are
noise — JSON is UTF-8 here — and producers do not emit them.
