# Tiger Style JSON — Arch Toolchain and Testing

Detail for [TIGER_STYLE_JSON.md](TIGER_STYLE_JSON.md).

## Arch Linux Development

Install and pin the toolchain from the project's environment, not from
memory:

```sh
# jq from the official repositories; record the exact version in the project.
sudo pacman -S jq
jq --version

# The language server (provides the vscode-json-language-server binary).
npm i -g vscode-langservers-extracted
```

Editor association (diver/Neovim): the schema governing a file is declared in
committed configuration, so the editor and CI enforce the same contract:

```lua
vim.lsp.config('jsonls', {
  settings = {
    json = {
      schemas = {
        { fileMatch = { 'receipt.json' },
          url = './schemas/build-receipt.schema.json' },
      },
      validate = { enable = true },
    },
  },
})
```

Everyday gates, run from the repository root:

```sh
# Grammar gate: parses, or fails the build. (jq empty = "no output, just validate".)
jq empty path/to/document.json

# Contract gate: schema validation with the project's pinned validator.
# (Example uses a Draft 2020-12 validator CLI; pin whichever the project chose.)
validate-json --schema schemas/build-receipt.schema.json receipt.json

# Filter gate: exit status carries the verdict.
jq -e -f filters/receipt-gate.jq receipt.json >/dev/null

# Canonical form for a stored artifact.
jq -S --indent 2 . draft.json > document.json
```

A second, *different* parser as a differential check in CI is cheap
insurance for wire-lane contracts — for example Python's standard library:
`python3 -m json.tool document.json >/dev/null` — remembering that this
parser accepts `NaN`/`Infinity` by default, which is itself one of the
differentials the check exists to teach.

## Testing

Tests split evenly, as everywhere in this family: half prove valid documents
flow; half prove hostile or malformed documents are rejected.

**Validation half:**

- Every schema-valid fixture validates; the shipped examples in the schema's
  documentation validate (a schema whose own `examples` fail is a lying
  contract).
- Canonical round-trip: parse → emit → parse → emit is byte-stable under the
  project's canonical form; JCS test vectors pass where JCS is used.
- Golden filters: each production jq filter produces its recorded output for
  its recorded input, in CI, with `-e` verdicts.
- NDJSON: a multi-line stream processes line-wise; the empty-line policy
  (see [DIALECTS_AND_STREAMS.md](DIALECTS_AND_STREAMS.md)) behaves as
  documented.

**Adversarial half — the standing corpus, run against every parser and
validator in the chain:**

- Duplicate keys (`{"a":1,"a":2}`) — rejected, not last-wins.
- Precision-loss integer `9007199254740993` and a 64-bit ID emitted as a
  number — rejected by the schema or caught in review.
- `1e400`, `NaN`, `Infinity`, `-Infinity` literals — rejected.
- Lone surrogate `"\ud800"` and an unpaired `\ud83d` in a pair context —
  handled per the declared policy, never silently re-emitted.
- Nesting one level past `MAX_DEPTH`, a document one byte past
  `MAX_DOCUMENT_BYTES`, an array one item past `MAX_ITEMS`.
- `__proto__` as a key, anywhere in the tree, for JS-bound contracts.
- A string value of `</script><script>alert(1)</script>` for embedded
  documents — the emitted bytes must contain `\u003c/script`.
- Trailing commas, comments, and single quotes in the strict lane — rejected
  (they belong to dialects, in their own lane).
- BOM-prefixed input, CRLF line endings in NDJSON, a final NDJSON line with
  no terminating newline (accept or reject — but decide, document, and test
  the decision).
- Missing vs `null` vs empty for every optional field — three fixtures,
  three declared behaviors.
- A `pattern` constraint fed a catastrophic-backtracking string.

Property tests over generated documents need bounded generators and recorded
failing examples, exactly as in the code guides — an unbounded generator
rediscovering the depth bound at 3 a.m. is not a test suite, it is a second
incident.
