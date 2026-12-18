<!-- TIGER_STYLE_TYPST.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Typst

> **Safety first. Performance second. Developer experience third.**

**Guide:** 1.0 · **Target:** Typst 0.15 (0.15.1 verified 2026-10-17),
typstyle 0.15.2, tinymist LSP · **Width:** 100 columns (typstyle
`--column 100`, Diver's setting) · **Function review threshold:** ~70
lines · Arch Linux; offline-capable builds. Limits, naming, and
the example are guide policy, not Typst mandates.

A Typst document is a program whose output is pages: facts in data,
rules in a preamble, rendered output is the behaviour.

## 1. Contract and lanes

- **Inputs** — data values, files read (`read`, `image`, loaders),
  `sys.inputs`, imports — are named at the top of the file or in the
  template's parameters. A fact found on page 9 via a global is an
  undeclared input.
- **Outputs** (PDF/PNG/SVG/HTML) are a pure function of the inputs
  (§13); different pages from same inputs = an ambient dependency,
  unnamed until fixed.
- **Failure:** bad input stops the compile, naming input and
  constraint (§4). Typesetting *something* for any input is luck, not
  a contract. **Ownership:** one file/template owns global rules;
  content files own prose (§3).
- Declare the lane first: **prose** (code serves prose, helpers few,
  near top); **template/package** (parameters are a public API, §11);
  **generated** (pipeline data, often JSON/CSV, into a template —
  template reviewed as code, data validated as input, §14, §18).

## 2. Language and toolchain

- Claims are against Typst 0.15.x; a file with an older floor states
  it in its header and avoids newer stdlib entries.
- Three modes: markup (default), `#` code, `$...$` math. Rules bind
  code as a programming language, markup as structured prose.
- Values are typed: `int`, `float`, `str`, `bool`, `length`, `angle`,
  `ratio`, `fraction`, `color`, `content`, `function`, arrays,
  dictionaries, `none` — dynamic system, real types (§8, §11).
- Evaluation is (mostly) pure; layout is a separate converging phase
  (§12). Side-effect doors are few and named: `state`, `counter`,
  file reads, `sys.inputs`.
- Tools: tinymist LSP (Diver `lsp/tinymist_ls.lua`); typstyle 0.15.2
  `--column 100` primary formatter (`formatters/typstyle.lua`),
  typstfmt 0.2.9 alternate, stdin/stdout
  (`formatters/typstfmt.lua`); gates are `typst compile`/`typst eval`
  on 0.15.1 (`typst query` deprecated,
  §14). No DAP adapter or SCIP indexer is catalogued. Two catalogued
  formatters are a menu, not a pipeline: pick one per project (§15).

## 3. File and document layout

```text
// header: what this is, lane, version floor, how to build
#import lines (packages pinned, §16)
document data (named #let values: the facts)
helper functions (contract-checked, §11)
#set rules and the few #show rules
template invocation or the content itself
```

- Shared rules live in one `template.typ` exporting a single function
  (`#let record(body, ...) = { ... }`) called via
  `#show: record.with(...)`; prose files then contain almost no code.
- Long data lives in `.json`/`.csv`/`data.typ` (pure `#let`s) loaded
  by name, not pasted into prose where a data diff hides in text.
- One concept per helper, before its use; no mid-document helper for
  one paragraph unless the paragraph is the document.

## 4. Assertions and errors

No exceptions to catch: `assert`, `panic`, a type error, or a missing
file aborts the compile with a diagnostic and span. Handling is
design in advance; the compile is the only gate — no runtime waits
on the reader's machine.

- `assert(cond, message: ...)` at a function boundary or after
  loading data. The message is the failure's whole user experience:
  input, constraint, received shape, source.

  ```typst
  #let error-mv(measured, setpoint) = {
    assert(setpoint > 0, message: "setpoint must be positive, got " + str(setpoint))
    int(calc.round(calc.abs(measured - setpoint) * 1000))
  }
  ```

- `panic(...)` only for shapes the schema promised cannot occur
  (unknown variant, impossible branch), carrying the value:
  `panic("unknown verdict kind: " + repr(kind))`.
- Types by construction: convert external data once, in the loader
  helper where the `assert` lives — validate JSON/CSV/`read`/
  `sys.inputs` immediately after the read so the diagnostic points at
  the input, not a paragraph. An assert that cannot fail is a comment
  wearing code: delete it or move it to the true boundary.
- No placeholder output: a "data missing" page turns a build error
  into a published lie; the pipeline must not produce the artifact
  (§14, §18). Warnings (unknown references, missing glyphs, overfull
  layout) are fixed or recorded as accepted with a reason; exit 0
  does not absolve them.
- Libraries return a branchable value for *expected* absence (§7),
  assert *contract* violations, never panic on what a caller could
  reasonably produce.

## 5. Bound everything

Named ceilings, units in the name where one exists: `while` iterations
checked in-loop (`iterations-max = 10_000` — an unbounded `while`
never appears; layout's fixed-point loop is the toolchain's, §12);
helper recursion depth parameter (e.g. 64); data rows validated at
load (`data.len()` vs named max, e.g. 10_000); template page budget,
reviewed as data grows; `query` sets filtered by label/selector and
counted where it matters; included-file size by loader bound (§12,
§14). Validate at the boundary, then the interior trusts: re-checking
a proved bound is noise, relying on an unproved one is a defect.

## 6. Control flow

- `if`/`else` are expressions — assign the result, don't build
  content by nested side effects. Top-of-helper guards
  (`if x == none { return none }`) beat nesting four deep.
- `for` over bounded shapes: arrays, dictionaries, strings, ranges.
  Dictionaries preserve insertion order; need sorted, sort
  (`d.pairs().sorted()`), don't hope.
- Build content declaratively (`.map`/`.filter`/`.fold`, emitting
  `for`). String concatenation in a loop feeding `eval` is two
  defects (§14). `break`/`continue` only where a filter cannot guard;
  a body of `continue`s is a `.filter` asking out.

## 7. Absence and defaults

- `none` (unset optional, `dict.at(key, default: none)`, empty query)
  is tested `== none`/`!= none`, never truthiness: `false`, `0`,
  `0pt`, `""`, `()`, `(:)` are present values. (Conditions require
  real booleans; the discipline is for humans.)
- Optional parameters default to `none` when "not given" is a real
  state, else a real value; the signature says which (§11). `[]`,
  `""`, and `none` are different absences — pick per contract, keep
  consistent; only some compose silently into markup.
- Data absence is a missing key handled by `.at(key, default:)` at
  the loader, never a `"none"`/`""` sentinel every consumer must
  handle forever.

## 8. Numbers and units

- `int` 64-bit, `float` IEEE double. Counts are ints, measurements
  floats; `calc.round` without `int()` leaks `.0` into output.
- `length` (`pt`/`mm`/`cm`/`in`/`em`/`rem`), `angle` (`deg`/`rad`),
  `ratio` (`%`), `fraction` (`fr`) are distinct types that do not
  mix with bare numbers — that error is the point. Take the typed
  value; convert at boundaries, visibly (`.mm()`, `.pt()`, `.deg()`).
- Relative lengths resolve against unseen context: comment what a
  percentage is *of* where it is not the obvious container.
- Format float output explicitly (helper, `calc.round` to named
  precision); `3.2999999999999998` in a cell fails review. Money:
  integer minor units or string decimal, never float-summed to foot.

## 9. Collections and data shapes

- Arrays homogeneous by policy — one validated shape (§4); no tuple
  type, so positional use is documented positionally. Dictionaries
  are records: string keys, insertion order, `row.setpoint` for
  known shapes, `.at()` for data-driven; JSON keys are untrusted
  until the loader checks them (§14).
- Content is a value — stored, passed, returned. String-in,
  content-out helpers are markup factories, named as such. Strings
  are display, not structure: never split what was joined; keep the
  array. No set type: dictionary of `true`, or sorted array +
  `contains`, by size, commented when not obvious.

## 10. State and mutation

- Locals rebind; structures don't mutate (methods return new values).
  Accumulation is a fold or explicit loop variable — visible flow.
- `counter`/`state` are the global mutation surface: declared once,
  named for what they count (`counter("measurement")`,
  `state("verdicts", ())`), updated only at designed points.
  Numbering from updates scattered through prose is invisible
  order-dependence.
- Reading state needs `context`; justify each one (why not known
  statically) — context is spent like money, re-entering layout
  (§12). Heading/figure/equation counters are the toolchain's;
  custom counters' initial value and step are named constants at the
  declaration.

## 11. Functions and scope

- A function is a contract (§4): typed/asserted parameters, reliable
  return, side-effect-free unless its name says it updates state.
  Positional for the subject, named for options (`tolerance-mv: 50`);
  >~4 positional arguments means redesign. Booleans are named
  assertions (`strict: true`, never `mode: 1`).
- Spread (`f(..args)`)/sinks (`..rest`) serve variadic builders; a
  boundary sink is allowlist-checked so misspelled options don't
  vanish. Defaults are real values or `none` (§7), commented when the
  default is a decision. Over ~70 lines, split compute from render
  so computation tests via `typst eval` (§18) without rendering.
- Block-scoped bindings; markup `#let`s are few, named, at the top.
  `#import *` only for the document's own template — a package `*`
  makes every identifier's origin a guess.
- `set` scopes from appearance to block end (hence §3): a
  mid-document `set` is a scoped decision, deliberate or not. Labels
  are document-global — namespace them (§15) or included files
  collide silently.

## 12. Resources, memory, performance

- Files enter at load, by name, relative to the root (§14): `read`,
  `image`, `csv`, `json`, `xml` are the doors; each read is an input
  (§1) in the header/manifest. `read(..., encoding: none)` only when
  the bytes' shape is known; text is UTF-8, other encodings convert
  outside Typst. Images size by layout (`width:` ratio of container),
  never intrinsic pixels — an asset property, not a layout decision.
  Fonts are environment (§16): a missing family substitutes and
  changes output, so gates that care compare renders (§18).
- Allocation is data discipline (§5): 10_000 rows allocate 10_000
  layout rows. Don't build discarded content (probes belong in
  scratch files), don't hold whole documents to re-emit per section,
  filter `query` results immediately.
