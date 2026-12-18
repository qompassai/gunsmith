---
name: local-tiger-style-mdx
description: >
  Write or review MDX documents in the Owner's Tiger Style: safety-first standard
  treating an .mdx file as code that renders - bounded ESM, contracted
  components, and prose that survives the parser. Use when writing,
  regenerating, reviewing, or debugging MDX for documentation sites, content
  pages, or component-driven articles. Toolchain pairing: mdxana for LSP (per
  Diver's LANG_TODO tracker - the MDX analyzer entry), prettier for formatting
  (Diver: prettierd then prettier), markdownlint-cli2 and rumdl for linting
  (Diver registers both for markdown.mdx; its alex linter carries an explicit
  MDX mode); no DAP - a document format has no debugger. Covers MDX 3 format
  discipline (blank-line interleaving, escapes, ESM placement), frontmatter as
  a plugin-owned contract, component contracts and prop bounds, the rule that
  MDX is code and never a safe container for untrusted text, and
  half-adversarial test splits. Trigger keywords: MDX, JSX, frontmatter,
  components prop, mdx-analyzer, remark, rehype, expression.
license: Apache-2.0
compatibility: >
  Requires an MDX 3 toolchain (Node 16+; Node 22 on primo at census) for compile checks, and prettier (3.8.1 on primo) for the format gate. Built for Neovim with the Owner's diver config (formatters prettierd/prettier for the mdx filetype; linters markdownlint-cli2 and rumdl for markdown.mdx; alex with --mdx mode); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: mdx
    lsp: mdxana
    formatter: prettier
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style MDX

## Purpose

Apply the Owner's Tiger Style standard to MDX documents. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in
[references/TIGER_STYLE_MDX.md](references/TIGER_STYLE_MDX.md); this
file is the operational core. When the two disagree, the full guide
wins. An `.mdx` file is not markdown with decorations: it is a program
(ESM + JSX + expressions) whose output is a page — so it gets the
family's program treatment: contracts on the parts, bounds on the
data, and no hidden behaviour from the parser.

## Workflow

1. Declare the pipeline before writing: MDX version (3 is current),
   what compiles the file (@mdx-js/mdx directly, or the site's
   framework), and **which plugins provide frontmatter and syntax
   extensions** — MDX itself has neither; both arrive via plugins
   the project names.
2. Lay the file out in canonical order: frontmatter block (if the
   pipeline provides it), the ESM block (imports, then exported
   constants — all of it at the top), then prose with components.
   No imports appear after content begins.
3. Write the contracts down: the frontmatter schema (keys, types,
   which are required), the document's component set with each
   component's prop contract, and the data expressions may read
   (exported constants, or `props` — never ambient state).
4. Bound everything with named limits: file size, import count,
   component instances, items in any rendered list, JSX depth. A
   docs page renders per build (per request in some pipelines);
   an unbounded list is an unbounded page.
5. Review against the checklist below, then run the gates: the
   file compiles, prettier is clean, the markdown linters pass,
   and the frontmatter validates against its schema.

## Operating Rules

- **Contracts first.** Every document answers: which frontmatter
  keys exist and what absence means, which components are in scope
  and their prop contracts, what data expressions may read, and
  what a missing value produces (a stated fallback, never a blank).
- **MDX is code.** Compiling an `.mdx` file executes its ESM and
  expressions in the build's trust domain. Untrusted MDX is never
  compiled, evaluated, or "sanitised" — it is rejected as a format
  (§18 of the guide); outside content arrives as markdown or data.
- **Interleaving discipline:** block JSX and block expressions are
  separated from surrounding prose by blank lines; markdown inside
  a block component sits on its own lines between blank lines. A
  `<` or a bare `{` in prose is a parser event, not punctuation —
  write `&lt;`/`\{` (or reword) where text is meant.
- **Comments are `{/* … */}`.** HTML comments are not MDX syntax and
  fail the compile; the expression-comment form is the only one.
- **Components are contracts.** PascalCase names, props typed by the
  component's own documentation, bounded list props, and a missing
  required prop is a build-time failure the component raises — not a
  quietly empty box on the page. Unknown components are compile or
  render failures in MDX 3 pipelines; the document's component set is
  closed and listed (§33 of the guide).
- **Absence discipline:** a missing frontmatter key, an absent prop,
  and an explicitly empty value are three states; the document and
  its components state which each produces. `props` fields a layout
  relies on are required by the schema, not hoped for.
- **Names:** files `lower-kebab-case.mdx` matching the route or the
  topic; components `PascalCase`; exported data constants and
  frontmatter keys `camelCase` (or the framework's declared
  convention — one per site, stated).
- **Expressions stay boring:** lookups, counts, and formatting of
  data the file exports or receives. No I/O, no date-of-now, no
  randomness — a page that changes per build is a determinism
  defect (§17 of the guide). Heavy logic moves into a component.
- **Formatting:** prettier is the formatter (Diver: prettierd first,
  then prettier, for the mdx filetype); its output is the standard.
  One formatter; never hand-wrap prose against it.
- **Prose lint is a gate, not taste:** markdownlint-cli2 / rumdl for
  structure (Diver registers both for `markdown.mdx`); alex for
  insensitive wording where adopted. Lint exceptions are configured
  in the linter's file with a reason, never sprinkled as disable
  comments through documents.
- **Comments explain why** — in prose, comments are rare: a
  note-to-self comment is a defect with a date and an owner,
  not documentation.

## Output Contract

MDX you produce for the Owner must: compile under the declared MDX 3
pipeline, carry its ESM in one block at the top, declare its
frontmatter against the site's schema with absence semantics
stated, use only the closed component set within prop contracts,
keep expressions pure and bounded, be prettier-clean, pass the
markdown linters, and pass the review checklist.

## Review Checklist

- [ ] Pipeline declared: MDX version, compiler, and the plugins that
      provide frontmatter and any syntax extensions.
- [ ] ESM block single, at the top; no imports after content.
- [ ] Frontmatter matches the schema; required keys present; absence
      semantics stated for the optional ones.
- [ ] Component set closed and listed; props within contract; list
      props bounded by a named limit.
- [ ] Block JSX/expressions blank-line separated; prose `<`/`{`
      escaped or reworded; comments in `{/* */}` form only.
- [ ] Expressions pure: no I/O, no now, no randomness; heavy logic in
      components or build-time data.
- [ ] Compiles clean; prettier clean; markdown linters pass; alex
      findings resolved or configured away with reasons recorded.
- [ ] Untrusted-author content never enters as MDX (§18 of the guide).
