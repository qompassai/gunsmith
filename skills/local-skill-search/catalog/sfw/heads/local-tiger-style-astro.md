---
name: local-tiger-style-astro
description: >
  Write or review Astro code in the Owner's Tiger Style: safety-first Astro
  standard with explicit contracts, bounded build work, and disciplined
  ownership. Use when writing, regenerating, refactoring, reviewing, or
  debugging Astro - especially content sites, docs, and hybrid apps where
  pages must ship zero JavaScript by default and every byte of client code is
  a deliberate island. Toolchain pairing: the Astro language server for LSP,
  prettierd/prettier for formatting with the project's prettier-plugin-astro
  (Prettier cannot parse .astro without it), and astro check as the
  type/diagnostics gate; no DAP is catalogued for Astro in Diver. Covers
  frontmatter contract discipline, content-collection schema validation,
  island and hydration budgets, request-state isolation in server endpoints,
  set:html injection discipline, and half-adversarial test splits. Trigger
  keywords: Astro, islands, content collections, frontmatter, getStaticPaths,
  astro check, prettier-plugin-astro, set:html.
license: Apache-2.0
compatibility: >
  Requires Astro 7 (reference: 7.4.0) on Node.js 22 LTS with the Astro language server for LSP support; astro check additionally requires the @astrojs/check and typescript project dependencies. Built for Neovim with the Owner's diver config (lsp/astro_ls.lua, astro mapped to prettierd/prettier in the formatter map); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: astro
    lsp: astro
    formatter: prettier
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Astro

## Purpose

Apply the Owner's Tiger Style standard to Astro. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_ASTRO.md](references/TIGER_STYLE_ASTRO.md);
this file is the operational core. When the two disagree, the full
guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-astro/SKILL.md (~1859 est. tokens)
- references/TIGER_STYLE_ASTRO.md — 39834 bytes
- skill.yaml — 1415 bytes
