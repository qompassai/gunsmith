<!-- TIGER_STYLE_YAML.md — Independent language adaptation; no active scripts. -->
# Tiger Style for YAML

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** YAML 1.2.2 core schema; 1.1 parsers are a foreign
dialect, named wherever one consumes
**Line-width review target:** 100 columns, subject to formatter
**Document review threshold:** ~300 hand-written lines — split or generate
**Platform emphasis:** Arch Linux; Actions and Kubernetes first-class

Independent adaptation of TigerBeetle's Tiger Style and **Tiger Style for
Lua, version 1.0** — not an official TigerBeetle standard. The hierarchy:
correctness, invariants, resource bounds, and authority boundaries first;
predictable resource use and measured costs second; readable, reviewable,
testable, maintainable third.
**MUST** is a safety requirement; **SHOULD** a default changeable for a
documented reason. Language facts and project policy are separate; the width
and size thresholds are review aids — never damage formatter output for one.

A document's interpreter is every parser that will ever read it; it should
reveal permitted keys, value types, failure outcomes, maximum size, and
consumers. Parsing is the weakest check, as compiling is for code. Pipeline
per class: **author → lint → safe parse → schema validation → validated
value → consumer**; rejection means the consumer never sees it.

## 1. Dialect: YAML 1.2 core, written to survive 1.1

Under the core schema a plain (unquoted) scalar resolves to exactly one of:

- **null:** the empty scalar, `~`, `null`, `Null`, `NULL`
- **bool:** `true`, `True`, `TRUE`, `false`, `False`, `FALSE` — nothing else
- **int:** decimal (leading zeros allowed, still decimal), `0o` octal, `0x` hex
- **float:** decimal forms with optional exponent, plus `.inf`, `-.inf`, `.nan`
- **str:** everything else

JSON is a subset of YAML 1.2. But YAML 1.1 parsers are widely deployed
(PyYAML the common case), adding `y`/`n`/`yes`/`no`/`on`/`off` booleans,
leading-zero octal, binary literals, digit underscores, sexagesimal numbers,
and implicit timestamps. A document read by both is bilingual and MUST
survive both readings. Declare per repository/class: dialect, consuming
programs and parsers, schema. No debug adapter applies. Per-parser behavior:
detail files.

Canonical failure, the **Norway problem**: ISO code `NO` resolves to
`false` under 1.1 — Norway leaves the dataset, counts go wrong, no error.
Layered defense: write 1.2, quote type-ambiguous scalars, schema-check the
result (`type: string` rejects that `false`).

| Plain scalar | YAML 1.2 core | YAML 1.1 | House rule |
| --- | --- | --- | --- |
| `NO`, `SE`, `DE` | string | `NO` → `false` | Quote country codes. |
| `on`, `off`, `yes`, `no`, `y`, `n` | string | boolean | Quote when a string is meant; booleans are `true`/`false`. |
| `1.20`, `3.10` | float (1.2, 3.1) | float | Quote version strings, always. |
| `0644` | int 644 (decimal) | int 420 (octal) | Quote file modes, or write documented strings. |
| `1:30` | string | int 90 (sexagesimal) | Quote times and ratios. |
| `2026-10-14` | string | timestamp object | Quote dates that must stay strings. |
| `1_000` | string | int 1000 | Never grouped digits in house YAML. |
| `.inf`, `.nan` | float | float | Only where the schema permits non-finite values. |

