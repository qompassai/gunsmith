---
name: local-tiger-style-yaml
description: >
  Write or review YAML documents in the Owner's Tiger Style: safety-first YAML standard with explicit schemas, disciplined quoting, bounded anchors, and deterministic structure. Use when writing, regenerating, refactoring, reviewing, or debugging YAML - especially GitHub Actions workflows, Kubernetes and Compose manifests, and application configuration. Toolchain pairing: yaml-language-server for LSP (schema-aware diagnostics and completion), yamlfmt for formatting (prettier where yamlfmt is not the stack), yamllint for linting; no debug adapter applies to a data format. Covers the YAML 1.2 core schema as the house dialect, schema validation as the assertion system, duplicate-key rejection, safe loaders only, Actions expression-injection discipline, and half-adversarial test splits. Trigger keywords: Norway problem, duplicate keys, anchors, merge keys, script injection, kubeconform, yamllint, safe_load. See references/TIGER_STYLE_YAML.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires YAML 1.2 tooling: yaml-language-server for LSP, a pinned formatter (yamlfmt, or prettier where that is the project's stack), and yamllint for linting. No DAP applies: YAML is data, and debugging happens in the program that consumes the document. Built for Neovim with the Owner's diver config (lsp/yaml_ls, formatters/yamlfmt, linters/yamllint); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: yaml
    lsp: yaml-language-server
    formatter: yamlfmt
    linter: yamllint
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style YAML

## Purpose

Apply the Owner's Tiger Style standard to YAML documents. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_YAML.md](references/TIGER_STYLE_YAML.md); this file is
the operational core. When the two disagree, the full guide wins. A YAML
document is a program whose interpreter is every parser that will ever read
it; write for the strictest consumer, not the most forgiving one.

## Workflow

1. Declare the dialect and the consumers up front: YAML 1.2 with the core
   schema is the house dialect. Name the parsers that will read the file
   (a YAML 1.1 parser anywhere in the chain makes the file bilingual, and
   it must survive both readings).
2. Lay the document out top-to-bottom: schema line, identity/metadata keys,
   bounded data, nothing executable. One purpose per file; split by
   consumer boundary, not by size alone.
3. Validate with the assertion system: yamllint for syntax and style, a
   schema (JSON Schema, or the consumer's own — kubeconform for
   Kubernetes) for semantics. An unvalidated document is an unasserted
   program; a document class without a schema gets one before it grows.
4. Bound everything with named limits: document bytes, keys per mapping,
   nesting depth, alias count, and the expanded size after alias
   resolution — the expanded document, not the file, is what a parser
   allocates.
5. Review against the checklist below before calling the document done.
6. Run the pinned toolchain per the guide's recipes: `yamllint --strict`,
   the formatter in check mode, and the schema gate for the document's
   class (actionlint and zizmor for workflows).

## Operating Rules

- **Contracts first.** Every document class answers: which keys are
  permitted, which are required, each value's type and range, the maximum
  document size and depth, and what the consumer does on rejection.
  The schema is that contract in executable form.
- **Quote anything that is not unmistakably a string.** A plain scalar
  that spells a boolean, a null, a number, a timestamp, or a YAML 1.1
  truthy token gets quotes: country codes (`"NO"`), versions (`"1.20"`,
  `"3.10"`), modes, identifiers with leading zeros. Quote keys on the
  same rule — under a 1.1 reading, the key `on` is the boolean `true`.
- **Absence discipline.** Key absent, key present with `null`, and key
  present with `""` are three different states. The schema states which
  ones a consumer accepts; never rely on a parser or a consumer treating
  them alike. Spell null as `null`, never `~` or an empty value, in
  house documents.
- **No duplicate keys.** The specification requires mapping keys to be
  unique; many parsers silently keep the last value instead of erroring.
  Treat a duplicate as a defect class of its own: rejected by the gate
  even where the project's parser tolerates it.
- **Anchors allowed, bounded, visible.** Anchors and aliases may reuse a
  block inside one document when the expansion stays small and the
  anchored block sits near its uses. Merge keys (`<<:`) are banned in
  hand-written documents: support varies by consumer, the merged result
  is invisible to a reviewer, and GitHub Actions rejects them outright.
- **Determinism.** Key order is policy, written down per document class
  (schema order, or alphabetical where no semantic order exists).
  LF endings, a final newline, and an emitter whose output is stable
  across runs, so a diff shows intent and nothing else.
- **Safe loaders only.** Untrusted or merely external YAML is loaded with
  a safe loader (`safe_load` and its equivalents) that constructs plain
  data only. Full/unsafe loaders and language-specific tags
  (`!!python/object`, `!ruby/object`, and kin) on input you did not
  write are remote code execution with extra steps.
- **Bounded expansion.** Nested anchors multiply: a small file can
  expand without limit (the billion-laughs shape). Consumers set an
  alias/expansion limit; authors keep anchor depth and fan-out small
  enough that the expanded document stays near the source size.
- **Formatting:** 2-space indent, spaces never tabs (tabs are illegal
  as YAML indentation), block style by default, flow style only for
  short leaf collections. One formatter, pinned — never two formatters
  in sequence, and never a load/dump round-trip as an editor: parsers
  that drop comments and reorder keys destroy information on every pass.
- **Names:** keys follow the consumer's own convention where it has one
  (Kubernetes API fields are camelCase because the API says so); house
  keys are `lower_snake_case` with units in the name (`timeout_seconds`,
  `size_mb`). Anchor names describe content (`&defaults`), never
  position (`&a`, `&x1`).
- **Comments explain why a value is what it is** — its source, its
  owner, when it expires. A comment that contradicts the value is a
  defect. Protect comments: only edit YAML with tools that preserve
  them, or the documentation silently evaporates.
- **Secrets never live in YAML.** No plaintext credentials, tokens, or
  keys in documents, including "temporary" ones. Consumers receive
  secrets from a secret store at runtime; Actions workflows reference
  `secrets.*` contexts and never echo them.
- **GitHub Actions is code.** Workflows get an explicit `permissions:`
  block (empty or read-only by default, widened per job), actions pinned
  to full-length commit SHAs, and no untrusted `${{ }}` expression
  interpolated into a `run:` step — route it through `env:` so the
  shell receives data, not source.

## Output Contract

YAML you produce for the Owner must: declare its dialect and schema, resolve
identically under the YAML 1.2 core schema and under every 1.1 parser
named as a consumer, carry no duplicate keys, quote every scalar whose
plain form could resolve to a non-string, stay within its class's size,
depth, and expansion bounds, load under a safe loader with no custom
tags, format clean under the one pinned formatter, lint clean under
`yamllint --strict`, and pass the review checklist.

## Review Checklist

- [ ] Dialect (YAML 1.2, core schema) and every consuming parser named.
- [ ] A schema exists for the document's class and the document passes it.
- [ ] Scalars that look like other types are quoted — values and keys.
- [ ] Absent vs `null` vs `""` deliberate per key, and stated in the schema.
- [ ] No duplicate keys; the gate would reject one even if the parser wouldn't.
- [ ] Anchors bounded and local; no merge keys in hand-written documents.
- [ ] Size, depth, and post-expansion bounds named and respected.
- [ ] Safe loader only; no custom tags; no secrets in the document.
- [ ] Key order follows the written policy; formatter output is stable.
- [ ] Actions files: permissions block present, actions SHA-pinned,
      untrusted expressions reach shells only through `env:`.
