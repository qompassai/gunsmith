# Tiger Style MDX — Pipeline, Components, and Operations

Detail for `TIGER_STYLE_MDX.md` §§6, 10–16, 19–21, 25–26, 31. Open when designing components/expressions, reasoning about state, scope, lifetime, memory, performance, filesystem/process/concurrency behaviour, dependencies, format traps, or interleaving.

## 6. Control Flow: The Render Pipeline

A document's "execution" is a fixed pipeline, and control-flow
discipline is knowing which stage a construct belongs to:

1. **Parse** (micromark + acorn): text becomes markdown/JSX/expression
   nodes. §31's interleaving rules are this stage's laws.
2. **Transform** (remark, then rehype): plugins rewrite the trees.
   Plugin order is semantics (§25) — the site declares the chain.
3. **Compile**: the trees become a JavaScript component function.
4. **Render**: the component runs with `props` and a components map
   (§13). Expressions evaluate here (or at build, for static
   pipelines) — §12's purity rules are what make "here" safe.

Conditionals in a document are component props and small expressions
over data in scope — never layout by side effect. A document that
must show different content per reader belongs to the application,
with the MDX supplying the static parts; a document that branches on
`Date.now()` has §17's defect, whatever stage evaluates it.

---

## 10. Prose, Components, and Data Shapes

Three content shapes, in ascending order of machinery:

- **Prose** (markdown): the default. If it can be said in markdown,
  it is said in markdown; JSX for decoration is §30's first entry.
- **Components** (JSX): for structure prose cannot carry — callouts,
  tabs, figures, tables with behaviour. Components are imported (§3)
  or supplied by the components map (§13), never defined inline mid-
  document (a small exported helper at the top is the allowed
  exception, and it obeys §33 like any component).
- **Data** (exported constants, `props`): the document's structured
  facts. Data lives in the ESM block or a sibling data module the
  build computed (§12) — typed by usage, bounded by §5, and the only
  thing expressions read.

Markdown specifics that are contracts, not taste: headings form one
hierarchy; code fences name their language; tables come from the GFM
plugin (§32) and stay narrow enough to read on a phone; link text
says where it goes. A table wider than its data needs is a list
wearing a grid.

---

## 11. State and Mutation: Build State and Props

A static MDX document has no runtime state of its own: what varies
arrives as `props` or the components map (§13), both supplied by the
host, both read-only by contract.

- Documents do not stash state in module scope between renders: an
  exported `let` mutated by an expression makes output depend on
  render order (§21) — a build-time race that presents as flaky
  content. Exported values are `const`, computed once, purely.
- Interactive components own their client state inside themselves;
  the document composes them and shares data downward as props,
  never upward through globals.
- A document that personalises (per-user pages) is an application
  view with MDX fragments; the boundary is stated, and §18's rule
  (never compile untrusted MDX) governs whose fragments those may be.

---

## 12. Component and Expression Design

- Expressions are the smallest machinery that works: a prop
  lookup, a count, a formatted value
  from in-scope data. Anything with a loop body, a branch worth
  naming, or a failure mode is a component.
- Components take data as props and render deterministically from
  them (§17). A component that fetches is an application component;
  in a static docs pipeline it belongs to the build-time data step
  whose output the document imports.
- The document defines at most small presentational helpers in its
  ESM block, and only when they serve this document alone; a helper
  wanted by two documents is a library component with its own
  contract (§33) and its own tests.
- Prop drilling through MDX layers is a design smell: shared facts
  ride the components map or a context the host provides, stated in
  the site's layout contract — not re-passed by every page.

---

## 13. Scope: ESM, Props, and the Components Map

Three scopes, by design disjoint:

- **ESM scope**: the document's imports and exports. Everything an
  expression uses must be visibly in this scope (or in `props`),
  because the compiled output has no other world.
- **`props`**: supplied by whoever renders the document (framework
  data, frontmatter where the pipeline merges it — §32's plugin
  decides, and the site states it). A document lists the props it
  requires in its header comment or schema (§4).
