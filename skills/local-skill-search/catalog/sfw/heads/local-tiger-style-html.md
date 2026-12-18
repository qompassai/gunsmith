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
content_label: sfw
metadata:
    language: html
    lsp: vscode-html-language-server,superhtml
    formatter: superhtml
    dap: firefox-debug-adapter
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-html/SKILL.md (~1952 est. tokens)
- references/TIGER_STYLE_HTML.md — 67098 bytes
- skill.yaml — 1331 bytes