- Compile time is layout/introspection, not arithmetic. Layout
  re-runs to convergence on a small attempt budget that
  `locate`/`state` reads spend; non-convergence or slowness for the
  page count means fewer context reads (§10), not a faster machine.
  `query` searches the whole model: select once, index, reuse —
  per-cell queries are the classic blow-up. Compute invariants once
  in a `#let`, not per cell (the small reference document's per-use
  error computation would precompute at 10_000 rows).
- Measure first: `typst compile --timings <file.json>` (0.15,
  experimental) or wall-clock on the real document; optimising
  against a toy is fiction.

## 13. Determinism

Same inputs, same pages. Ambient enemies — `datetime.today()`,
unsorted external data, font substitution, package versions — are
eliminated (dates as parameters), pinned, or accepted in writing.
PDF timestamps mean byte-identity also needs reproducible-build
support (current Typst honours `SOURCE_DATE_EPOCH`); otherwise
compare rendered pages or extracted text and say which. Insertion-
ordered dictionaries (§9) are deterministic if loaders build in
fixed order, sorting unordered external keys. No stdlib randomness:
seeded derivation from inputs only.

## 14. Security, filesystem, processes, concurrency

- **Packages are code:** `@preview` imports run with the document's
  full authority. Pin (§16), keep few, review as dependencies.
