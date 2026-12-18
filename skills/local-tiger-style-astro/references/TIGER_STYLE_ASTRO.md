<!-- TIGER_STYLE_ASTRO.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Astro

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** Astro 7 (latest release 7.4.0 per the official
upgrade guide, October 2026) on Node.js 22 LTS
**Line-width review target:** 100 columns, subject to the language formatter
**Ordinary function review threshold:** 70 physical source lines
**Platform emphasis:** Arch Linux; portable core with explicit OS adapters

This guide follows the structure of the Lua guide while adapting contracts,
errors, numbers, ownership, concurrency, tooling, and examples to Astro.
It remains usable as plain Markdown; the rich-documentation sections are
optional and contain no required remote assets or executable scripts.

## Table of Contents

1. [The Tiger Style Contract](#1-the-tiger-style-contract)
2. [Language and Runtime Assumptions](#2-language-and-runtime-assumptions)
3. [File and Module Layout](#3-file-and-module-layout)
4. [Assertions, Preconditions, and Postconditions](#4-assertions-preconditions-and-postconditions)
5. [Bound Everything](#5-bound-everything)
6. [Control Flow](#6-control-flow)
7. [Error Handling](#7-error-handling)
8. [Absence, False, and Defaults](#8-absence-false-and-defaults)
9. [Numbers, Counts, and Units](#9-numbers-counts-and-units)
10. [Collections and Data Shapes](#10-collections-and-data-shapes)
11. [State and Mutation](#11-state-and-mutation)
12. [Function Design](#12-function-design)
13. [Scope](#13-scope)
14. [Resource Lifetime](#14-resource-lifetime)
15. [Memory and Allocation](#15-memory-and-allocation)
16. [Performance](#16-performance)
17. [Determinism](#17-determinism)
18. [Security](#18-security)
19. [Filesystem Safety](#19-filesystem-safety)
20. [Processes and Shells](#20-processes-and-shells)
21. [Concurrency and Async Work](#21-concurrency-and-async-work)
22. [Naming](#22-naming)
23. [Formatting](#23-formatting)
24. [Comments and Documentation](#24-comments-and-documentation)
25. [Dependencies](#25-dependencies)
26. [Language-Specific Engineering](#26-language-specific-engineering)
27. [Arch Linux Development](#27-arch-linux-development)
28. [Testing](#28-testing)
29. [Review Checklist](#29-review-checklist)
30. [Anti-Patterns](#30-anti-patterns)
31. [Routing, Content, and Rendering Modes](#31-routing-content-and-rendering-modes)
32. [Reference Module](#32-reference-module)
33. [Sources](#33-sources)

---

## 1. The Tiger Style Contract

This is an independent language adaptation of the engineering philosophy in
TigerBeetle's Tiger Style and the supplied **Tiger Style for Lua, version 1.0**.
It is not an official TigerBeetle standard. The hierarchy is a project policy:

1. Preserve correctness, invariants, resource bounds, and authority boundaries.
2. Make resource use predictable and optimize measured costs.
3. Make the implementation easy to read, review, test, and maintain.

The implementation should reveal permitted inputs, failure outcomes, maximum
work, mutable state, resource owners, and success postconditions. A compiler
check is useful evidence, not a replacement for a runtime trust boundary.

**MUST** marks a safety requirement of this guide. **SHOULD** marks a default
that may be changed with a documented reason. Language facts and project policy
are deliberately separate. The 70-line function threshold and 100-column target
are review aids; never damage idiomatic formatter output to satisfy a metric.

At each public operation, record: **input → validation → bounded computation →
validated change → commit → cleanup**. State precisely whether failure leaves
state unchanged, partially updated, or requiring recovery. For Astro the
operations are the build (whose commit is the output directory), a page
render (whose commit is the response), and an endpoint call (whose commit
is whatever it mutates) — each gets its own failure story.

---

## 2. Language and Runtime Assumptions

Declare the Astro major and Node version in `package.json` (`engines`)
and the project README. This guide targets **Astro 7** — latest
release 7.4.0 per the official upgrade guide (October 2026) — on
**Node.js 22 LTS** (reference machine: Node 22.23.3). Astro 7's
compiler and Markdown pipeline are Rust-based and its bundler is
Vite 8/Rolldown; none of that changes the authoring contract below.

Facts the guide relies on, from the Astro documentation:

- An `.astro` file is three layers: a **frontmatter** block
  (TypeScript/JavaScript between `---` fences) that runs on the
  server or at build time and *never ships to the browser*, an HTML
  **template** with `{expression}` interpolation that the compiler
  escapes by default, and optional scoped `<style>` and processed
  `<script>` blocks.
- Astro renders on the server/build by default and ships **zero
  client JavaScript** unless a component is hydrated as an island
  with a `client:*` directive.
- Content collections are typed, schema-validated data sources
  (content layer loaders in current Astro) queried with
  `getCollection`/`getEntry`; schemas use Zod via `astro/zod`.
- `astro check` is a separate package (`@astrojs/check`) plus
  `typescript`; without them there is no type gate (§28).
- File-based routing: files in `src/pages` are URLs. An endpoint is
  a `.js`/`.ts` file exporting named handlers (`GET`, `POST`, …).

### Toolchain pairing

The tools this guide assumes, verified against the Owner's diver catalogues:

- **LSP:** the Astro language server (Diver `lsp/astro_ls.lua`, server
  name `astro`). The Diver config resolves the project's TypeScript
  library path (`node_modules/typescript/lib`) for the server —
  TypeScript present in the project is a precondition of good LSP
  behaviour, which §25 makes a standing dependency anyway.
- **Formatting:** Prettier via Diver's map (`prettierd`, then
  `prettier`), with **`prettier-plugin-astro` as a project
  dependency**: Prettier's core cannot parse `.astro` files without
  the plugin. The reference machine carries Prettier 3.8.1 as a
  system package; the plugin lives in the project's `node_modules`,
  and a project without it has no formatter gate (§28 records it).
- **Type/diagnostics gate:** `astro check` (project dependencies
  `@astrojs/check` + `typescript`).
- **Debugging (DAP):** not-configured. Astro components render
  server-side; debugging is build output, `astro check`, preview
  inspection, and browser devtools on the shipped page. Diver
  declares no Astro DAP adapter and this guide invents none.

A missing tool is a missing gate, not a passed one.

---

## 3. File and Module Layout

Project layout (canonical Astro, enforced as the house shape):

- `src/pages/` — routes only: pages and endpoints (§31).
- `src/content/` — collection data, with schemas and loaders in
  `src/content.config.ts`.
- `src/components/` — reusable `.astro` components (and framework
  island components, grouped in a subfolder per framework).
- `src/layouts/` — page layouts; a layout is a component whose
  contract includes the `<html>` shell (exactly one place owns it).
- `src/lib/` — plain TypeScript modules: validation, queries,
  formatting. Frontmatter imports from here; here imports nothing
  Astro-specific it can avoid, so it stays unit-testable (§28).

Component file layout, top to bottom: frontmatter (`Props`
interface first, then constants, then logic), template, scoped
`<style>`, `<script>` last. A component needing a second `<script>`
or a global style is making a §26 decision — name it in a comment.

---

## 4. Assertions, Preconditions, and Postconditions

Astro's build is the assertion engine other languages envy — use it:

- **Content preconditions** are collection schemas (§10): a post
  missing `pubDate` fails the *build*, at the author's desk, not at
  a reader's browser. A schema that accepts everything asserts
  nothing; strictness is the point.
- **Component preconditions** are the `Props` interface (checked by
  `astro check`) plus runtime guards for data-shaped props: types
  are erased at runtime, so a bound like §32's `ENTRIES_MAX` is real
  control flow (`throw` in frontmatter), not a comment.
- **Endpoint preconditions** are explicit parses of params, query,
  and body with a 400-shaped failure (§7); framework helpers (Zod
  via Actions) are fine when named.
- **Postconditions:** a page renderer's postcondition is its HTML
  shape (tests assert on it, §28); an endpoint's postcondition is
  the state it claims to have changed, verified where it matters.

`astro check` is a development check, not a runtime boundary: data
arriving at runtime (request bodies, CMS payloads, files added
after the build) goes through the same validation as in any
language (§1).

---

## 5. Bound Everything

Bounds are named constants in frontmatter or `src/lib`, units in
the name:

| Quantity | Example name | Why |
|---|---|---|
| Collection entries rendered | `ENTRIES_MAX` | one list page is not the archive |
| Generated paths | `PATHS_MAX` | `getStaticPaths` size is build time and output size |
| Page size | `PAGE_SIZE` | pagination is a contract, not a theme choice |
| Image widths generated | per-component list | each variant is build CPU and disk |
| Islands per page | `ISLANDS_MAX` | every island ships framework runtime (§16) |
| Request body bytes | `BODY_BYTES_MAX` | endpoints check before parsing |
| Endpoint work | query timeouts/limits | a request is a job with a deadline |

Build-time bounds fail the build (§7); request-time bounds fail the
request with the right status. A bound enforced in neither place is
a wish.

---

## 6. Control Flow

- Frontmatter is TypeScript: early returns, small named helpers,
  `const` over `let`. If a computation needs more than ~20 lines,
  it moves to `src/lib` with tests (§3).
- Templates render values; the only logic in a template is the
  presentational kind (conditional blocks, `.map` over an already
  prepared list). A nested ternary inside an expression inside a
  map is a function that has not been extracted yet.
- Lists are prepared **sorted then sliced** (§17) before the
  template sees them; the template's `.map` is a rendering loop,
  not a query.
- Dynamic routes: `getStaticPaths` returns prepared `{params,
  props}` pairs — validation and shaping happen there, so the page
  body renders from props it can trust (§31).

---

## 7. Error Handling

Three failure theatres, three protocols:

- **Build:** throw. An error in frontmatter, a schema violation, or
  a failed bound stops `astro build` with the message. This is the
  cheapest failure in the system — make content and bounds fail
  here, on purpose (§4).
- **Page render (server output):** a thrown error is a 500. Pages
  that can degrade (an optional widget whose data is down) catch at
  the component boundary and render the declared absence (§8),
  because the page's contract said they could. Silence is not
  degradation; the degraded shape is rendered deliberately.
- **Endpoints/actions:** return `Response` objects with explicit
  statuses — 400 for invalid input (with which rule, in the body),
  401/403 for auth, 404 for absent resources, 500 only for genuine
  faults. A caught exception becomes a logged 500, never a 200
  with an apologetic string.

Redirects are returns (`return Astro.redirect(...)`), not side
effects buried in helpers.

---

## 8. Absence, False, and Defaults

- A field can be: required by schema (present, typed), optional in
  schema (may be absent), or present-but-empty (`""`, `[]`). The
  schema declares which; rendering handles each shape it declared.
  `entry.data.subtitle ?? "—"` chains hiding all three behind one
  glyph are how content bugs become invisible.
- Optional props (`subtitle?: string`) render their absence as a
  deliberate shape (element omitted), not as the text `undefined` —
  Astro renders `{undefined}` as nothing, which makes the bug
  silent; tests assert the absence (§28).
- `Astro.props` destructuring with defaults (`const { page = 1 } =
  Astro.props`) is the boundary default mechanism; defaults are
  values the contract blesses, not fallbacks for missing data.
- Draft content is a state, filtered in exactly one place (the
  query helper), never by ad-hoc conditions sprinkled through
  templates — "is this published?" is a §10 policy with one owner.

---

## 9. Numbers, Counts, and Units

- Dates come from content (schema-coerced `Date` via `z.date()`),
  never from the build clock (§17). A "last updated" stamp computed
  with `new Date()` at build time is a nondeterminism and usually
  a lie.
- Prices and money, where a site shows them, are integer minor
  units end-to-end; formatting (`Intl.NumberFormat` with explicit
  locale and currency) happens at render, once.
- Counts shown to readers (reading time, item totals) are computed
  in `src/lib` from the real content, with their rounding stated.
  An estimate labelled as an exact count is a §7 failure in prose.
- Units live in names for dimensions that reach CSS or images
  (`width_px`, `height_px`, `duration_ms`); Astro will happily emit
  any number into any attribute — the name is the check.

---

## 10. Collections and Data Shapes

- **Content collections are the database of a content site.**
  Schemas (in `src/content.config.ts`) use `z` from `astro/zod`
  (or `astro:schema` helpers where the version provides them):
  strict about required fields, explicit about defaults, with
  `.strict()`-style rejection of unknown keys where the loader
  supports it — unknown frontmatter keys are typos that would
  otherwise ship silently.
- Loaders (the content layer's `glob()`/`file()` or a custom
  loader) are data dependencies (§25): their source, refresh
  behaviour, and failure mode are named in the config's comments.
- Query discipline: `getCollection` results are filtered (draft
  policy, §8), sorted (§17), then sliced (§5) — in that order, in
  one helper module (`src/lib`), so every consumer gets the same
  policy. Two pages filtering differently is a content bug with
  extra steps.
- Endpoints' data shapes are declared TypeScript types in
  `src/lib`, parsed from the wire (§4), and serialised explicitly —
  never `JSON.stringify` of whatever object happened to be nearby.

---

## 11. State and Mutation

- A static build has no request state; a render is a pure function
  of content + props. Treat it that way and the build is testable.
- **Server output changes everything:** modules are loaded once per
  server process, so **module-level mutable state is shared across
  all requests and all users**. A top-level `let cache = []` in an
  endpoint is cross-request data leakage with a roadmap. State
  belongs in: the request handler's locals, `Astro.locals` (set by
  middleware, typed via `App.Locals` declaration), cookies/session
  storage per Astro's APIs, or an external store designed for it.
- View transitions keep some DOM/client state across navigations;
  scripts that assume a fresh page per navigation break quietly —
  lifecycle-aware initialisation (`astro:page-load` listeners) is
  the documented pattern when transitions are enabled.
- Client island state is component state, owned by the island;
  two islands coordinating through `window` globals are a state
  architecture nobody chose. Share through props from the server
  render or a named store module in the island framework.

---

## 12. Function Design

- Helpers in frontmatter/`src/lib` follow the family's rules:
  near or below 70 lines, subject-first arguments, options objects
  for policy flags.
- A component is a function from props to HTML: pure, bounded,
  inspectable. Side effects in frontmatter (filesystem reads,
  fetches) are build/request costs that belong in loaders,
  endpoints, or `getStaticPaths` — named places with bounds.
- `Astro.*` globals are the request context, passed explicitly
  into `src/lib` helpers as plain values (`url`, `params`) so the
  helpers stay testable without a request (§28).

---

## 13. Scope

- Frontmatter scope is per-file and per-render: variables declared
  there exist for that render. Nothing leaks to the template
  except what the template references — which is everything in
  scope; keep frontmatter tidy, because the template can see it
  all.
- `<style>` in a component is **scoped** by default (Astro rewrites
  selectors); `is:global` is an explicit escape with global reach —
  each use is commented with why, and global styles live in
  layouts/global stylesheets by preference.
- `<script>` blocks are processed and bundled per page; a script's
  variables are module-scoped after bundling, but its DOM effects
  are page-global. `define:vars` crosses the server/client boundary
  with serialised values — treat it as data shipping (§18).
- Environment scope: `import.meta.env` values with a `PUBLIC_`
  prefix are **inlined into client output** (§18); unprefixed
  values stay server-side. The name is the security boundary.

---

## 14. Resource Lifetime

- Build artifacts: the output directory is owned by the build;
  generated images (variants from `astro:assets`) are build cache
  citizens with the §5 bounds as their eviction story.
- Dev/preview servers are processes with a lifecycle owned by
  whoever started them; scripts that spawn `astro preview` for
  tests kill it and assert the port is free (§28).
- Fetches from frontmatter/endpoints use the platform `fetch` with
  explicit timeouts (an `AbortController` with a named deadline):
  an un-timed fetch in a request path is an unbounded wait every
  user can trigger (§20).
- File handles barely exist in Astro-land; where Node APIs are used
  in endpoints, the family's rule holds: open, bounded use, close.

---

## 15. Memory and Allocation

- Build memory scales with content volume and image variants: the
  §5 bounds (paths, entries, variants) are the build's memory
  contract. A build that needs `--max-old-space-size` heroics has
  an unbounded producer to find first.
- Server memory scales with module state (§11) and response sizes:
  streaming/large payloads are endpoints' problem to bound
  (`BODY_BYTES_MAX`, paginated queries), not the runtime's.
- Client memory is the islands' DOM and framework runtimes: §16's
  island budget is as much a memory rule as a network rule.

---

## 16. Performance

- **Zero-JS is the default and the budget.** Every `client:*`
  directive ships a framework runtime plus the component; the
  island list per page is reviewed like a dependency list (§25).
  A page that hydrates a framework to show a date has failed
  arithmetic.
- Images via `astro:assets`: intrinsic dimensions (no layout
  shift), bounded variant lists (§5), formats chosen per project
  policy. Remote images bypass optimisation unless configured —
  the allowlist is the policy (§18).
- Prefetch (`astro:prefetch` / view transitions) trades bandwidth
  for latency deliberately per project, not by default vibes.
- Build time is a performance surface for authors: content-layer
  caching and incremental features are adopted when a measured
  build time demands them, and recorded in the config (§27).

---

## 17. Determinism

- **Sort explicitly.** `getCollection` order follows the loader
  (filesystem/glob order underneath): never a contract. Sort by a
  stated key chain (date desc, then slug) before slicing/rendering.
- **Compare by codepoint** where ordering is contractual:
  `localeCompare` follows the runtime locale and reorders across
  machines; explicit `<`/`>` comparison on strings is codepoint
  order and stable everywhere (§32 does exactly this).
- Build outputs are reproducible from the lockfile: same content
  in, same bytes out. Anything reading the wall clock, a random
  source, or the network during a static build is a
  nondeterminism bug (§9).
- Random IDs in markup (framework-generated island ids) are fine
  for function and excluded from byte-comparisons consciously, not
  discovered as diffs.

---

## 18. Security

- **Escaping is the compiler's default; `set:html` is the manual
  override.** It injects raw HTML. Its input must be sanitized by
  a named sanitizer or be provably static markup. User content,
  CMS HTML, and Markdown rendered with raw-HTML passthrough all
  count as unsanitised until a sanitizer says otherwise.
- **Env vars:** `PUBLIC_`-prefixed variables ship to the browser in
  plain text (§13). Secrets are unprefixed, read server-side only,
  and never destructured into a component that hydrates. `astro:env`
  typed env declarations make the split explicit where adopted.
- **Endpoints are a network surface:** validate input (§4), check
  auth in middleware (one place), and treat Astro's origin checking
  (`security.checkOrigin`, on by default for form-like requests)
  as defence-in-depth, not as the authorisation design.
- Markdown/MDX content from contributors is code-adjacent: MDX
  executes components; a pipeline that renders untrusted MDX has
  a code-execution story to write down, or does not render
  untrusted MDX.
- Remote images/fonts/scripts are supply chain: allowlists in
  config (`image.domains`/`remotePatterns` equivalents for the
  version), pinned versions, no data-driven third-party URLs.

---

## 19. Filesystem Safety

- Static builds read the content tree and write `dist/`; nothing
  in a component writes outside the build output. A component that
  writes files during render is a build tool wearing a costume —
  move it to a loader or an integration hook.
- Endpoints that touch the filesystem (uploads, generated files)
  validate paths against an intended root exactly as in the other
  guides — `..` from data is traversal, not a filename — and stay
  within the server's working tree by design, with sizes bounded
  (§5).
- Generated file names derive from validated content ids (slugs
  from the schema), never from raw request text.

---

## 20. Processes and Shells

- The build and the server are Node processes; §27 covers their
  provisioning. Their resource contracts are §15.
- Server adapters (Node standalone, serverless, edge) change the
  process model: code written for a long-lived Node process
  (module state §11, warm caches) can break per-invocation on edge
  runtimes — declare the adapter target in the project README and
  test against it (§28).
- Subprocesses from endpoints are a smell with a status code: if
  an endpoint must spawn, it is a worker job with a queue and a
  deadline, not a `child_process` call in the request path.

---

## 21. Concurrency and Async Work

- Static builds: pages render independently; the build's
  parallelism is the framework's business, the bounds (§5) are
  yours.
- Server output: requests run concurrently in one process.
  Anything request-shaped lives in request scope (§11); shared
  caches are explicit data structures with a stated consistency
  and size story, guarded by being append-only or keyed — or they
  are a database wearing a variable's clothes.
- Frontmatter `await`s (fetches, queries) are per-render costs:
  two components each fetching the same data is two waits; hoist
  shared data into the page/layout frontmatter or a cached loader
  and pass it down as props.
- Client islands hydrate independently (`client:visible`,
  `client:idle` exist to schedule that work); a page whose islands
  must hydrate in an order has a sequencing design to state, not a
  race to win by luck.

---

## 22. Naming

- Components: `PascalCase.astro` (`BoundedIndex.astro`); the file
  name is the tag name.
- Routes: lowercase `kebab-case` segments; a route rename is a URL
  change and ships with a redirect (§31) or does not ship.
- Content ids/slugs: lowercase, hyphenated, stable — they are
  permalinks and database keys simultaneously.
- Variables/constants in frontmatter follow TypeScript house rules
  (`camelCase`, constants `SCREAMING_SNAKE_CASE` when they are
  §5 bounds); props fields are `camelCase` and match the content
  schema's field names where they carry the same fact, so a reader
  can follow one name across the boundary.
- Units in names (`width_px`, `limit_count`) as everywhere in this
  family (§9).

---

## 23. Formatting

- Prettier with `prettier-plugin-astro` (§2) formats `.astro`
  files; the project's Prettier config is the only configuration,
  shared with the repo's TS/CSS so the stack has one style.
- `prettier --check` over the source tree is the gate (§28); a
  project missing the plugin has **no** astro format gate, and
  §28 says so instead of approximating one.
- Frontmatter formatting follows the repo's TypeScript rules;
  template indentation follows nesting depth of the markup.
  Fights with the formatter are settled by reshaping the code
  (extract the helper), per the family rule.

---

## 24. Comments and Documentation

- A component's contract lives in a leading frontmatter comment or
  its `Props` interface's field comments: what it renders, its
  bounds (§5), its rendering-mode assumptions (§31), and any trust
  decisions (§18 — every `set:html` carries its justification at
  the call site, not in a wiki).
- `src/lib` modules carry the family's moduledoc discipline:
  responsibility, bounds, failure shapes.
- Content files are data, not documentation targets; the schema
  (§10) is their contract, and loader comments name sources.
- Project README states: output mode and adapter (§31), Node and
  Astro versions (§2), the gates (§28), and the island inventory
  policy (§16).

---

## 25. Dependencies

- `package.json` + lockfile are the contract; installs are
  `npm ci` (or the pnpm/yarn equivalents) from the lockfile, and
  the lockfile diff is reviewed like code.
- Integrations (`astro add ...`: React/Vue/etc., MDX, sitemap,
  adapters) are dependencies with framework-sized consequences;
  each is named in the README with its reason. An adapter is a
  deployment decision (§20), upgraded deliberately with Astro.
- `@astrojs/check` + `typescript` are standing dependencies (§2):
  a project without its type gate is under-tooled by choice.
- The TypeScript library's presence in `node_modules` is also an
  LSP precondition (Diver's astro config resolves it, §2) — one
  more reason framework deps are pinned, not floated.
- Version coupling: Astro majors move APIs (§31's modes, loaders)
  on an annual cadence; upgrades are events with changelog reading
  and gate runs, never background drift.

---

## 26. Language-Specific Engineering

Astro's own traps:

- **Frontmatter never ships, `<script>` always does** (unless
  `is:inline`/directives change it). Secrets, filesystem access,
  and heavy code belong above the fence or in `src/lib`; a
  processed `<script>` is bundled for the browser — putting
  server-only logic there is a leak of code and sometimes keys.
- **`client:only` skips server rendering entirely**: the component
  renders nothing until hydration. SEO-critical or first-paint
  content in a `client:only` island is a §16/§7 decision, stated.
- **Slots are the composition mechanism**; a component reaching
  into its children's internals (querying DOM it does not own) has
  inverted §31's ownership.
- **Scoped styles stop at component boundaries**: child components
  do not inherit the parent's scoped styles (the compiler scopes
  to elements the component itself emits). Reaching for
  `is:global` to fix that is a §13 event.
- **`Astro.request`/`Astro.url` exist only in server contexts**;
  a component used in both static and server pages must not touch
  them unconditionally — rendering-mode assumptions are part of
  the contract (§24).
- **Static-file endpoints** (`.json.ts` in pages) run at build:
  a "dynamic" handler without a server output mode is build-time
  code that will happily read the build clock (§17) and never see
  a real request.
- **Rewrites/redirects are routing state**: centralised in config
  or middleware, enumerated, and tested — a redirect added inside
  a component is routing debt with a view.

---

## 27. Arch Linux Development

On the reference machine there is deliberately **no global Astro**:
Astro is a per-project dependency (§25). What the machine provides
is the runtime and editor support:

```bash
sudo pacman -S nodejs-lts-jod npm   # Node 22.23.3 LTS on the reference box
sudo pacman -S prettier             # Prettier 3.8.1, editor-side formatting
node --version                      # v22.23.3
```

Verified on the reference machine (2026-10-17): `nodejs-lts-jod
22.23.3-2`, `prettier 3.8.1-1`, `node`/`npm`/`npx` in `/usr/bin`.
The Astro language server arrives with a project's dependencies
(the `astro` package carries it) — which is why Diver's config
hunts the project's own TypeScript lib (§2).

The working loop, inside a project:

```bash
npm ci                 # reproduce the lockfile exactly
npx astro check        # type/diagnostics gate (needs @astrojs/check)
npx astro build        # build gate; output mode per astro.config
npx prettier --check . # format gate (needs prettier-plugin-astro)
```

---

## 28. Testing

- Gates in order: Prettier check (where the plugin exists),
  `astro check`, `astro build`. All three are cheap and total;
  there is no "the build passed on my machine" without them.
- Unit tests target `src/lib` (Vitest is the ecosystem's usual
  runner; it is a project dependency decision, §25): validation,
  sorting/slicing policies (§10), bounds (§5) — pure functions with
  the family's split:
  - **Validation (~50%):** in-schema content renders; exact bounds
    pass (entries == `ENTRIES_MAX`); declared absences render their
    deliberate shapes (§8).
  - **Adversarial (~50%):** content missing a required field fails
    the *build*, not the reader; one entry past the bound fails
    loudly; an XSS fixture string (script tags, event handlers)
    through a `set:html` path is sanitised or the test fails;
    endpoint inputs (oversized body, wrong content type, missing
    fields) return the §7 statuses; module-state isolation: two
    sequential requests cannot see each other's data (§11).
- Rendered-output assertions (fetch the built page / use the
  container API) cover what unit tests cannot: escaping (§18),
  island inventory (§16), absence shapes (§8).
- The reference module (§32) is validated without a project
  install, per this collection's constraints: its `<script>` block
  extracted and parse-checked with `node --check`, and its sample
  content entry's YAML frontmatter parsed with a strict YAML
  parser. That is a *lesser* gate than `astro check`/`astro build`
  and §32 says so in plain words.

---

## 29. Review Checklist

- [ ] `Props` on every component; runtime bounds on data props (§4).
- [ ] Schemas strict; draft policy has one owner (§10, §8).
- [ ] Sort-then-slice everywhere a list is rendered (§17).
- [ ] Every `set:html` sanitised and justified at the call site
      (§18).
- [ ] No module-level mutable state reachable from requests (§11).
- [ ] Island inventory per page reviewed (§16).
- [ ] Dates from content; no build-clock output (§9, §17).
- [ ] Gates green: format (plugin present), check, build (§28).

---

## 30. Anti-Patterns

- **The hydrated everything.** `client:load` on every component:
  an SPA rebuilt inside a framework whose point was not to (§16).
- **`set:html` on markdown output by default.** Raw passthrough as
  the house style (§18).
- **Module-scope request state.** The shared `let` that leaks user
  A's data into user B's page (§11) — Astro's signature production
  incident.
- **Glob-order rendering.** The list that reorders when the
  filesystem changes its mind (§17).
- **Frontmatter as a backend.** Database writes and un-timed
  fetches sprinkled through components (§12, §14).
- **The phantom type gate.** `interface Props` everywhere, but
  `@astrojs/check` never installed, so nothing ever ran it (§2).
- **Route renames without redirects.** Yesterday's permalinks are
  today's 404s (§22).

---

## 31. Routing, Content, and Rendering Modes

- **Static (default):** every page prerendered at build. The mode
  for content sites; §5's build bounds and §17's determinism are
  the operating rules. Endpoints are build-time file generators
  (§26).
- **Server:** an adapter renders on demand. Chosen for per-request
  data, auth-gated content, or form handling — each a named reason
  in the README (§24). §11's state rules and §7's endpoint
  protocol become load-bearing.
- **Per-route choice:** in current Astro the output mode is
  project-level (`output: 'static'` by default) with per-route
  `prerender` opt-outs under a server adapter — the route's mode
  is declared in its frontmatter (`export const prerender =
  false`), visible at the top of the file it governs. (The older
  `output: 'hybrid'` spelling was retired in Astro 5; do not
  resurrect it in configs.)
- **Routing hygiene:** trailing-slash policy and redirect tables
  are config, enumerated once (§26); dynamic segments validate
  their params in `getStaticPaths` (static) or the handler
  (server) — a `[slug]` that accepts anything is an unbounded
  route space (§5).

---

## 32. Reference Module

The reference is a bounded index component: it renders at most
**100 entries** (`ENTRIES_MAX`), supplied as props, sorted by
publication date descending with a codepoint slug comparison as
the tiebreak (§17 — never `localeCompare`), and throws at build
time when the bound is exceeded, so an oversized index fails the
author's build instead of a reader's page (§7). It ships zero
client JavaScript by default: the filter box is an enhancement —
the `<script>` at the end wires it when present, and the list is
complete and usable without it (§16). The component is contracted
to render **at most once per page** (its filter input carries a
fixed id; a multi-instance variant would take the id from props).
Titles are rendered through Astro's default escaping — no
`set:html` anywhere (§18).

Validation note, in plain words (§28): this module is distributed
without a project install, so it is verified by the lesser gates —
`node --check` on the extracted `<script>` block and a strict YAML
parse of the sample content entry below — not by `astro check` or
`astro build`. In a real project those two gates are mandatory and
this note is not a precedent for skipping them.

```astro
---
// BoundedIndex.astro - bounded, deterministic index of content entries.
//
// Contract: renders at most ENTRIES_MAX entries passed as props,
// sorted by pubDate descending, slug (codepoint order) breaking
// ties. Throws at build/render time when the bound is exceeded.
// Escape policy: titles render through Astro's default escaping.
// Single-instance per page: the filter input id is fixed.
interface Entry {
	slug: string;
	title: string;
	pubDate: Date;
}

interface Props {
	entries: Entry[];
	heading: string;
}

const ENTRIES_MAX = 100;

const { entries, heading } = Astro.props;

if (entries.length > ENTRIES_MAX) {
	throw new Error(
		`BoundedIndex: ${entries.length} entries exceeds ENTRIES_MAX (${ENTRIES_MAX})`,
	);
}

const sorted = [...entries].sort((a, b) => {
	const byDate = b.pubDate.getTime() - a.pubDate.getTime();
	if (byDate !== 0) {
		return byDate;
	}
	if (a.slug < b.slug) {
		return -1;
	}
	if (a.slug > b.slug) {
		return 1;
	}
	return 0;
});
---

<section class="bounded-index">
	<h2>{heading}</h2>
	<label>
		Filter by title
		<input
			id="bounded-index-filter"
			type="search"
			placeholder="Title contains..."
		/>
	</label>
	<ul>
		{
			sorted.map((entry) => (
				<li data-title={entry.title.toLowerCase()}>
					<a href={`/posts/${entry.slug}/`}>{entry.title}</a>{" "}
					<time datetime={entry.pubDate.toISOString()}>
						{entry.pubDate.toISOString().slice(0, 10)}
					</time>
				</li>
			))
		}
	</ul>
</section>

<style>
	.bounded-index ul {
		list-style: none;
		padding: 0;
	}
	.bounded-index li {
		display: flex;
		justify-content: space-between;
		gap: 1rem;
	}
</style>

<script>
	const input = document.getElementById("bounded-index-filter");
	const items = document.querySelectorAll(".bounded-index li");
	if (input) {
		input.addEventListener("input", () => {
			const query = input.value.toLowerCase();
			items.forEach((item) => {
				item.hidden = query !== "" && !item.dataset.title.includes(query);
			});
		});
	}
</script>
```

The collection entry such a component consumes (its frontmatter is
what the collection schema, §10, validates at build time):

```markdown
---
title: "Bounded Indexes in Practice"
pubDate: 2026-10-01
draft: false
tags: ["astro", "contracts"]
---

The body of the entry. The index above renders the title, the date,
and a link built from the entry's slug.
```

Run instructions and actual validation results are recorded with this
collection's validation notes. This is a deliberately small reference
for contracts, bounds, and failure publication, not a claim to
implement the endpoint, middleware, or adapter policies described
elsewhere.

---

## 33. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching your
pinned version):

- **[W1]** [Astro upgrade guide](https://docs.astro.build/en/upgrade-astro/)
  — "The latest release of Astro is v7.4.0" (read 2026-10-17);
  version facts in §2 come from here and from the reference machine.
- **[W2]** [Astro basics: project structure, components, pages](https://docs.astro.build/en/basics/project-structure/)
  — the §3 layout, frontmatter/template model, and routing in §31.
- **[W3]** [Astro content collections guide](https://docs.astro.build/en/guides/content-collections/)
  — schemas, loaders, and query APIs behind §10.
- **[W4]** [Astro 7.4 release notes](https://astro.build/blog/astro-740/)
  — 7.4 changes, including its raised minimum Node.js version.
- **[W5]** [prettier-plugin-astro](https://github.com/withastro/prettier-plugin-astro)
  — the plugin Prettier needs to parse `.astro` (§2, §23).
- **[W6]** Diver catalogue files consulted 2026-10-17:
  `lsp/astro_ls.lua` (server `astro`, TypeScript lib resolution),
  `lua/formatters/init.lua` (astro → prettierd, prettier), and the
  Diver language inventory under `lua/config/lang/` (astro among
  the missing language files, LSP name `astro`).

The numeric limits, naming choices, function-size review threshold, and
example API are this guide's policy choices, not claims that the language
specification mandates them.

---

# Compact Tiger Style Astro Card

<details>
<summary><strong>Open the condensed rules</strong></summary>

**Safety:** schemas and runtime bounds validate content at build
time; `set:html` is sanitized or absent; request state never lives
in module scope; `PUBLIC_` env vars are public by definition.

**Performance:** zero client JavaScript is the budget; islands are
enumerated and justified; images are bounded variants through
`astro:assets`; builds fail on unbounded producers, not on users.

**Developer experience:** `src/lib` holds the logic, frontmatter
holds the wiring, templates hold the rendering; gates are prettier
(with the plugin), `astro check`, and `astro build`, all green.

</details>

**Final rule:** a reviewer should be able to identify the program's limits,
invariants, state transitions, resource owners, failure behavior, and external
capabilities without reverse-engineering hidden conventions.
