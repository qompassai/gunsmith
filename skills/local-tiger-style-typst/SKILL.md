---
name: local-tiger-style-typst
description: >
  Write or review Typst documents and templates in the Owner's Tiger Style: safety-first typesetting standard with explicit contracts, bounded computation, and deterministic output. Use when writing, regenerating, reviewing, or debugging Typst documents, templates, packages, or document-generation pipelines - especially records, reports, and papers produced from data. Toolchain pairing: tinymist for LSP (diagnostics, preview, export), typstyle for formatting (Diver also catalogues typstfmt; one formatter per project), no DAP is catalogued - a typesetting language has no step debugger, the compile is the gate. Covers set/show rule discipline, assert-driven contracts in functions, unit-typed values (lengths, angles, ratios), state and counter discipline, package pinning in the @preview namespace, and half-adversarial test splits via compile and typst-eval gates. Trigger keywords: Typst, .typ, tinymist, set rule, show rule, context, @preview, template. See references/TIGER_STYLE_TYPST.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Typst 0.15+ (verified against Typst 0.15.1, typstyle 0.15.2, and typstfmt 0.2.9 on the reference machine, 2026-10-17) with tinymist available for full LSP support. Built for Neovim with the Owner's diver config (lsp/tinymist_ls, formatters/typstyle with --column 100, formatters/typstfmt); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: typst
    lsp: tinymist
    formatter: typstyle
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Typst

## Purpose

Apply the Owner's Tiger Style standard to Typst documents, templates, and
packages. Priority order, always: **Safety > Performance > Developer
Experience.** The full guide lives in
[references/TIGER_STYLE_TYPST.md](references/TIGER_STYLE_TYPST.md);
this file is the operational core. When the two disagree, the full
guide wins. A Typst document is a program whose output is a page, so
the language rules bind both the prose and the code that lays it out.

## Workflow

1. Declare the lane before writing: prose document (paper, record,
   letter), reusable template/package, or generated document produced
   by a pipeline. State the Typst version floor the file targets.
2. Lay the document out top-to-bottom: imports and package pins,
   document data (the facts, as values), contract-checked helper
   functions, `set`/`show` rules, then the content itself. Facts live
   in data, never scattered through markup.
3. Assert with the language's mechanisms: `assert(...)` at function
   boundaries for input contracts, argument types by construction, and
   a compile that must succeed — a document that only compiles when
   its data is well-behaved has comments, not contracts.
4. Bound everything with named constants: loop counts, table rows from
   data, recursion through helper functions, page counts a template
   will emit. An unbounded `while` in markup code is an unbounded loop
   with a typesetter attached.
5. Review against the checklist below before calling the document done.
   The rendered page is the deliverable: read it, don't just compile it.

## Operating Rules

- **Contracts first.** Every function answers: permitted inputs
  (types — Typst values are typed: lengths, angles, ratios, content),
  rejected inputs, what it emits, and what an `assert` failure stops.
- **Determinism is a feature of the document.** Same source, same
  data, same PDF. `datetime.today()` is an input smuggled through the
  clock: templates take dates as parameters or `sys.inputs`, and the
  caller decides what "today" the record claims.
- **Units are types, use them.** Lengths are lengths (`12pt`, `18mm`),
  never bare numbers multiplied later; angles and ratios likewise.
  A function that accepts a float where a length is meant has given up
  the check the language offers for free.
- **Set rules before content; show rules sparingly.** All global
  `set` rules live in the preamble (or the template function), in one
  place, in dependency order. A `show` rule that rewrites content
  globally is a mutation of every paragraph — it carries a comment
  naming its blast radius.
- **State is the mutation surface — fence it.** `counter` and `state`
  are for numbering and genuinely sequential facts. Every use is
  named in one place, updated at exactly the points the design says,
  and never read in the same pass it is written without `context`
  discipline the author can explain.
- **Bound computation.** `for` over data is bounded by the data's own
  validated size; `while` carries an explicit iteration ceiling named
  in a constant; recursive helpers name their depth bound. Layout
  introspection (`query`, `locate`) is used at known cost, not as a
  search mechanism over the whole document per element.
- **Errors fail the compile, loudly.** `assert` and `panic` are the
  error channel — a template that typesets a placeholder page for bad
  data has hidden a failure inside a deliverable. Messages name the
  input, the constraint, and the expected shape.
- **Absence is `none`, handled explicitly.** Optional arguments
  default to `none` and are tested with `== none`/`!= none`, never
  truthiness — `false`, `0`, `""`, and `()` are values with meanings
  of their own.
- **Names:** `kebab-case` for functions, variables, and labels
  (`error-mv`, `<tab-results>`); labels are namespaced by document
  part (`fig-`, `tab-`, `sec-`) so references stay greppable.
- **Formatting:** one formatter per project — typstyle (Diver's
  catalogue runs it at `--column 100`) or typstfmt, never both in
  sequence. Gates run the formatter in check mode and `typst compile`;
  formatting drift between the two catalogued formatters is resolved
  by the project's choice, recorded in its README.
- **Packages are dependencies:** `@preview` imports are pinned to an
  exact version (`@preview/name:0.1.0`), vendored or cached for
  offline work, and reviewed as code — a package executes with the
  document's full authority.
- **Comments explain why**: why this measure, this leading, this
  tolerance in a computed table — the typesetting decision a reviewer
  cannot derive from the output.

## Output Contract

Typst you produce for the Owner must: keep facts in named data and global
rules in the preamble, assert function input contracts, use unit-typed
values instead of bare numbers, bound every loop and recursive helper
with a named constant, avoid clock-dependent output (dates are
inputs), pin every package version, compile clean under
`typst compile`, pass the project's formatter in check mode, and pass
the review checklist.

## Review Checklist

- [ ] Lane declared; Typst version floor stated.
- [ ] Data in named values; set/show rules centralised in the preamble/template.
- [ ] Function contracts asserted; error messages name input and constraint.
- [ ] Loops bounded by named constants; recursion depth named.
- [ ] No `datetime.today()` or other ambient inputs; dates arrive as data.
- [ ] Unit-typed values throughout; no bare-number lengths or angles.
- [ ] Counters/state few, named, and updated at designed points only.
- [ ] Packages pinned exactly; formatter chosen (one) and its check gate green.
- [ ] `typst compile` clean; the rendered pages were actually read.
