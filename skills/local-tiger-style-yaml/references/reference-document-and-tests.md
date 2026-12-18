# Reference Document, Rejected Cases, and Test Fixtures

Detail for [TIGER_STYLE_YAML.md](TIGER_STYLE_YAML.md). Open when writing a
schema for a new document class, or when building the validation/adversarial
fixture set for a YAML pipeline.

## Reference document

A worker's configuration, deliberately seeded with the scalar traps in their
disarmed (quoted) form:

```yaml
# yaml-language-server: $schema=./schemas/worker.schema.json
worker:
  name: indexer
  replicas: 3
  timeout_seconds: 30
  regions:
    - "NO"
    - "SE"
  release: "1.20"
  features:
    cache: true
    experimental_search: false
```

Its schema (excerpt) is the contract in executable form:

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": ["worker"],
  "properties": {
    "worker": {
      "type": "object",
      "additionalProperties": false,
      "required": ["name", "replicas", "timeout_seconds"],
      "properties": {
        "name": { "type": "string", "minLength": 1 },
        "replicas": { "type": "integer", "minimum": 1, "maximum": 16 },
        "timeout_seconds": { "type": "integer", "minimum": 1, "maximum": 300 },
        "regions": {
          "type": "array",
          "items": { "type": "string", "pattern": "^[A-Z]{2}$" },
          "uniqueItems": true
        },
        "release": { "type": "string" },
        "features": { "type": "object", "additionalProperties": { "type": "boolean" } }
      }
    }
  }
}
```

Validation walks the document once: the cost is O(E) in expanded nodes E, and
E is bounded before validation starts, so the schema's cost is bounded by
policy rather than by the author's restraint. The accepted case is the
document above — note that its correctness is dialect-dependent:
`regions[0]` is the string `"NO"` because it is quoted, under both readings.

Rejected cases, each naming its gate:

- `regions: [NO, SE]` — under a 1.1-reading consumer the first element
  arrives as the boolean `false`; the schema's `type: string` rejects it.
  (Under a pure 1.2 reading it would pass — which is why the author names
  the consumers, and the strictest reading governs.)
- `release: 1.20` unquoted — arrives as the number 1.2; schema type error.
- A second `replicas:` key — duplicate-key error at the lint/loader gate,
  before the schema runs.
- `replicas: 64` — schema range error.
- `replica_count: 3` (a plausible typo) — `additionalProperties` error;
  without that keyword the consumer would have silently ignored it.
- An anchor-bomb variant of `features` — loader expansion bound.
- Any `!!custom` tag — loader rejection.

This is a deliberately small reference for dialect, quoting, and validation
contracts; it does not by itself demonstrate the Actions or filesystem
policies in the main guide.

## Test fixtures

A fixture without an expected verdict recorded beside it is a wish, not a
test.

**Validation half** — the pipeline accepts what it should:

- Golden documents per class lint clean, validate against their schema, and
  parse to the *expected values* — assert the resolved types (`regions[0]`
  is the string `"NO"`, `release` is the string `"1.20"`), not merely that
  parsing succeeded.
- Round-trip stability: format → format is a no-op; parse → emit → parse
  yields an equal value, with comments intact where the class requires them.
- The reference document and its cases above pass.

**Adversarial half** — the pipeline rejects what it must:

- **Type-confusion scalars**: the main guide's quoting table as data *and*
  as keys — unquoted `NO`, `on`, `y`, `0644`, `1:30`, an unquoted date,
  `1.20` as a version — each must fail the schema or the quoting gate.
- **Duplicate keys** at several depths; the gate must reject them even when
  run with the project's most lenient parser.
- **Tab indentation**, mixed indentation, and a document whose only defect
  is invisible in a normal editor.
- **An anchor bomb** (nested anchors) sized to exceed the expansion bound;
  the loader must reject it on the bound, not by running out of memory.
- **An unsafe-tag document** (`!!python/object`-style construction, and a
  benign-looking custom tag) fed to every loader the project ships;
  construction of anything but plain data is a failure.
- **A multi-document stream** fed to a single-document consumer, which must
  error rather than silently read document one.
- **A merge-key document** for any class where merge keys are banned.
- **Actions fixtures**: a workflow with an untrusted expression in `run:`,
  one with a tag-pinned action, one with no `permissions:` block — zizmor
  or actionlint MUST flag each; an auditor that passes these fixtures is
  not configured, whatever its exit code says on clean files.

Property-style tests (random scalar spellings resolved against the
core-schema table) use bounded generators and recorded seeds.