- **The components map**: names the renderer resolves — how `Callout`
  in prose finds its implementation, whether from imports (explicit,
  this guide's default) or from a provider/map (site-wide, declared
  once in the layout). A name resolvable by neither is §7's render
  error.

Shadowing a mapped name with an import is legal and confusing; a
document uses each name from exactly one source, and review checks
the inventory (§29) against both lists.

---

## 14. Document and Component Lifetime

- A document's lifetime is the corpus's: prose written today is read
  against next year's product. Versioned claims carry versions (§9);
  time-sensitive claims carry dates; "currently" is banned from
  normative text (§24).
- Components outlive documents: a component's prop contract is an API
  with the corpus as its consumers. Changing a prop's meaning is a
  breaking change with a migration, not an edit (§33).
- Deprecation in docs is explicit: a page superseded says so at the
  top, links its successor, and leaves the corpus when the redirect
  exists — ghost pages that search still finds are §18's stale-
  authority problem in prose form.
- Generated documents (from data, in the build) are build artifacts:
  regenerated, never hand-edited, and their generator obeys this
  guide on their behalf.

---

## 15. Memory and Allocation

Build machines pay for documents:

- A site's build loads components, plugins, and per-page data;
  corpus-wide embeddings (every page's frontmatter inside every
  page's sidebar data) are quadratic in the corpus — §5's named ban.
  Load per page what the page renders; share through caches whose
  invalidation the build owns.
- Expressions that map large data into JSX allocate the whole
  rendered subtree per render; §5's item caps are the budget line
  that keeps a data growth from becoming a build-time cliff.
- Media dominates page weight: §19's counting (sized, local,
  compressed by the pipeline) is a memory-and-bandwidth bound, not a
  style preference.

---

## 16. Performance

Measure the build and the page, not the vibes:

- Compile time scales with documents × plugins; a plugin chain that
  reparses per page what one pass could compute is found by
  profiling the build, not by blaming the format.
- Page weight is the reader's cost: component JavaScript shipped for
  one interactive widget on a prose page is §10's machinery misused.
  Prefer static rendering; hydrate the component that earns it.
- The reference discipline is: expressions pure and cheap (§12),
  lists bounded (§5), images pipeline-sized (§15). Everything else
  is the framework's ordinary optimisation story, recorded with the
  site's numbers when it matters.

---

## 19. Filesystem Safety

- Documents resolve imports relative to themselves; a document that
  imports outside the site's source tree is a build that works on
  one machine — the import set is part of the reviewed inventory
  (§5, §13).
- Assets referenced by relative path are checked to exist by the
  build or a link/asset gate (§28); a missing image is a render
  defect, not a runtime surprise for the reader.
- Generated and source documents never share a directory the build
  cleans (§14) — the clean would eat the sources, and the incident
  report would be short and sad.
- Paths in frontmatter (routes, asset paths) are validated against
  the site's rules by the schema step (§4): a `../` in a route field
  is a traversal with a YAML accent.

---

## 20. Processes and Shells

- The gates run as argv from the build: the compiler, the formatter
  check, the linters, the schema check (§27) — each with its own
  exit status, none collapsed into one wrapper's red light (§4's
  rule, restated for this toolchain).
- A failing gate names the document and the position; a gate that
  prints a stack trace for a prose error trains authors to skip it.
- Development servers and watchers are conveniences; evidence is the
  batch build's result, recorded like every gate in this family.

---

## 21. Concurrency: Builds and Requests

- Parallel builds render documents concurrently; §11's rule
  (no module-scope mutation) is what makes that safe. A shared
  cache mutated by renders is the same race in a trench coat.
- Request-time rendering (where a pipeline compiles per request)
  inherits §18 at full strength and adds §5's bounds as availability
  controls: a per-request compile of an unbounded document is a
  denial-of-service the site wrote itself. Cache compiled output by
  content hash, or prebuild.
