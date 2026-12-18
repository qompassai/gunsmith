---
name: local-tiger-style-ron
description: >
  Write or review RON (Rusty Object Notation) documents and their Rust loaders
  in the Owner's Tiger Style: safety-first standard treating RON as a typed
  contract format for the Serde data model, with schema-first discipline,
  bounded parsing, and deterministic emission. Use when writing, regenerating,
  reviewing, or debugging .ron configuration files, game/engine data,
  fixtures, or the Rust code that loads them. Toolchain pairing: ron-lsp for
  LSP (diagnostics, hover, completion); no formatter is catalogued in Diver
  for RON - canonical formatting is the ron crate's PrettyConfig output; no
  DAP - a data format has no debugger. Covers explicit struct names and field
  names over positional guessing, missing-vs-None-vs-default discipline,
  extension flags (implicit_some, unwrap_newtypes) as named contract
  decisions, duplicate-key and trailing-content rejection, bounded input sizes
  and nesting depth, and half-adversarial test splits. Trigger keywords: RON,
  Rusty Object Notation, ron crate, PrettyConfig, implicit_some.
license: Apache-2.0
compatibility: >
  Requires ron-lsp (cargo install ron-lsp) for LSP support and a Rust toolchain with the ron crate (0.12) and serde for loader work. Built for Neovim with the Owner's diver config (lsp/ron_ls); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: ron
    lsp: ron-lsp
    formatter: not-configured
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style RON

## Purpose

Apply the Owner's Tiger Style standard to RON documents and the Rust code
that loads them. Priority order, always: **Safety > Performance >
Developer Experience.** The full guide lives in
[references/TIGER_STYLE_RON.md](references/TIGER_STYLE_RON.md); this
file is the operational core. When the two disagree, the full guide
wins. RON is a data format, so code-oriented rules from the language
templates are adapted to documents and their typed loaders rather than
copied or invented.

## Workflow

1. Declare the document's contract before editing it: which Rust type
   (struct/enum graph) it deserializes into, which `ron::Options` /
   extension flags apply, and its size and depth bounds. A .ron file
   without a named target type is an unowned format.
2. Lay out the document: struct names written explicitly, one field per
   line in the struct's declaration order, comments carrying the *why*
   (RON permits `//` and `/* */` — use them for rationale, never for
   commented-out values that should be deleted).
3. Assert with the type: the serde-derived struct is the schema. Add
   `#[serde(deny_unknown_fields)]` at trust boundaries so a typo'd key
   is a parse error, not silently dropped data.
4. Bound everything with named constants: document bytes before read,
   nesting depth, map keys, list items, string length. A bound exceeded
   is a rejection, never a silent truncation.
5. Review against the checklist below before calling the document done.

## Operating Rules

- **Contracts first.** Every document answers: target type, required vs
  defaulted fields, what each value may be, maximum size/depth, what
  absence means, and what the loader does with violations.
- **The type is the assertion system.** Load through serde derive into
  named structs; never load a config into `ron::Value` and index it by
  string at runtime — that moves schema errors from load time to use
  time. `Value` is for tools and migrations, not application config.
- **Absence discipline:** a missing field, an explicit `None`, and a
  serde default are three distinct states. Producers write `None`
  explicitly where the field is present in the schema; defaults are
  declared in Rust (`#[serde(default)]`), reviewed like code, and never
  smuggled in by the `implicit_some` extension without naming that
  decision in the document header.
- **Extensions are contract decisions.** `implicit_some`,
  `unwrap_newtypes`, `unwrap_variant_newtypes`, and
  `explicit_struct_names` change what text is legal. Enable them only
  through a shared `Options` value the whole loader uses, and pin the
  same flags in tests; a document valid under one flag set and invalid
  under another is a defect.
- **Numbers:** RON integers are decimal/`0x`/`0b`/`0o` literals parsed
  into the target field's Rust type — overflow is a parse error, so
  declare the field type as wide as the domain (IDs that can grow are
  `u64` or strings, never `u32` by habit). Floats are IEEE 754; `inf`,
  `NaN` are representable in RON — reject them at the boundary where
  ordering or money is involved; money is integer minor units.
- **Keys:** map keys in a document must be unique; the loader's target
  should make duplicates visible (deserialize into a map type that
  errors, or validate) rather than inherit last-value-wins silently.
  Field order in structs is documentation: keep it stable and sorted
  where the type allows.
- **Determinism:** stored artifacts are canonical — emitted by
  `PrettyConfig` with a pinned configuration (struct names, indent,
  separator choices), UTF-8, LF endings, one trailing newline. Two runs
  of the writer produce byte-identical files; diffs in review are real.
- **Bounded parsing:** cap bytes before `from_str`, set the depth bound
  explicitly with `Options::with_recursion_limit` (the crate default is
  `Some(128)` — keep it or lower it, never disable it), and treat
  `SpannedError` position (line/column)
  as the user-facing diagnostic — surface it, never replace it with a
  bare "invalid config".
- **Security:** RON is not a code format, but a hostile document is
  still hostile input: deeply nested or gigantic documents are a
  denial-of-service surface, duplicate struct fields and unknown
  extensions are rejected, and a loader never follows paths or URLs a
  document names without its own validation (RON has no include
  mechanism — do not build one from string fields).
- **Files:** replace atomically (temp file in the destination
  directory, validate by parsing, rename) so readers never observe a
  partial document. Secret-bearing .ron files are `0600` and never
  committed. Generated .ron is written by its owning tool only.

## Output Contract

RON you produce for the Owner must: name its target Rust type and extension
flags, parse under the pinned `ron` crate version with
`deny_unknown_fields` at trust boundaries, respect named bounds for
bytes/depth/keys/items, encode absence exactly as the type declares,
carry large IDs in wide types or strings and money in minor units, be
canonically formatted when stored (pinned PrettyConfig, sorted/stable
field order, trailing newline), and pass the review checklist.

## Review Checklist

- [ ] Target type named; extension flags declared and shared by loader and tests.
- [ ] `deny_unknown_fields` at trust boundaries; no runtime `Value` indexing for config.
- [ ] Bounds named (bytes, depth, keys, items, strings); violations reject loudly.
- [ ] Missing vs `None` vs serde default handled as distinct states.
- [ ] No bare-float money; large IDs in `u64`/strings; units in field names.
- [ ] Duplicate keys impossible or detected; trailing content after the value rejected.
- [ ] Stored form canonical (pinned PrettyConfig); round-trip test passes.
- [ ] Errors surface `SpannedError` line/column; file replacement is atomic.
