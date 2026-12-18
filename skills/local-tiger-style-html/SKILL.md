---
name: local-tiger-style-html
description: >
  Write or review HTML documents in the Owner's Tiger Style: safety-first HTML
  standard with explicit document contracts, validation as a gate, bounded
  document weight, and disciplined semantics. Use when writing, regenerating,
  refactoring, reviewing, or debugging HTML - especially hand-authored pages,
  templates that render to complete documents, and generated markup. Toolchain
  pairing: vscode-html-language-server (html_ls) for LSP, superhtml for strict
  spec validation, its LSP, and formatting, Firefox Debug Adapter; the Nu Html
  Checker (vnu) is the validation gate, with htmlhint and html-validate for
  accessibility lint. Covers contract-first document structure, landmarks and
  heading order, alt text as the null discipline of images, output encoding by
  context, CSP-compatible markup, forms as the state boundary, and
  half-adversarial test splits. Trigger keywords: doctype, landmarks, alt
  text, escaping, CSP, dialog, popover, form validation, semantic elements,
  target blank, iframe sandbox.
license: Apache-2.0
compatibility: >
  Requires the Nu Html Checker (vnu.jar, Java 17+, or the prebuilt vnu binary) for the validation gate, superhtml for strict checking and formatting, and vscode-html-language-server for full LSP support. Built for Neovim with the Owner's diver config (lsp/html_ls, lsp/superhtml_ls, lsp/htmlhint_ls, formatters/superhtml, lua/dap/firefox); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: html
    lsp: vscode-html-language-server,superhtml
    formatter: superhtml
    dap: firefox-debug-adapter
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style HTML

## Purpose

Apply the Owner's Tiger Style standard to HTML documents. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_HTML.md](references/TIGER_STYLE_HTML.md); this
file is the operational core. When the two disagree, the full guide wins.

An HTML document is a contract with four readers at once: the parser, the
accessibility tree, the crawler, and the human. Browsers recover silently
from almost every authoring error, so a page that "looks right" is not
evidence of anything. Validation is the gate that makes correctness
observable.

## Workflow

1. Declare the document contract up front: page purpose, the landmark
   outline (header/nav/main/footer), the heading order, and the named
   weight budgets (document bytes, DOM nodes, subresource counts). Write
   the outline before the content.
2. Author in semantic elements. Landmarks first, headings in order,
   lists for groups, tables only for tabular data, a real `button` for
   every action and a real `a` for every navigation.
3. Validate: the Nu Html Checker reports zero errors, SuperHTML check
   passes, and the semantic lint (htmlhint / html-validate) is clean.
   A browser rendering the page is not a validation result.
4. Check absence and security: every `img` carries an `alt` attribute
   (empty only when deliberately decorative), every control has a label,
   all interpolated content is encoded for its context, no inline event
   handlers, iframes are sandboxed.
5. Review against the checklist below before calling the document done.

## Operating Rules

- **Contracts first.** Every page answers: what is this document, what
  landmarks structure it, what does each form submit and where, who owns
  each subresource, and what renders when a resource fails. State the
  empty, loading, and error states, not just the full one.
- **Validation is a gate, not a suggestion.** vnu zero errors on the
  *assembled* document (fragments can validate alone and break the page).
  Warnings are triaged, not scrolled past. Pin the checker version.
- **Semantics over soup.** Reach for the native element with the behavior
  built in before a `div` plus scripting. Tables are for tabular data.
  A clickable `div` is a defect, not a pattern.
- **Absence discipline.** `alt` has three states and they are distinct:
  missing (a bug), empty (deliberately decorative), descriptive (content).
  Boolean attributes are presence-only — `disabled="false"` still
  disables. Placeholders are never labels. Empty containers get a
  deliberate empty state or are not rendered.
- **Encoding by context.** Text-node, attribute, URL, and script contexts
  each have a different escaping regime, owned by the templating layer.
  Never hand-concatenate untrusted strings into markup. Over-encoding is
  a bug too: double-encoded output is corrupted content.
- **CSP-compatible markup.** No inline event handlers, no `javascript:`
  URLs, no inline `style` attributes for behavior. If a strict
  Content-Security-Policy would break the page, the markup is wrong.
- **Forms are the state boundary.** `method` and `action` tell the
  truth: GET for queries, POST for mutation, never GET for a state
  change. Constraint attributes (`required`, `pattern`, `maxlength`)
  are hints for the user, never enforcement — the server revalidates.
- **Determinism.** Attribute order is stable and formatter-enforced.
  Generated markup is reproducible: same input, same bytes; no
  timestamps, random ids, or map-iteration order in output.
- **Formatting:** one formatter per document class — SuperHTML for
  complete documents (it accepts no configuration; that is the point).
  Never run two formatters in sequence on one file. Close every element
  explicitly; spec-legal omitted end tags hide typos.
- **Accessibility is structure, not decoration.** One `main`, heading
  levels never skipped, every control labeled, focus always visible,
  keyboard can reach and operate everything interactive. First rule of
  ARIA: use the native element; add ARIA only where native semantics
  run out. No ARIA is better than bad ARIA.
- **Performance:** declare `width`/`height` on images (layout stability),
  `loading="lazy"` below the fold only, `defer` on scripts, no
  synchronous third-party scripts, and a named byte budget per page.

## Output Contract

HTML you produce for the Owner must: validate with zero vnu errors on the
assembled document, open with `<!DOCTYPE html>` and `<html lang="...">`,
carry exactly the declared landmarks with headings in order, give every
image an `alt` attribute and every control a programmatic label, encode
all dynamic content for its context, contain no inline event handlers
or unsandboxed iframes, keep DOM order equal to reading order, respect
the named weight budgets, and pass the review checklist.

## Review Checklist

- [ ] Document contract declared: purpose, landmark outline, heading
      order, weight budgets.
- [ ] vnu reports zero errors on the assembled page; SuperHTML check
      and semantic lint clean; checker versions pinned.
- [ ] One `h1` policy followed; heading levels never skipped; DOM order
      is reading order is focus order; no positive `tabindex`.
- [ ] Every `img` has `alt` (empty only when decorative); every control
      has a label; every `iframe` has a `title` and a `sandbox`.
- [ ] No inline handlers, no `javascript:` URLs; `target="_blank"` is
      rare and carries `rel="noopener"`; external subresources carry
      SRI or are self-hosted.
- [ ] Forms: honest `method`/`action`, every submitting control named,
      `autocomplete` set on personal-data fields, server revalidates.
- [ ] Dynamic content encoded per context by the templating layer;
      nothing hand-concatenated.
- [ ] Images sized (`width`/`height`), lazy below the fold only; scripts
      deferred; byte and node budgets respected.
- [ ] Generated markup reproducible byte-for-byte; formatting is one
      tool's output, checked with `superhtml fmt --check`.
