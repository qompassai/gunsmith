---
name: local-tiger-style-css
description: >
  Write or review CSS in the Owner's Tiger Style: safety-first CSS standard with explicit contracts, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging hand-authored CSS - especially production stylesheets for content sites and web applications, not framework-generated output. Toolchain pairing: vscode-css-language-server (css_ls) for LSP, stylelint for linting, prettier (prettierd) for formatting. Covers the cascade as a contract system with @layer architecture and specificity budgets, custom properties as the design-token layer, flex/grid layout with intrinsic sizing and container queries, state design including :focus-visible, compositor-only animation with reduced motion as law, and half-adversarial test splits. Trigger keywords: cascade, specificity, @layer, custom properties, container queries, :has(), stylelint, reduced motion, forced colors. See references/TIGER_STYLE_CSS.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires vscode-css-language-server, stylelint, and prettier for full LSP, lint, and formatting support. No CSS DAP adapter is configured in the estate; interactive debugging is browser DevTools against the same contracts. Built for Neovim with the Owner's diver config (lsp/css_ls, linters/stylelint, formatters/prettier, lua/config/lang/css); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: css
    lsp: vscode-css-language-server
    formatter: prettier
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style CSS

## Purpose

Apply the Owner's Tiger Style standard to hand-authored CSS. Priority order,
always: **Safety > Performance > Developer Experience.** In CSS, safety
means the page renders predictably for every user — including keyboard
users, forced-colors users, and users who asked their system for reduced
motion — and that a stylesheet change cannot silently restyle a page it
was never aimed at. The full guide lives in
[references/TIGER_STYLE_CSS.md](references/TIGER_STYLE_CSS.md); this file
is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-css/SKILL.md (~2002 est. tokens)
- references/TIGER_STYLE_CSS.md — 57905 bytes
- skill.yaml — 1186 bytes
