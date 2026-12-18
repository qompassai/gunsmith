<!-- TIGER_STYLE_MDX.md — Independent language adaptation; no active scripts. -->
# Tiger Style for MDX

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** MDX 3 (current major; Node 16+ required, Node 22 on primo at census, 2026-10-17)
**Line-width review target:** prettier output is canonical; prose wraps where the formatter puts it
**Ordinary document review threshold:** one topic per file; a page whose component inventory needs a map gets split
**Platform emphasis:** Arch Linux; documents are portable, the compiling pipeline is declared per site

Markdown + ESM + JSX + expressions, compiled to a component; usable as
plain Markdown, no remote assets or executable scripts required.

## 1. The Tiger Style Contract

Independent adaptation of TigerBeetle's Tiger Style and **Tiger Style for
Lua, version 1.0**; not official. Hierarchy: (1) correctness, invariants,
bounds, authority; (2) predictable resources, measured costs; (3)
readability, review, testing. An `.mdx` file is a **program whose output
is a page** — real imports, expressions, component failure modes. It
reveals its data, components, absence behaviour, and render cost; "it's
just docs" is the failure posture replaced. **MUST** = safety requirement,
**SHOULD** = default changeable with documented reason; language facts
and policy stay separate. Record per document: **pipeline → frontmatter
contract → component inventory → data sources → absence behaviour →
render bound**, including missing-key, absent-prop, and empty-list
effects.

## 2. Format and Toolchain Assumptions

**MDX 3**: ESM/expressions parse as **ES2024**; `await` where the
framework supports promises; adjacent block JSX/expressions allowed;
Node 16+. Core is markdown + ESM + JSX + expressions — **frontmatter, TOC
data, GFM, directives are plugins** (§32); declare `MDX + named plugins`.

- **LSP** `mdxana` (Diver LANG_TODO): checks JS-shaped parts; compile
  (§4) is the irreplaceable gate. **Format** prettier (Diver:
  `prettierd`, then `prettier`; primo 3.8.1). **Lint**
  markdownlint-cli2 + rumdl for `markdown.mdx`; alex `--mdx` where
  adopted — but Diver invokes `alex`, which on primo is the Haskell lexer
  (`alexjs` exists), so that gate is **misresolved/unavailable on primo**.
  rumdl 0.2.78, markdownlint-cli2 0.23.3 present. **DAP:** none; diagnosis
  is positioned compiler errors plus the rendered page.

A missing tool is a missing gate, not a passed one.

## 3. Document Layout

1. **Frontmatter** if provided (§32): `---` YAML, schema key order.
2. **ESM block**: all imports, then exports/helpers, before content.
   Top-level only by MDX; one run at the top is local law — mid-page
   imports are defects even if tolerated.
3. **Document**: prose; one heading hierarchy (single `#` at most,
   usually frontmatter owns title, body starts `##`); block components
   with §31 blank lines; fences always name a language.
4. No trailing ESM or second frontmatter; more code = a component (§12).

One topic per file, named by route/topic; differing component
inventories mean two documents.

## 4. Assertions: The Compiler and the Schema

No assert statement; instead: (1) **compile** — positioned errors,
build-stopping; skipping unparseable files chooses stale content over a
red build. (2) **Frontmatter schema** (§32) — keys/types/required
validated in build; a `date` string here and Date there is a hoped-for
schema. (3) **Component contracts** (§33) — required props throw in
development, fail static builds; silent production failure = comment.
(4) **Linters** (§2). State which the site runs; each must be able to
stop the build.

## 5. Bound Everything

Example budgets; derive real limits from build/page-weight budgets:

| Resource | Example policy | Exhaustion behavior |
| --- | --- | --- |
| File size | 256 KiB of source per document | Split the topic (§3). |
| Imports | 16 per document | The inventory is a component problem (§33). |
| Component instances | 64 rendered per page | Redesign the page; never raise silently. |
| List items from one expression/component | 256 | Paginate or summarise; cap in the contract. |
| JSX nesting depth | 6 levels | Flatten with components (§12). |
| Expression cost | No I/O, no loops over unbounded data (§12) | Build-time data or a component. |
| Embedded media | Counted, sized, local (§19) | Remote hotlinks are declared dependencies. |

Ban unbounded shapes: rendering "all" records, mapping uncounted data,
per-page cost growing with the corpus (sidebar embedding all
frontmatter).

## 6. Control Flow: The Render Pipeline

Parse (micromark + acorn; §31 laws) → transform (remark, then rehype;
plugin order is semantics, §25) → compile to a component function →
render with `props` and a components map (§13), expressions evaluating
here or at build in static pipelines. Conditionals are props and small
in-scope expressions, never layout by side effect. Per-reader content
belongs to the application; branching on `Date.now()` is §17's defect.

