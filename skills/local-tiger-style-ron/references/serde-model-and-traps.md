# RON, the Serde Data Model, and Format Traps — Detail

Detail for `TIGER_STYLE_RON.md`: language-specific traps, serde-model
design consequences, and canonical form. Open when modelling a new
document type, debugging a shape mismatch, or setting up emission.

## Language-specific traps

- **The unit value `()` and unit structs** — a field remodeled from a
  struct to a unit silently changes every document's shape; the parse
  error is the lucky outcome.
- **Tuples vs lists** — serde maps fixed-size arrays to tuples and
  `Vec` to lists; `(800, 600)` and `[800, 600]` are different values
  for different types, and a document that picks wrong fails at parse
  — keep it that way; do not enable loader-side coercion.
- **Char vs one-character string** — `'e'` and `"e"` are different
  types in the model.
- **Numbers without a target** — parsing into `ron::Value` gives a
  `Number` that is `i64` or `f64`; a value too large for `i64` in a
  `Value` detour can lose the precision the real `u64` field would
  have kept. Another reason `Value` is not a loading strategy.
- **Raw strings** — `r#"..."#` is for values dense with escapes
  (regular expressions, Windows paths); in ordinary prose values it
  hides real newlines from reviewers. Policy: escaped ordinary
  strings by default, raw strings with a comment saying why.
- **`#![enable(...)]` lines** belong at the very top of the document,
  before the value, and are part of the document under review — a
  diff that adds one is a grammar change and is reviewed as one.

## RON and the Serde data model

RON supports the whole Serde data model, which is its reason to exist
next to JSON: enums with payloads, tuples, fixed arrays as tuples,
ranges, byte strings, chars, and `Option` as a first-class value
rather than a null convention. Design consequences:

- Model domain sum types as enums in Rust and let documents use them
  directly; do not flatten an enum into a `kind: "fast"` string plus
  conditionally-present fields — that rebuilds, badly, what the model
  already checks.
- Newtype wrappers (`struct UserId(u64)`) survive the round trip as
  `(123)` unless `unwrap_newtypes` is in force; decide per family
  whether the wrapper's explicitness in text is worth its verbosity —
  for IDs at trust boundaries it usually is.
- `ron::Value` mirrors the model without a schema: a tagged tree with
  `Number` as `i64`/`f64`. It is the right type for format tooling
  (converters, diff viewers, migrations) and the wrong type for
  application state, because every check the struct would have done
  at load becomes a runtime hope at use.

## Canonical form and diff review

Canonical form (main guide) keeps diffs legible. Beyond it: fields
emit in type-declaration order, and the reference configuration is
`PrettyConfig::new().struct_names(true)`, matching the
explicit-names default.

A change to a stored document then diffs as exactly the values that
changed. A diff that reformats untouched regions means the emitter
configuration moved or someone hand-formatted; both are findings
before the content is even read. Generators that emit documents write
through the same configuration object the tests assert against.
