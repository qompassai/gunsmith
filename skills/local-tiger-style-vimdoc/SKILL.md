---
name: local-tiger-style-vimdoc
description: >
  Write or review Vim help files (vimdoc) in the Owner's Tiger Style: safety-first
  standard for plugin documentation with a verified tag graph, bounded width,
  and deterministic indexes. Use when writing, regenerating, reviewing, or
  debugging doc/*.txt help files, help tags, or plugin documentation for Vim
  or Neovim. Toolchain pairing: vimdoc-language-server for LSP (catalogued in
  Diver; binary not installed on the reference machine at verification time),
  :helptags in Vim/Neovim as the index gate; no formatter is catalogued for
  vimdoc - the 78-column format and the modeline discipline in this guide are
  the format. No DAP - a document format has no debugger. Covers tag grammar
  and namespacing, the link graph as an assertion system, section anatomy,
  code blocks, the tw=78 modeline footer, Neovim's strict vimdoc subset, and
  half-adversarial test splits (duplicate tags, dead links, width violations).
  Trigger keywords: vimdoc, help file, doc/*.txt, helptags, *tag*, |link|,
  ft=help.
license: Apache-2.0
compatibility: >
  Requires Vim 9.2 or Neovim 0.13 for :helptags gates (both verified on the reference machine, 2026-10-17). vimdoc-language-server is catalogued in the Owner's diver config (lsp/vimdoc_ls.lua, filetype help) but its binary was not installed on the reference machine at verification time, so LSP support is declared, not assumed present. Built for Neovim with the Owner's diver config; usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: vimdoc
    lsp: vimdoc-language-server
    formatter: not-configured
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Vimdoc

## Purpose

Apply the Owner's Tiger Style standard to Vim/Neovim help files. Priority
order, always: **Safety > Performance > Developer Experience.** The
full guide lives in
[references/TIGER_STYLE_VIMDOC.md](references/TIGER_STYLE_VIMDOC.md);
this file is the operational core. When the two disagree, the full
guide wins. A help file is a contract with a reader who is usually
mid-problem: every tag must resolve, every example must run, and the
index (`doc/tags`) must be regenerable from the text alone.

## Workflow

1. Declare the target before writing: Vim runtime style, Neovim
   (which documents against a strict vimdoc subset for its HTML
   rendering), or dual-target plugin docs. The strictest target's
   rules govern shared text.
2. Lay the file out by the runtime anatomy: header line with the
   file's own tag, a contents list of `|links|`, sections in reading
   order with namespaced tags, and the `tw=78` modeline as the last
   line.
3. Assert with the format's assertion systems: `:helptags` for the
   index (watching its output — it reports E154 duplicate tags
   without failing the command), and a link check that every
   `|target|` in the file is defined by a `*tag*` somewhere the
   reader's `:help` can reach.
4. Bound everything: 78-column display width (per the runtime's own
   style rule), one topic per section, a file a reader can search,
   tags unique across the whole `doc/` directory — not just the file.
5. Review against the checklist below before calling the docs done.
   Ship the help with the code it documents, in the same change.

## Operating Rules

- **Contracts first.** Every section answers: what the reader can do
  after reading it, which function/command/option it documents (with
  the exact spelling the code defines), and what remains true about
  defaults and errors. Documentation that describes a neighbour of
  the real behaviour is worse than none.
- **Tags are the public API of the text.** A `*tag*` is defined once,
  namespaced by the plugin (`*figment-words*`), spelled identically
  everywhere it is linked (`|figment-words|`), and never renamed
  silently — a rename breaks every external reference, so it ships
  with the old tag kept as an alias line or not at all.
- **The link graph must close.** Every `|link|` resolves to a tag in
  this plugin's docs or a named external doc (Vim's runtime, another
  plugin whose docs are a declared dependency). A link to a tag that
  exists only on the author's machine is a broken promise in print.
- **Width is a format rule, not a taste:** body text wraps at 78
  display columns (tabs count by `ts=8`); code blocks and tag lines
  obey it too. The modeline footer (`vim:tw=78:ts=8:noet:ft=help:norl:`)
  is the last line of every file — the runtime's own convention, by
  a 153-of-157 majority in Vim 9.2's shipped docs.
- **Section anatomy is fixed:** a heading in capitals starting at
  column 1, its tag right-aligned on the heading line (tabs do the
  aligning), body indented by convention not by tabs, a `>` code
  block for examples that must not wrap, closed by `<` at column 1.
- **Examples are code.** Every example in a help file is copied from
  something that ran — the function's real signature, the command's
  real output shape. An example with a plausible-but-invented
  argument is a bug report the reader files against the plugin.
- **One statement of fact per fact.** Defaults, bounds, and error
  behaviour are stated once, in the owning section, and linked from
  elsewhere — two statements of one default will diverge at the
  next edit.
- **Say it plainly** (the Neovim documentation rule): active voice,
  the reader's task first, no marketing adjectives in reference
  text. personality lives in the guide's examples, not in place of
  information.
- **The tags file is generated state.** `doc/tags` is produced by
  `:helptags`, never edited by hand; whether it is committed is a
  repository decision recorded once (plugin managers regenerate it;
  archives may need it committed), and the committed form is
  regenerated, never patched.
- **Comments in the text are the text.** Help files have no comment
  syntax separate from content: an editorial note left in the file
  is published. Notes to self live in the commit, not the doc.

## Output Contract

Vimdoc you produce for the Owner must: carry its own tag on the header
line and the `tw=78` modeline as its last line, keep every line
within 78 display columns, define every tag exactly once in the
`doc/` directory, resolve every `|link|` it makes, namespace tags
by plugin, pass a `:helptags` run with clean output (no E154), and
pass the review checklist.

## Review Checklist

- [ ] Target declared; strictest target's subset respected.
- [ ] Header tag present; contents list links all resolve.
- [ ] Every tag defined once, namespaced, spelled identically at links.
- [ ] Lines ≤ 78 display columns (tabs at ts=8); modeline footer exact.
- [ ] Examples copied from real runs; signatures match the code.
- [ ] Defaults and errors stated once, in their owning sections.
- [ ] `:helptags` output clean (E154 watched in text, not exit code).
- [ ] `doc/tags` regenerated (and committed, if that's the repo's rule).