- Component state on the client is the component's business (§11);
  two documents embedding the same stateful component get two
  instances, and the contract says whether that is intended.

---

## 25. Dependencies: Plugins and Packages

- The plugin chain (remark in, rehype out) is declared once per site,
  ordered, and versioned with the build. Plugin order is semantics
  (§6): a GFM plugin before or after another transform is a
  different renderer. The chain is code, reviewed as code.
- Only plugins from the project's approved set; each added plugin
  states what it provides (frontmatter, GFM, sanitize, TOC) and
  which documents rely on it (§32's honesty rule: the document's
  header names its non-core needs in the site's plugin manifest, not
  per-file boilerplate).
- Component packages imported by documents are dependencies like any
  other: pinned by the build, counted in §5's import budget,
  upgraded deliberately with the corpus compiled as the test (§28).
- A framework (Astro, Next, Docusaurus, a static-site generator) is
  the largest dependency of all: the site states which one compiles
  its MDX and which of MDX's behaviours it alters (frontmatter
  merging, component maps, layout exports are the usual three).

---

## 26. Format-Specific Engineering

The traps that belong to MDX alone:

- **A `<` in prose starts JSX.** `a < b` in text is a parse error or
  a component. Write `&lt;`, `\<`, or reword ("below", "under").
  Autolinks are the same trap wearing angle brackets: `<https://…>`
  is not a link in MDX — use `[text](url)` or bare URLs where the
  pipeline linkifies them.
- **A bare `{` starts an expression.** Braces in prose (JSON
  examples, shell examples) belong in code fences or escaped (`\{`),
  never loose in a paragraph.
- **Markdown inside JSX is positional** (§31): block children on
  their own lines parse as markdown; inline children on the tag's
  line are JSX text with different whitespace and no markdown
  constructs. The same component, two contents, two renderers —
  authors choose deliberately.
- **`export` has a reserved name**: a `layout` export wraps the
  whole document in @mdx-js pipelines (the compiled component calls
  it around the content). Sites use it deliberately or not at all —
  an accidental `layout` export in a data block is a page in a
  stranger's chrome.
- **`await` in expressions** (MDX 3, §2) is for pipelines that
  support it; a static pipeline that doesn't will say so at compile —
  the document does not get to assume.
- **Errors are values in some pipelines**: frameworks that compile
  per-request can surface compiler errors to the page. §7's rule (a
  designed fallback, detail in the log) applies with force.
- **Whitespace is content** in JSX text: line breaks inside an
  inline element collapse differently than in markdown paragraphs.
  Proofread the rendered page for the sentences that matter (§28).

---

## 31. The Interleaving Rules, Worked

Interleaving — markdown and JSX sharing a document — is governed by
whitespace, and the rules are few enough to state exactly:

1. **Block constructs stand alone.** A block component or block
   expression is surrounded by blank lines: before it, after it,
   and between its open tag, its children, and its close tag when
   the children are markdown.

   ```mdx
   <Callout type="note">

   Queues reject at the cap. A producer that cannot accept a
   rejection blocks instead — which is the failure this page
   exists to prevent.

   </Callout>
   ```

   The children sit on their own lines, blank-line separated, so the
   markdown parser owns them: the paragraph renders as a paragraph.

2. **Same-line children are JSX text.** `<Callout>Some *text*</Callout>`
   on one line renders the asterisks as asterisks — flow content is
   not markdown. Choose per call site, deliberately (§26).
3. **Prose stays prose.** Paragraphs, lists, and headings need no
   permission from JSX; a component begins at its tag and ends at
   its close, and markdown resumes after the blank line.
4. **Expressions at block level** get the same treatment — own line,
   blank lines around — so a reader sees data being invoked, not a
   paragraph with braces hiding in it.

The failure shape to recognise in review: content that renders
*almost* right — emphasis literal, a list flattened into a line, a
heading swallowed as JSX text. Almost-right is this rule set broken
at exactly one joint; the fix is whitespace, never a different
component.