- **Root is a jail:** file access stays under `--root`/the input's
  directory; `--root /` to make a read work removes the only
  sandbox. Paths are root-relative, so moving a document is a
  reviewed build change.
- **`eval` on data is forbidden** — strings from files/`sys.inputs`/
  users are data; code/markup from them is injection. Use typed
  loaders (`json`/`csv`/`toml`/`xml`/`yaml` where provided) +
  validation (§4). Shell-interpolated generated source is `eval` in
  a trench coat: pass `--input key=value` into `sys.inputs` instead.
- `sys.inputs` are command-line strings: validate shape/range/
  membership, never echo unexamined into a page that outlives the
  build. Secrets never enter documents/inputs; redact upstream — a
  printed credential is a published one.
- Inputs read-only; the CLI writes where the *build* chooses,
  atomically (temp, rename) so failure never truncates yesterday's
  PDF. Nothing scatters beside sources except via the build system.
  `typst watch` is for development; deliverables are one-shot
  `compile` with checked exit status (0 = compiled, else no
  artifact), explicit input/output/`--root`, and `typst --version`
  in generated-document build logs for provenance.
- `typst eval` is the scripted reader —
  `typst eval 'query(selector(heading)).map(it => it.body)' --in file.typ`
  — assert on its JSON (pages, labels, metadata), don't scrape PDF
  text (§18). On 0.15.1 `typst query` runs but is CLI-deprecated for
  `eval`; write new pipelines against `eval`. Tinymist: interactive
  diagnostics/preview. CLI: gates.
- Single-threaded per document; `state` numbering is sequential and
  that is the whole in-document story. Parallel builds only when
  outputs/caches aren't shared mutable state (package cache is
  read-mostly, safe; two compiles, one output path, is the race the
  build system prevents).

## 15. Naming, formatting, comments

- `kebab-case` identifiers and files (`error-mv`, `test-record.typ`),
  unit-suffixed where the type can't say it (`timeout-ms`); a typed
  `length` named `width` needs no suffix. Labels carry kind prefixes
  (`<sec-method>`, `<fig-rig>`, `<tab-results>`, `<eq-transfer>`) so
  `@fig-rig` announces its kind and greps by kind. Headings are
  prose (title case per document style); the label is the
  programmatic name. Counter/state names are
  namespaced strings; custom ones take the document prefix.
