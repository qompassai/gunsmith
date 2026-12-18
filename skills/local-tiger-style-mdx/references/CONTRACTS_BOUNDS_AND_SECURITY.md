# Tiger Style MDX — Contracts, Bounds, and Security

Detail for `TIGER_STYLE_MDX.md` §§1–5, 7–9, 17–18, 22–24, 32–33. Open when setting up a document/site contract, checking bounds, absence, determinism, security, naming/formatting/comments, frontmatter plugin boundaries, or a component contract in full.

## 1. The Tiger Style Contract

This is an independent language adaptation of the engineering philosophy in
TigerBeetle's Tiger Style and the supplied **Tiger Style for Lua, version 1.0**.
It is not an official TigerBeetle standard. The hierarchy is a project policy:

1. Preserve correctness, invariants, resource bounds, and authority boundaries.
2. Make resource use predictable and optimize measured costs.
3. Make the implementation easy to read, review, test, and maintain.

An `.mdx` document is a **program whose output is a page**: its ESM block
imports real code, its expressions evaluate real JavaScript, and its
components are real components with real failure modes. The document should
reveal which data it reads, which components it may use, what absence
produces, and what it costs to render. "It's just docs" is the failure
posture this guide exists to replace — docs are where the estate explains
itself, and a docs build that executes unreviewed expressions is a build
nobody reviewed.

**MUST** marks a safety requirement of this guide. **SHOULD** marks a default
that may be changed with a documented reason. Language facts and project
policy are deliberately separate.

At each document, record: **pipeline → frontmatter contract → component
inventory → data sources → absence behaviour → render bound**. State
precisely what a missing frontmatter key, an absent prop, and an empty
list each produce on the rendered page.

---

## 2. Format and Toolchain Assumptions