## 7. Error Handling

**Compile** errors: positioned, build-stopping, fixed in the document.
**Render** errors (unknown/throwing component, missing-value deref):
static pipelines surface at build; request-time needs an error boundary
and a stated reader page — "blank section" is no behaviour. **Missing
values** resolve via stated schema/contract/document fallback (§8), never
`undefined` printing nothing. Production shows a designed fallback;
detail goes to the build log (§18).

## 8. Absence, Defaults, and Fallbacks

**Missing** ≠ **empty** (`""`, `[]`) ≠ **defaulted** (contract says so).
Schema (§32) and props (§33) declare required / optional-with-default /
optional-meaningfully-absent with written page behaviour ("no `updated`:
no date line"); silent layout change on absence is a defect. No
truthiness papering (`value || "fallback"` eats `""`/`0`): test
`=== undefined` / `length === 0`, or schema-guarantee and validate (§4).
Empty lists get a stated empty-state or omitted section, never a floating
heading.

## 9. Numbers, Counts, and Units

Units in names/labels (`capacityItems`, `timeoutMs`, "10 requests per
second"); a bare `64` is a future erratum. Dates: stated format (ISO
`YYYY-MM-DD`), pipeline-declared parsing, never render-time
`new Date(string)` (§17). Computed counts are exact, hand-typed counts
are claims — compute from rendered data or don't print. Versions are
real and dated, never bare "current release".

## 10. Prose, Components, and Data Shapes

**Prose** is the default; **components** (imported §3 or from the map §13,
never defined inline mid-document except a small top helper obeying §33)
carry structure prose cannot; **data** (exported constants, `props`,
sibling build module, §5-bounded) is the only thing expressions read.
One heading hierarchy; fences name their language; GFM tables (§32) stay
phone-narrow; link text says where it goes.

## 11. State and Mutation

Static documents have no runtime state: `props`/map arrive host-supplied,
read-only. No module-scope stash — an exported `let` mutated by an
expression makes output render-order-dependent (§21); exports are `const`,
pure, computed once. Interactive state lives inside its component; data
flows down as props, never up through globals. Personalising documents
are application views with MDX fragments (§18 governs whose).

## 12. Component and Expression Design

Expressions: smallest machinery — lookup, count, formatted in-scope value.
A loop body, named branch, or failure mode is a component. Components
render deterministically from props (§17); fetching belongs to the
application or build-time data step. Top helpers serve this document
alone; a helper wanted twice is a library component (§33, own tests).
Shared facts ride the map or host context, not prop drilling.

## 13. Scope: ESM, Props, and the Components Map

Disjoint scopes: **ESM** (imports/exports — everything expressions use is
here or in `props`); **`props`** (renderer-supplied; frontmatter merged
only where §32's plugin does, site states it; list required props);
**components map** (imports by default, or a provider declared once in
the layout). Unresolvable name = §7 render error. Never shadow a mapped
name with an import: one source per name, review checks both lists.

## 14. Document and Component Lifetime

Versioned claims carry versions, time-sensitive claims dates (§9);
"currently" is banned normatively (§24). Prop contracts are APIs with the
corpus as consumers — changing a prop's meaning is a breaking migration
(§33). Superseded pages say so at the top, link successors, and leave
once redirects exist. Generated documents are artifacts: regenerated,
never hand-edited.

## 15. Memory and Allocation

Corpus-wide embeddings (every page's frontmatter in every sidebar) are
quadratic — §5's ban. Load per page what it renders; caches are
build-invalidated. Mapping large data into JSX allocates the subtree per
render (§5 caps). Media is counted, sized, local, pipeline-compressed
(§19): a bandwidth bound, not style.

## 16. Performance

Measure build and page. Compile scales with documents × plugins; profile
before blaming the format. Widget JavaScript on a prose page is §10
misused — render statically, hydrate what earns it. Pure cheap
expressions, bounded lists, pipeline-sized images; record site numbers
when they matter.

## 17. Determinism

Same document, data, pipeline → same page. No `Date.now()`,
argument-less `new Date()`, `Math.random()`, or unstated-locale
formatting in build/render; "x days ago" is build-computed from a stated
date or omitted (§9). Explicit sort keys unless source order is the
contract; rendered key order is the schema's (§32). Two builds of one
commit are byte-identical; a diff is a named defect.

## 18. Security

- **MDX is code; untrusted MDX is untrusted code** — compiling runs ESM
  and expressions, no sanitised mode. Outside content arrives as plain
  markdown, data for reviewed components, or not at all. Hardest rule.
- Trusted expressions are reviewed as code: URL/attribute/query building
  from data is an injection site. Raw HTML policy is stated; a sanitiser
  in the chain covers every document. External links are dependencies
  (§25); `javascript:` hrefs are filtered by the rendering component
  (§33). Frontmatter uses the safe YAML loader and holds no secrets — it
  is published with page data (§32).

## 19. Filesystem Safety

Imports stay relative and inside the source tree; the import set is
reviewed inventory (§5, §13). Relative assets are existence-checked by
build or link/asset gate (§28). Generated and source documents never
share a build-cleaned directory (§14). Frontmatter paths are
schema-validated (§4): `../` in a route is traversal with a YAML accent.

## 20. Processes and Shells

Gates run as argv — compiler, formatter, linters, schema (§27) — each
with its own exit status, never collapsed into one wrapper's red light.
Failures name document and position, not a stack trace for prose. Dev
servers are conveniences; evidence is the batch build.

## 21. Concurrency: Builds and Requests

Parallel builds are safe under §11 (no module mutation); a render-mutated
shared cache is the same race. Per-request compilation inherits §18 and
makes §5 bounds availability controls — unbounded per-request compile is
self-written denial of service; cache by content hash or prebuild. Two
documents embedding one stateful component get two instances; the
contract says whether intended.

## 22. Naming

Files `lower-kebab-case.mdx` by route/topic, no spaces/capitals/versions.
Components `PascalCase` nouns under contract names (§33). Exported
constants `camelCase` with units (`pollIntervalMs`). Frontmatter keys:
one convention per site — `camelCase` if ours, framework's if declared;
mixed = schema defect. Anchors use the pipeline's generated slug.

## 23. Formatting

prettier output (prose wrap, JSX layout, ESM verbatim) is canonical;
hand-wrapping against it is a defect. One formatter, corpus-wide, in the
gate (§27). Structure it doesn't own (headings, §31 blank lines, fence
languages) is the author's, lint/review-checked. If prettier fights a
construct, the construct changes.

## 24. Comments and Documentation

Non-rendering notes use only `{/* … */}`; HTML comments are not MDX
(§31). Contract comments live in component docs (§33); call-site comments
explain this use. Banned: "currently", "soon", "new" as version claim,
commented-out JSX "for reference" (version control is the reference).
Header duties are frontmatter's (§32), never repeated in prose.

## 25. Dependencies: Plugins and Packages

The remark/rehype chain is declared once per site, ordered, versioned,
reviewed as code (§6). Approved plugins only, each stating what it
provides and which documents rely on it, in the manifest — not per-file
boilerplate. Component packages are pinned, counted in §5's budget,
upgraded with the corpus compiled as test (§28). State the framework and
which behaviours it alters (frontmatter merging, maps, layout exports).

## 26. Format-Specific Engineering

- `<` in prose starts JSX: `&lt;`, `\<`, or reword. `<https://…>` is not
  a link; use `[text](url)` or pipeline-linkified bare URLs.
- Bare `{` starts an expression; prose braces go in fences or `\{`.
- Markdown in JSX is positional (§31); JSX-text whitespace collapses
  differently from paragraphs — proofread rendered output (§28).
- `layout` is a reserved export wrapping the document (@mdx-js):
  deliberate or not at all. `await` only where the pipeline supports it.
- Per-request pipelines can surface compiler errors to the page: §7's
  designed fallback applies with force.

## 27. Arch Linux Development

Probe package truth first (`paru -Q`/`pacman -Ql`, `command -v` shipped
binaries, login shell) before declaring absence. The compiler is a
per-project npm dependency; no `node_modules` = no compiler gate.
Recipe, separate exit statuses (§20): (1) strict-YAML frontmatter +
required keys; (2) extract ESM to `.mjs`, `node --check`; (3)
`prettier --check`; (4) site markdownlint-cli2/rumdl with config; (5)
full compile where the toolchain exists, else steps 1–4 plus rendered
review with the missing compile stated. Census/gate results: Detail
Files.

## 28. Testing

Half validation, half adversarial. Validation: compile, schema,
prettier, linters (§27 floor); rendered fixtures (minimum/maximum/empty
props), link/asset (§19) and anchor (§22) checks. Adversarial: parser
hostility (loose `<`/`{`, wrong-line close, inline-JSX markdown — fail
or render as designed); data hostility (missing key, wrong-typed date,
10× cap list, empty list — reject or stated fallback); trust hostility
(untrusted MDX refused, inert at most, §18); scale within budget.
Full text: Detail Files.

## 29. Review Checklist

Pipeline and plugins declared; layout canonical; compile/schema/format/
lint gates each able to fail; bounds named; compile/render/missing-value
behaviours stated with absence ≠ emptiness; expressions pure, bounded,
in-scope and components contracted; deterministic (no now, no random,
stated dates, explicit ordering); untrusted content never compiled as
MDX, raw-HTML policy stated, no frontmatter secrets; names per §22,
prettier-clean, linters pass; testing covers parser, data, and trust
hostility plus scale. Checkbox form: Detail Files.

## 30. Anti-Patterns

JSX for decoration; imports after content "because it still parsed"; HTML
comments copied in and discovered at compile time; frontmatter as a junk
drawer (thirty keys, four read, none schemed); rendering "all of it";
`||` as absence handling; compiling user content as MDX "because the
renderer allows it" — the one unforgivable entry; one component copied
into twelve documents; dates computed per render ("x days ago") so the
page changes under its own citations. Detail Files.

## 31. The Interleaving Rules, Worked

Whitespace governs: block components/expressions stand alone with blank
lines before/after and between tags and markdown children (then markdown
owns the children); same-line children are JSX text
(`<Callout>Some *text*</Callout>` renders asterisks literally); prose
resumes after the blank line past a close; block expressions get their
own blank-line-separated line. *Almost-right* rendering — literal
emphasis, flattened list, swallowed heading — is one broken joint; fix
whitespace, not the component. Worked example: Detail Files.

## 32. Frontmatter Is Not MDX: Plugin Boundaries

**Core MDX has no frontmatter**: remark-frontmatter recognises the `---`
block; remark-mdx-frontmatter, a framework loader, or the site extracts
it. GFM is remark-gfm, directives remark-directive, TOC a plugin. The
**plugin manifest** (§25) is the contract — a GFM document is invalid
without it, neither corpus wrong. The **schema** lives in the manifest
(keys/types/required/defaults, §8), enforced by §4; read-but-undeclared
is drift, declared-but-unread is §30's junk drawer. Values are data: one
date format, escaped rendering, no secrets (§18). Frontmatter→`props`
merging: schema and required-props list generate each other, never both
hand-maintained.

## 33. Components as Contracts

Documented with the component: **props** (names/types/required vs
default, absence consequences); **bounds** (list/depth/value ranges;
beyond them truncate-with-marker or fail, never silent thousand-row
pages); **children** (markdown block §31, JSX, or none, plus whitespace
rule); **failure** (throw/fail-build vs designed fallback, §7); **trust**
(text vs filtered-URL props §18; raw HTML default none, stated first if
any). Documents use only contracted props/children/bounds; breaking
contracts change in the component once, corpus recompiled as regression
(§28).

## 34. Reference Module

Complete worked page (schema frontmatter, one ESM block, closed
`Callout`/`QueueTable` inventory, count/lookup expressions, §31
interleaving, MDX 3 + remark-frontmatter + remark-gfm): Detail Files.

## 35. Suggested Repository Layout

`content/`, `components/`, `lib/frontmatter-schema.js`,
`site/plugins.js` — schema and chain once each (§25, §32). Tree: Detail
Files.

## 36. Sources

Consulted 2026-10-17: MDX v3 notes/docs, Diver catalogs/tracker, primo
census, Tiger Style for Lua v1.0. Citations: Detail Files.

## Compact Card

```
contracts before composition · MDX is code · untrusted MDX never compiles
frontmatter is a plugin's contract, not MDX's · schema: required, default, absent
ESM once, at the top · components are APIs with bounds ·
expressions: lookups and counts, pure and bounded · interleaving is whitespace
< and { in prose are parser events · comments are {/* */}
absence, empty, default: three states · numbers computed or not printed
deterministic pages: no now, no random · one formatter: prettier
```

## Detail Files

Paths are from the skill root.

- `references/CONTRACTS_BOUNDS_AND_SECURITY.md` — §§1–5, 7–9, 17–18, 22–24,
  32–33 in full; open with `muse.read` for contract, bounds, absence,
  determinism, security, naming, frontmatter, or component detail.
- `references/PIPELINE_COMPONENTS_AND_OPERATIONS.md` — §§6, 10–16,
  19–21, 25–26, 31 in full; open with `muse.read` for pipeline,
  component/expression design, state, scope, lifetime, memory,
  performance, operations, dependencies, or interleaving.
- `references/CENSUS_SOURCES_AND_VALIDATION.md` — primo census
  (2026-10-17), reference-module gate results (incl. open full-compile
  gate), validation recipe, sources S1–S6; open with `muse.read` when
  checking tools, validating, or tracing a claim.
- `references/TESTING_REVIEW_AND_ANTI_PATTERNS.md` — §§28–30 in full:
  test split, review checklist, anti-patterns; open with `muse.read`
  when testing or reviewing.
- `references/REFERENCE_MODULE_AND_LAYOUT.md` — §§34–35 in full:
  `bounded-queues.mdx` example with notes, repository layout; open with
  `muse.read` when writing a new document or site.