Keys likewise: 1.1 reads key `on` as `true` (the Actions trigger — GitHub
copes, Python tooling does not). Quote any key resolving non-string under
either dialect, identifier-numbers (account numbers, leading-zero build
numbers), and values beginning with indicator characters (`* & ! | > % @`
`` ` ``), e.g. `"*"`.

## 2. Layout, shapes, and absence

One purpose per file; split by consumer boundary (workflow, application,
environment class), not arbitrary size. Generated YAML is separate from
hand-written, under a generated-by header naming generator and reproducing
command — never mixed, or regeneration deletes hand edits. Choose `.yaml` or
`.yml` once per repository.

Top to bottom: schema line where the class has one
(`# yaml-language-server: $schema=<path or URL>`, a working toolchain part);
`---` for multi-document streams and where convention requires; identity/
metadata before payload; data in the class's key order (§7). Block style by
default; flow style only for short one-line leaf collections with no nested
collections. Deep nesting is a long function: name an intermediate mapping,
split, or generate. Chomping is deliberate — `|` keeps one trailing newline,
`|-` strips, `|+` keeps all, and a shell/checksum/template may detect the
difference. Folded `>` rewrites newlines to spaces; never load-bearing
whitespace.

Mappings are records, sequences ordered lists, chosen by meaning. House keys
are strings; complex keys are banned hand-written. Keep a class's key set
stable — a one-instance key is a documented extension or a typo, and
`additionalProperties: false` tells them apart. Sequences of mappings want
consistent element keys. No set type: sequence plus schema uniqueness.

Absent, `null`, `""`, `false`, `0` are five states, none interchangeable;
the schema states which each key permits and means, and consumers MUST NOT
treat "falsy" as "missing." Write `null`, never `~` or empty. Where omission
vs `null` differ ("inherit" vs "disable"), comment it at the key and schema.

## 3. Validation is the assertion system; errors fail closed

Three layers, in the order a document meets them:

1. **Lint (yamllint).** Syntax, indentation, duplicate-key and truthy-scalar
   rules. MUST run clean under `--strict` (warnings fail) before commit.
2. **Schema (JSON Schema or the consumer's own).** Permitted/required keys,
   types, ranges, enumerations — catches the wrong-typed scalar, the unknown
   key a consumer would silently ignore, the missing key it would default.
3. **Consumer.** The loading program validates again at its own boundary; a
   CI gate is evidence, not a runtime trust boundary, because files reach
   consumers by more paths than CI.

No schema = a public function without a contract; write it before a second
consumer. Kubernetes gate: kubeconform vs cluster version; Actions:
actionlint + zizmor (§8). Failures stay distinct — parse (file+line), lint
(gate; never "committed with warnings"), schema (whole document, key path
named), consumer (its contract). Silent fallback on parse error converts a
typo into a configuration change; a fallback must be a reviewed document,
explicitly chosen and logged. Never partially apply or "fix up" a rejection.

## 4. Bound everything, especially expansion

Parsers allocate what the document tells them to — bound the document, its
structure, and its size after alias resolution:

| Resource | Example policy | Exhaustion |
| --- | --- | --- |
| Document bytes | 256 KiB hand-written; 1 MiB generated | Reject before parsing |
| Documents per stream | Declared per class (often 1) | Reject the stream |
| Keys per mapping | 128 | Reject; split |
| Nesting depth | 20 | Reject the structure |
| Aliases | 100 total; fan-out ≤ 10 | Reject before expansion |
| Expanded size | ≤ 10× source, absolute cap | Reject before consumer allocates |
| Scalar length | 8 KiB plain; longer is block scalar/file | Reject or restructure |

Examples, not defaults — derive from the consumer's budget. (JS `yaml` caps
`maxAliasCount` at 100 by default for this reason.) Streaming does not bound
total consumption; collecting a stream restores full allocation. Bound
compressed input on expanded size too. Model: fan-out *b*, anchor depth *d*
expands to ≈*b^d* nodes (9⁹ ≈ 3.9×10⁸ leaves in a few dozen lines), so
admission is `expanded_bytes ≤ min(RATIO_MAX × source_bytes,
EXPANDED_BYTES_MAX)`, parser-enforced during resolution. Working set is a
small multiple of expanded nodes, never source size; these are checkable
budgets, not guarantees.

Parsing is rarely the bottleneck — measure with real files. Costs that bite:
schema re-walked per consumer, N consumers parsing one file, generated
documents past unmeasured bounds. Parse once at startup, validate, keep,
re-read on explicit signal; hot reload means atomic swap, old value kept on
rejection, reload logged. Gate-full/consumer-cheap validation splits are
measured decisions; record the numbers.

## 5. Reuse: anchors, generators, templates — documents stay data

**Anchors** reuse inside one document: alias references an earlier anchor
only, never across `---`, anchor near its uses (200 lines away is a goto),
names describe content (`&defaults`), never position. **Generators** beat a
template pasted forty times — real language, tests, types, golden files.
**Templating layers** (Helm, Kustomize, reusable workflows, composite
actions) earn complexity only when variation is real; rendered output is
what gates validate. Needing a conditional, loop, or arithmetic means the
logic belongs in consumer or generator, not smuggled into data.

**Merge keys (`<<:`) are banned hand-written:** a 1.1 feature, not 1.2 core;
uneven support (Actions rejects them), invisible result, edits change
consumers who cannot see them. Repetition is greppable; inheritance is not.
Exceptions: a known-merging consumer with gated rendered output (Compose
`x-` idiom) and tested generators.

**Duplicate keys are an error class.** The spec requires unique keys; where
the parser is lenient (PyYAML keeps the last silently), the gate checks —
yamllint `key-duplicates`, strict-loader test, or second parser. Duplicates
resolve differently per consumer and make meaning parser-dependent.

**Multi-document streams are explicit:** `---`-separated, count declared,
consumer states all/by-index/first-only — first-only is silent truncation,
banned unless the class is single-document and the loader errors on a
second. Validate every document (Kubernetes' model). Scope is blast radius:
workflow-level Actions values reach every job, job-level every step — set
`env`/`permissions` narrowest-correct; shared-defaults keys are globals.

## 6. State and security

A committed file is state; most YAML incidents are state incidents. One owner
per file, other writers through that owner; environment values injected at
deploy from the environment's source of truth, not edited in per environment.
Changes are proposed as new complete documents, gated, then applied — partial
multi-document application is documented as such or not done. Generated and
rendered/debug output is bounded, labeled with its inputs, deleted by policy,
never hand-patched. Full treatment in the detail files; binding rules:

- **Unsafe loaders are code execution** (`!!python/object` and kin; PyYAML
  `yaml.load` on untrusted data "is as powerful as pickle.load", loader
  argument mandatory since 6.0). Safe loader, plain data only, custom tags
  rejected not ignored; `FullLoader` is not a middle ground.
- **Anchor bombs** (§4 bound, parser-enforced, bomb fixture) and
  **validator/consumer disagreement** (one dialect, duplicates rejected,
  same parser family at gate and production) are the format's exploit shapes.
- **No secrets in YAML**, any environment including CI; `secrets.*`
  referenced, never printed; a manifest repo is not a secret store.
- **Path values are an injection surface** (containment policy; `../` is
  still `../`); includes follow the document's directory and never resolve
  outside the trusted tree undeliberately. Write temp-then-rename in the
  destination directory; credential-capable files `0600`; symlink policy
  stated. Embedded scripts are code — values pass as argv/env/files, never
  interpolated source. Shared YAML: one writer or a format-aware merge with
  a checked version/checksum; last-writer-wins is data loss.

## 7. Naming, formatting, comments, determinism

Consumer conventions win (Kubernetes `camelCase` is the API's; renaming is a
bug). House keys are `lower_snake_case`, units in the name
(`timeout_seconds`, `memory_limit_mb`) — never a bare `timeout` whose unit
lives in a wiki, except consumer quantity syntax (`512Mi`), quoted when it
could resolve as something else. Where conventions meet, keep yours
consistent within the file and say which convention owns which keys. Filenames `kebab-case`, purpose and consumer:
`deploy-production.yaml`, not `config2.yaml`.

Two spaces, never tabs (illegal indentation, error naming a line identical
to its neighbors). Sequence-indent policy chosen once per repository,
enforced by config. One pinned formatter, never two in sequence: yamlfmt in
this estate's editor (diver's `formatters/yamlfmt`); prettier on JS stacks
with print width explicit (default 80). yamllint reports, never rewrites;
keep its config and the formatter's in agreement. CI formatter check is
idempotent.

**Round-tripping is not editing:** load-and-dump rewrites order and
spellings and destroys comments in any non-preserving parser (PyYAML drops
all). Mechanical edits use ruamel.yaml or mikefarah `yq` v4 (not the
jq-wrapper `yq`), verified by a diff of only intended lines. Such parsers
hold tokens plus value — right for editors, wrong for hot loading paths.

Comments are the documentation: why, whose decision, source, expiry;
non-obvious values, deliberate exceptions, incident-born bounds. A comment
contradicting its value is a defect of equal urgency. Schema line and
generated-by header are structural comments (§2).

Determinism: same input, same bytes. Key order is written policy — schema
order where natural, alphabetical otherwise; emitters preserve or sort,
never hash order. Canonical spellings (lowercase `true`/`false`/`null`,
plain decimals, quoted dates), UTF-8, LF, one trailing newline, no trailing
whitespace — so every diff line is a decision.

## 8. Consumers: GitHub Actions, Kubernetes, Compose

A workflow file is a program with a hostile input surface. Full treatment in
the detail files; the rules that bind every workflow:

- **Expression injection:** `${{ }}` is substituted into `run:` as text
  before the shell runs, so outsider-controlled contexts (issue/PR title,
  branch name, commit message) become shell code. Untrusted expressions never
  appear inside `run:` — bind them in the step's `env:` and reference the
  quoted shell variable, so the value arrives as data.
- **Permissions declared, never inherited:** top-level `permissions: {}`
  or `contents: read`, widened per job one scope at a time with the reason
  in a comment. No block means the repository default token — read-only for
  repositories created since 2023, permissive on many older ones; audit it.
- **Pin actions to full-length commit SHAs** with a version comment; tags
  move (CVE-2025-30066, a re-pointed tag, 2025). Dependabot keeps pins
  current, reviewed. Same pinning for images and remote includes.
- **`pull_request_target` / `workflow_run` are privileged** (base secrets
  and token): executing PR code under them is the "pwn request." Safe shapes
  are label-gated, code-free, or two-phase with data-only artifacts.
- **Anchors** work in GitHub.com workflows since 18 September 2025; merge
  keys remain rejected, and tooling/GitHub Enterprise Server trail — keep
  anchors inside one file within §4 bounds, reusable workflows/composite
  actions across jobs, and quote `"on":` where Python tooling parses the file.
- **zizmor and actionlint run in CI** (zizmor `--offline` locally); deploy
  workflows serialize with a `concurrency` group.

Kubernetes manifests validate offline with kubeconform `-strict` against the
target cluster version before applying anywhere — the API server is the
second gate. Quantities (`500m`, `512Mi`) are unit-carrying strings; quote
when a spelling could resolve as a number. Compose: the specification is the
schema, `x-` anchors are the sanctioned exception, and review signs off the
`docker compose config` rendered output, not the source.

## 9. Dependencies and toolchain

Dependencies are parsers, schemas, and every program a document names. Pin
parsers/tools — an upgrade is a dialect change whatever the release notes
call it. Pin and vendor gate schemas; a remotely fetched schema is a network
dependency with availability/integrity stories (kubeconform local locations
exist for this reason).

On Arch: supported installation, coherent full-system updates, no partial
upgrades. Prefer distribution packages where they meet the toolchain
contract; pin project tool versions separately when the rolling distribution
moves past it. Review AUR `PKGBUILD`s, sources, and checksums. Build and run
as an ordinary user; never `sudo` a project package manager. Validation
recipes (not install scripts), from the repository root, gates in order:

```sh
yamllint --version
yamllint --strict -c .yamllint.yaml .
kubeconform -kubernetes-version <pinned-version> -strict -summary manifests/
actionlint .github/workflows/
zizmor --offline .github/workflows/
```

Record tool versions in CI logs with environment values redacted. If the
formatter and yamllint disagree, fix the configurations — never suppress one
tool's output to end the argument.

## 10. Testing and review

Half validation, half adversarial; fixtures under `tests/`, each with its
expected verdict beside it. Validation: golden documents lint, validate, and
parse to *expected values* (assert `regions[0]` is `"NO"`, `release` is
`"1.20"`); format→format no-op; parse→emit→parse equal, comments intact
where required. Adversarial: §1 scalars as data and keys; duplicate keys at
depth under the most lenient parser; tab/mixed indentation; anchor bomb
rejected on the bound, not OOM; unsafe and benign custom tags to every
loader; multi-document stream to a single-document consumer; merge keys
where banned; Actions fixtures (untrusted `run:` expression, tag pin, no
`permissions:`) zizmor/actionlint MUST flag. Property tests: bounded
generators, recorded seeds. Full fixture list and worked reference document
with schema and rejected cases: detail files.

- [ ] Dialect and every consuming parser named, 1.1 included
- [ ] Schema exists, document passes, unknown keys rejected
- [ ] yamllint `--strict` clean; formatter check idempotent
- [ ] Type-spelling scalars quoted — values and keys
- [ ] Absent vs `null` vs `""` deliberate, matches schema
- [ ] No duplicate keys; gate catches what parser tolerates
- [ ] Anchors bounded/local/few; no hand-written merge keys
- [ ] Size, depth, expanded size inside §4 bounds
- [ ] Safe loader only; custom tags rejected; no secrets
- [ ] Key order per policy; UTF-8/LF, final newline
- [ ] Generated files headed and regenerated, not patched
- [ ] Actions: minimal `permissions:`, SHA pins, untrusted via `env:` only, deploy `concurrency`
- [ ] Exceptions name owner, reason, evidence, review date

**Final rule:** a reviewer identifies dialect, schema, bounds, consumers,
and failure behavior without reverse-engineering hidden conventions — and a
parser is never the first thing to tell you a document was wrong.

## Detail Files

Same directory:

- `state-security-filesystem.md` — §6 specifics: loaders, secrets, paths,
  atomic writes, shells, writers. Open for stateful/path/script documents.
- `actions-kubernetes-compose.md` — §8 specifics: injection pattern,
  permissions, pinning, triggers, anchors, auditors. Open for workflows.
- `parser-matrix-and-consumers.md` — parser matrix, reviewed
  tool versions, consumer compatibility, front matter, repository layout.
  Open when choosing/auditing a parser.
- `reference-document-and-tests.md` — worked document, its JSON
  Schema, rejected cases, full fixture list. Open when writing a schema or
  fixture set.
- `sources-and-documentation.md` — sources [Y1]–[Y12] (reviewed
  2026-10-14); YAML in documentation. Open to verify a claim.

Read each with `muse.read`. Numeric limits, quoting beyond the specification,
the merge-key ban, and key-order policies are this guide's policy, not
specification mandates.
