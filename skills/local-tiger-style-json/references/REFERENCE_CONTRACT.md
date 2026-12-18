# Tiger Style JSON — Reference Contract and Anti-Patterns

Detail for [TIGER_STYLE_JSON.md](TIGER_STYLE_JSON.md).

## Reference Contract

A minimal contract in this guide's style — a build receipt. The schema
asserts; the instance is canonical; the gate is a filter whose exit status
is the verdict.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://example.invalid/schemas/build-receipt/1",
  "title": "Build receipt, version 1",
  "type": "object",
  "additionalProperties": false,
  "required": ["artifact", "sha256", "size_bytes", "schema"],
  "properties": {
    "artifact":   { "type": "string", "minLength": 1, "maxLength": 256 },
    "schema":     { "const": "build-receipt/1" },
    "sha256":     { "type": "string", "pattern": "^[0-9a-f]{64}$" },
    "size_bytes": { "type": "integer", "minimum": 0, "maximum": 1073741824 },
    "signed_by":  { "type": ["string", "null"], "maxLength": 128 }
  }
}
```

```json
{
  "artifact": "dist/widget-1.4.2.tar.zst",
  "schema": "build-receipt/1",
  "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
  "signed_by": null,
  "size_bytes": 1048576
}
```

Note the deliberate choices, all reviewable against the main guide: closed
object; `size_bytes` bounded and unit-named; `signed_by` nullable *by
declaration* — `null` means "unsigned", while a missing key would violate
`required` only if listed — it is not, so absence means "signing not
applicable to this artifact class", and that distinction is the contract's
absence policy stated in its companion note. Keys in the instance are
sorted; the receipt's own digest, where one is needed, is computed over its
JCS form, never over "the file as emitted".

Gate filter (`filters/receipt-gate.jq`):

```jq
# Input: a build-receipt/1 document (schema-validated upstream).
# Output: true iff the artifact is signed or small enough to ship unsigned.
(.signed_by != null) or (.size_bytes <= 1048576)
```

Run as a gate: `jq -e -f filters/receipt-gate.jq receipt.json`.

## Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| Schema reverse-engineered from current output | Schema-first, written with the contract. |
| `value \|\| default` collapsing null/empty/false | Explicit missing/null/empty handling. |
| Money as `19.99` in a bare number | String decimal or integer minor units. |
| 64-bit IDs as JSON numbers | IDs as strings. |
| Parsing duplicates last-value-wins at a boundary | Duplicate rejection with a detecting parser. |
| `"sort keys and stringify"` before signing | JCS, RFC 8785. |
| Shell-interpolated jq filters | `-f` filter files + `--arg`/`--argjson`. |
| `jq -s` over unbounded input | Streaming / NDJSON. |
| JSON assembled by string concatenation | A serializer, always. |
| Hand-editing generated lockfiles/manifests | Regenerate via the owning tool. |
| `// TODO` comments in a `.json` file | The config lane's named dialect, openly. |
