# Parser Matrix, Consumers, and Repository Layout

Detail for [TIGER_STYLE_YAML.md](TIGER_STYLE_YAML.md). Open when choosing or
auditing a parser, when a document has several consumers with different
dialects, or when laying out a repository's YAML, schemas, and fixtures.

## Parser behavior matrix

Behavior to design against, not trivia — a snapshot reviewed 2026-10-14.
Verify your own parsers against the fixtures in
[reference-document-and-tests.md](reference-document-and-tests.md); library
defaults change.

| Behavior | PyYAML | go-yaml v3 | JS `yaml` (eemeli) | SnakeYAML / ruamel |
| --- | --- | --- | --- | --- |
| Scalar dialect | YAML 1.1 resolution (booleans incl. `on`/`off`, timestamps → `datetime`) | Core schema, close to 1.2 | Core schema by default (`version: '1.2'`) | SnakeYAML: 1.1 lineage; ruamel: 1.2-oriented |
| Duplicate keys | Silently accepted, last wins | Error when decoding into a value ("mapping key … already defined"); preserved in a raw `Node` tree | Rejected by default (`uniqueKeys: true`) | SnakeYAML historically lenient; ruamel rejects by default |
| Alias expansion | Unbounded by default | Unbounded by default | Capped (`maxAliasCount: 100`) | Varies |
| Comments on round-trip | Destroyed | Preserved in `Node` form | Preserved | ruamel preserves (its reason to exist) |

Tool versions reviewed for the guide: yamllint 1.38.0, yaml-language-server
1.25.0, kubeconform 0.7.0, actionlint 1.7.x, zizmor 1.30.x. Pin the versions
your own pipeline uses; documentation matching your pinned version wins over
this snapshot.

## Consumer compatibility

| Consumer | What it does with the document | Standing rule |
| --- | --- | --- |
| Plain text editor | Shows bytes; catches nothing | The gates run outside the editor. |
| yaml-language-server | Parses, applies the named schema, completes keys | The schema line is present and the schema is pinned. |
| GitHub (workflows) | Parses with Actions' own rules | The document also survives the repository's 1.1 tooling, or the tooling is fixed. |
| Kubernetes API server | Validates against its schemas, strictly | kubeconform first, pinned to the cluster version. |
| A general parser in CI | Resolves by its own dialect | The strictest consumer's reading governs the authored spelling. |

The shared contract remains understandable — and valid — under the strictest
consumer that reads it. No consumer is assumed to be lenient on the author's
behalf. The JavaScript `yaml` package's defaults (core schema, duplicate keys
rejected, alias count capped) are the dialect many readers will assume YAML
has; a document that only works under those defaults is not yet portable.

Markdown front matter is a YAML document read by the site generator's parser —
often a different dialect from the one your configuration uses, which is why an
unquoted date in front matter becomes a timestamp object and reorders a blog.
YAML examples embedded in a page are documents readers copy: fence them,
validate them like documents, and never embed unsanitized reader-supplied YAML
into a page as anything but text.

## Suggested repository layout

```text
repo/
  .yamllint.yaml               # the lint contract, shared by editor and CI
  config/
    app.yaml                   # hand-written documents
    schemas/
      app.schema.json          # their schemas, versioned with them
  .github/
    workflows/
      ci.yml                   # a document this guide reviews like any other
  manifests/
    production/                # generated: header present, never hand-edited
  tests/
    fixtures/
      yaml/
        valid/                 # golden documents with expected values
        invalid/               # adversarial fixtures, each with its verdict
```

Keep tool configuration, schema files, and fixtures under version control with
the documents they govern. Generated trees are excluded from hand review of
content but never from the gates: a generator's output is validated exactly
like an author's.
