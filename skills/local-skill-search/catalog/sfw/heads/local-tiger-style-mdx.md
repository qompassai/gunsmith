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
content_label: sfw
metadata:
    language: mdx
    lsp: mdxana
    formatter: prettier
    dap: not-applicable
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-mdx/SKILL.md (~1870 est. tokens)
- references/TIGER_STYLE_MDX.md — 45535 bytes
- skill.yaml — 1339 bytes