The format is **MDX 3**, the current major (mdxjs.com's v3 notes [S1]):

- ESM and expressions parse as **ES2024** (the compiler's acorn is set
  to that level); `await` works in expressions where the framework
  supports promises; block JSX and block expressions may sit adjacent.
- The compiler requires Node 16+; this estate's census machine runs
  Node 22 (§27).
- Core MDX is markdown + ESM + JSX + expressions. **Frontmatter,
  tables-of-contents data, GFM tables/footnotes, and directives are
  not MDX** — they are plugins (§32). A document that uses them is
  written against `MDX + named plugins`, and the site declares the set.

### Toolchain pairing

The tools this guide assumes, with the role each one carries:

- **LSP:** the MDX analyzer entry — Diver's LANG_TODO tracker names it
  `mdxana` for the mdx filetype. It checks the JavaScript-shaped parts
  of documents; the compile (§4) is the gate it cannot replace.
- **Formatting:** prettier (Diver: `formatters/init.lua` registers
  `mdx = { 'prettierd', 'prettier' }` — the daemon first, the CLI as
  the same tool's other face). Primo census: prettier 3.8.1 (§27).
- **Lint:** markdownlint-cli2 and rumdl (Diver registers both for the
  `markdown.mdx` filetype) for structure, and alex for prose where
  adopted: Diver's alex linter carries an explicit `--mdx` mode
  (`linters/alex.lua` selects it by filetype). Census honesty, two
  parts: Diver's alex spec invokes the command name `alex`, and on
  primo that name is the unrelated Haskell lexer generator (an
  `alexjs` binary also exists at `/usr/bin/alexjs`) — so the alex
  gate is **catalogued but misresolved on primo** until the name is
  reconciled, and this guide records it as unavailable there. rumdl
  0.2.78 and markdownlint-cli2 0.23.3 were present.
- **Debugging (DAP):** not applicable — a document format has no
  debugger. Diagnosis is the compiler's positioned errors and the
  rendered page.

A missing tool is a missing gate, not a passed one.

---

## 3. Document Layout

Canonical order, top to bottom, no exceptions without a plugin that
requires them:

1. **Frontmatter block** (where the pipeline provides it, §32):
   `---` delimited YAML, keys in the schema's declared order.
2. **ESM block**: every `import`, then every `export const`/helper the
   document defines. All of it before any content. MDX allows ESM
   only as top-level statements, and this guide makes "at the top, in
   one run" the stronger local law — an import discovered mid-page is
   a layout defect even where the parser tolerates the position.
3. **The document**: prose, headings in one hierarchy (a single `#`
   title at most, usually the frontmatter owns it and the body starts
   at `##`), components at block level with §31's blank lines, code
   fences with a language always named.
4. **No trailing ESM, no second frontmatter.** A file that needs more
   code needs a component (§12), not a longer tail.

Files name themselves by route or topic (`bounded-queues.mdx`), one
topic per file. A document whose sections want different component
inventories is two documents.

---

## 4. Assertions: The Compiler and the Schema

MDX has no assert statement; its assertion system is:

1. **The compile.** `@mdx-js/mdx` (or the framework's loader) parses
   and compiles the file. Syntax errors arrive positioned (line,
   column, reason) — a build that does not fail on a compile error is
   not building the file.
2. **The frontmatter schema** (§32): the site's declared keys, types,
   and required set, validated in the build by the plugin or a check
   step. A document whose `date` is a string in one file and a Date
   in another has a schema that exists only as a hope.
3. **Component contracts** (§33): required props are asserted by the
   components themselves (a thrown error at render in development, a
   failed build where the pipeline renders statically). Contracts
   that only fail silently in production are comments, not contracts.
4. **The linters** (§2) for structural prose rules.

State which of these a given site actually runs; the checklist (§29)
asks. A gate that cannot fail is a comment — configure the build so
each of the four can stop it.

---

## 5. Bound Everything

A document's bounds are budgets its build and its readers pay:

| Resource | Example policy | Exhaustion behavior |
| --- | --- | --- |
| File size | 256 KiB of source per document | Split the topic (§3). |
| Imports | 16 per document | The inventory is a component problem (§33). |
| Component instances | 64 rendered per page | The page is redesigned, not the limit raised silently. |
| List items rendered by one expression/component | 256 | Paginate or summarise; the cap is in the component contract. |
| JSX nesting depth | 6 levels | Flatten with components (§12). |
| Expression cost | No I/O, no loops over unbounded data (§12) | Move the work to build-time data or a component. |
| Embedded media | Counted, sized, local (§19) | Remote hotlinks are dependencies, declared as such. |

These values are examples, not universal defaults. Derive actual
limits from the site's build time and page-weight budgets. The
unbounded shapes to name and ban: a component that renders "all"
records from a collection the build loaded, an expression that maps
over data nobody counted, and a docs tree whose per-page cost grows
with the corpus (a sidebar that embeds every page's frontmatter in
every page is §21's problem wearing §5's clothes).

---

## 7. Error Handling: Compile Errors, Render Errors, Missing Values

Three failure classes, three owners:

- **Compile errors** (stage 1–3): positioned, build-stopping (§4).
  The fix is in the document; a pipeline that skips unparseable files
  with a warning has chosen stale content over a red build.
- **Render errors** (stage 4): an unknown component, a component that
  throws, an expression that dereferences a missing value. Static
  pipelines surface these at build; request-time pipelines need the
  framework's error boundary, and the contract states which page the
  reader gets. "Blank section" is not an error behaviour; it is the
  absence of one.
- **Missing values** (a frontmatter key absent, a prop omitted, a
  list empty): §8's domain. Each is resolved by a stated fallback in
  the schema, the component contract, or the document — resolved, not
  absorbed by a renderer that happens to print nothing for
  `undefined`.

Error text in a rendered page is a channel (§18): a production page
shows a designed fallback, and the detail goes to the build log.

---

## 8. Absence, Defaults, and Fallbacks

Three absence-shaped states, kept distinct:

- **Missing**: the frontmatter key / prop is not there at all.
- **Empty**: present and empty (`""`, `[]`, a heading with no body).
- **Defaulted**: the schema or component supplies a value, and the
  contract says so.

Rules:

- The frontmatter schema (§32) declares per key: required, optional
  with default, or optional-and-meaningfully-absent — with the page
  behaviour for the third kind written down ("no `updated` key: the
  page shows no date line", not "the template handles it").
- Component props follow the same table (§33). A prop whose absence
  changes layout silently is a contract defect.
- Expressions never paper over absence with truthiness: `value ||
  "fallback"` treats `""` and `0` as missing. The document tests the
  actual state (`value === undefined`, `items.length === 0`) or —
  better — the schema guarantees the value exists and §4 validates it.
- Empty lists render a stated empty-state (a sentence, an omitted
  section by design) — never a heading floating over nothing.

---

## 9. Numbers, Counts, and Units

- Numbers in a document are data: capacities, versions, limits in
  prose and in exported constants carry units in their names or their
  labels (`capacityItems`, `timeoutMs`, "10 requests per second").
  A bare `64` in an exported table is a future erratum.
- Dates are a stated format (ISO `YYYY-MM-DD` in frontmatter) parsed
  by the pipeline's declared rule — never by `new Date(string)` at
  render, whose timezone-dependent parse is §17's classic.
- Counts computed by expressions (`{items.length}`) are exact by
  construction; counts typed by hand in prose are claims. Where a
  number matters, the document computes it from the data it renders
  or does not print it — the "same model" rule this family applies
  to its figures applies to its docs.
- Versions named in documents are the pipeline's or the product's
  real versions, dated like the rest of this family's claims; a docs
  page that says "current release" without a version is prose that
  expires silently.

---

## 17. Determinism

The same document, data, and pipeline must render the same page:

- No `Date.now()`, no `new Date()` without an argument, no
  `Math.random()`, no locale-dependent formatting without a stated
  locale in build or render paths. "Updated x days ago" is computed
  by the build from a stated date or not printed (§9).
- Ordering is explicit: lists sort by a stated key before rendering
  where their source order is not itself the contract; object key
  order in rendered tables is the schema's order (§32).
- Two builds of one commit produce byte-identical pages in a static
  pipeline; a diff is a defect with a name (usually one of the two
  bullets above).

---

## 18. Security

- **MDX is code; untrusted MDX is untrusted code.** The MDX project's
  own documentation is blunt about this: compiling a document runs
  its ESM and expressions. There is no sanitised mode. Content from
  outside the trust boundary arrives as plain markdown (compiled
  without ESM/JSX), as data rendered by reviewed components, or not
  at all. This is the guide's single hardest rule.
- **Expressions in trusted documents are still reviewed as code**:
  an expression that builds a URL, an HTML attribute, or a query
  from data is an injection site with markdown around it.
- **Raw HTML in MDX** passes through the pipeline (rehype-raw where
  enabled): the site's policy states whether raw HTML is allowed at
  all; where a sanitiser (rehype-sanitize and a schema) is in the
  chain, it is in the chain for every document, not the scary ones.
- **Links and media**: external links are dependencies (§25);
  `javascript:`-class URLs in data-driven hrefs are filtered by the
  component that renders them, whose contract says so (§33).
- **Frontmatter is data, parsed by a YAML loader** — the site's
  loader is the safe one its ecosystem provides, and frontmatter
  never carries secrets: it is published with the page's data
  wherever the pipeline exposes it (§32).

---

## 22. Naming

- Files: `lower-kebab-case.mdx`, matching the route segment or the
  topic they document; no spaces, no capitals, no version numbers in
  filenames (versions live in frontmatter, §9).
- Components: `PascalCase`, noun-like (`Callout`, `QueueTable`),
  imported under the name their contract is documented with (§33).
- Exported constants: `camelCase`, units in the name where numeric
  (`capacityItems`, `pollIntervalMs`).
- Frontmatter keys: the schema's convention, one per site —
  `camelCase` where the schema is this guide's to choose (`updatedAt`,
  `pageTitle`), matching the framework's declared keys where it has
  them. Mixed conventions across one corpus is a schema defect (§32).
- Anchors and heading ids follow the pipeline's slug rule; prose
  links to anchors by the generated slug, never by a hand-invented
  one that a heading edit silently breaks.

---

## 23. Formatting

prettier is the formatter (Diver: `prettierd`, then `prettier`, for the
mdx filetype; §2). Its output — prose wrapping, JSX attribute layout,
ESM kept verbatim — is the canonical form; a document a human wrapped
"more readably" against it is a formatting defect that every future
edit will re-litigate.

- One formatter, run over the corpus, in the gate (§27).
- Markdown structure the formatter does not own (heading hierarchy,
  blank lines at §31's joints, fence languages) is the author's,
  checked by the linters and review.
- Where prettier's markdown handling fights a construct (rare, and
  usually a sign the construct is too clever), the construct changes,
  not the formatter's authority.

---

## 24. Comments and Documentation

- Prose comments exist for one reason: a note to future editors that
  must not render. Their only syntax is the expression comment
  (`{/* … */}`); HTML comments are not MDX (§31).
- A comment that explains a component's contract belongs in the
  component's documentation (§33), not repeated at call sites; a
  comment at a call site explains *this* use.
- Banned in documents: "currently", "soon", "new" as a version claim,
  and commented-out JSX kept "for reference" — version control is
  the reference.
- The document's own header duties are frontmatter's (§32): title,
  description, dates. A prose preamble repeating them is two sources
  of truth holding hands.

---

## 32. Frontmatter Is Not MDX: Plugin Boundaries

The honest framing, stated once and applied everywhere: **core MDX
has no frontmatter.** The `---` block at the top of most `.mdx`
files is provided by remark-frontmatter (which recognises it) plus
whatever extracts it into data (remark-mdx-frontmatter, a framework's
loader, the site's own step). GFM tables, footnotes, and task lists
are remark-gfm; directives are remark-directive; a table of contents
is a rehype/remark plugin's product. Consequences this guide draws:

- The site's **plugin manifest** (§25) names which of these each
  corpus gets; a document written against GFM is invalid in a corpus
  without it, and neither corpus is wrong — the manifest is the
  contract.
- The **frontmatter schema** belongs to the manifest: keys, types,
  required set, defaults (§8), in one place, enforced by §4's schema
  step. A key a template reads that the schema does not declare is
  drift; a key the schema declares that nothing reads is §30's junk
  drawer.
- Frontmatter values are data with data's rules: dates in one
  format (§9), strings that will be rendered escaped by the
  components that print them, and no secrets, ever (§18).
- Where a pipeline merges frontmatter into `props`, the document's
  required-props list (§13) is the schema by another name — one of
  the two is generated from the other, never maintained twice by
  hand.

---

## 33. Components as Contracts

A component used from MDX is an API whose callers are documents and
whose maintainer may never meet them. Its contract, documented with
the component (not in the documents), states:

- **Props**: names, types, required vs optional-with-default (§8),
  and the render consequence of each absence.
- **Bounds**: the largest list, the deepest nesting, the value
  ranges it renders sanely (§5) — and what it does beyond them
  (truncate with a stated marker, or fail at build), never a silent
  thousand-row page.
- **Children**: whether markdown children are expected (block form,
  §31), JSX children, or none (self-closing) — and the whitespace
  rule its callers must follow.
- **Failure behaviour**: which prop violations throw at render (and
  fail static builds) vs render a designed fallback (§7).
- **Trust**: which props are rendered as text, which as URLs
  (filtered per §18), and whether any prop is ever rendered as raw
  HTML (default: none, and a component that does says so in its
  first line of documentation).

Documents, in return, promise: only contracted props, only the
declared children form, list props within bounds. A contract a
document must break is changed in the component, once, with the
corpus recompiled as the regression suite (§28).