- **One formatter per project**, recorded in its README, never both
  in a pipeline (typstyle/typstfmt disagree). Default: **typstyle,
  column 100** — `typstyle --check --column 100 file.typ` gates
  (`--diff` while fixing); typstfmt only where typstyle can't handle
  a file, exception recorded. Trailing commas, two-space indent
  (typstyle `--indent-width` default), prose wrapped at the project
  column; adopting reflow is one commit, once. No hand-formatting against the tool.
- Comments say **why** (journal's measure, datasheet's tolerance,
  stdlib gap filled), never restate code. A template header is its
  contract (§11) — parameters, types, defaults, guarded failures —
  so consumers don't read the body. Records cite their data source
  at the data (§3). `//`/`/* */` work in both modes; editorial notes
  on their own lines stay anchored through reflow.

## 16. Dependencies: packages and fonts

- Pin exact versions in the import: `@preview/<package>:<version>`,
  in full, every time; partial/unversioned floats on a registry.
- Packages cache in `~/.local/share/typst/packages` (Linux) at first
  use: pre-populate/vendor for offline/CI; download-at-compile is a
  network dependency the pipeline owns explicitly. `@local` estate
  packages use the same layout/discipline; never import a bare path
  outside the root (§14).
- Fonts are versioned dependencies: pin the set, name required
  families in build docs, check presence before the build starts —
  a missing family is a different document (§12).

## 17. Language-specific engineering

- `#` is a mode edge: dense `#a[#b[#c]]` restructures into a
  content-taking helper (§11) — markup readable as prose, code as
  code.
- `set` configures, `show` transforms — more powerful, more
  dangerous. Every `show` is listed in the preamble (§3), countable
  by a reviewer.
- `heading`/`table` are functions returning content; `[#table(...)]`
  places a value, executes no directive. That model explains §10
  state and §12 convergence.
- Math is its own dialect; data-bearing equations come from helpers
  under the same contracts — an unvalidated float in an equation is
  §8's failure in a serif font. Bibliographies use `bibliography()`
  with Hayagriva `.yml`/`.bib`, where sorting/styling contracts
  live, not hand-rolled lists.

## 18. Testing

Half validation, half adversarial; three gates:

1. **Compile:** `typst compile` on every shipped document, exit 0,
   warnings read (§4) — the floor, not the ceiling.
2. **Format:** project formatter, check mode (§15), every `.typ`.
3. **Behaviour** (templates/generated): *validation* runs compile
   representative data and `typst eval`/`query(...)` (§14) asserts
   the contract (labels resolve, metadata carries the record id,
   pages within §5 budget); *adversarial* runs — one step past each
   boundary (65th row of 64, negative for positive, missing key,
   string for length) — must fail with the designed message, asserted
   and grepped (§4); *render comparison* where layout is the product
   (PNG at pinned size vs approved baseline, pixel diff reviewed as
   code, baseline updated only with its causing change).

Without gate 3 a template has been compiled, not tested.

## 19. Checklist and anti-patterns

- [ ] Lane declared; version floor in header (§1–2). Inputs named at
  top, validated at loader (§4). No clock/ambient inputs (§13).
- [ ] Loops/recursion bounded by named constants (§5). Unit-typed
  values, deliberate float formatting (§8).
- [ ] State/counters declared once, updated at designed points (§10).
  Set/show centralised, `show`s countable (§17).
- [ ] Packages pinned, root jail intact, no `eval` on data (§14,
  §16). One formatter, check green; compile clean (§14–15).
- [ ] Rendered pages read, not merely produced (§18).

Anti-patterns: `datetime.today()` in a record; mid-document `set`
restyling later pages; `show` as architecture instead of a template;
numbers as strings, lengths as bare numbers; string-built markup to
`eval`; per-cell `query`; drifting copy-pasted preambles; rendering
"N/A" over bad data instead of failing.

**Final rule:** a reviewer can name every input a document consumes,
every bound it respects, and every rule that can restyle it — from
the preamble alone.

## Detail Files

- `references/REFERENCE_DOCUMENT.md` — worked example
  `test-record.typ` with its extraction contract (the `####` heading
  names the file the code block is written to; gates: `typst compile`,
  `typstyle --check --column 100`), what it demonstrates, and the
  suggested repository layout. Open with `muse.read` when validating
  against the example or laying out a records repository.
- `references/TOOLCHAIN_AND_SOURCES.md` — Arch toolchain evidence
  verified 2026-10-17 (package versions, tinymist's non-semver
  `--version`, both formatters installed) and sources (TigerBeetle
  Tiger Style; Typst/CLI/packages, typstyle, typstfmt, tinymist,
  Diver catalogues; reviewed 2026-10-17). Open with `muse.read` to
  verify the toolchain, a version claim, or a source.
