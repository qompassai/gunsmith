---
name: local-tiger-style-php
description: >
  Write or review PHP code in the Owner's Tiger Style: safety-first PHP standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging PHP - especially CLIs, services, and web backends. Toolchain pairing: intelephense for LSP (diagnostics, completions), php-cs-fixer or Pint for formatting, Xdebug + php-debug for DAP debugging, PHPStan 2.3 or Psalm 6.19 for static analysis (one per project, named with its level). Covers contract-first design, strict_types discipline, exception discipline, superglobal hygiene, bounded I/O and retries, and half-adversarial test splits. Trigger keywords: strict_types, PDO, prepared statements, unserialize, superglobals, fibers, composer, PSR-4, Xdebug. See references/TIGER_STYLE_PHP.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires PHP 8.4+ with intelephense (LSP), php-cs-fixer or Laravel Pint (formatting), Xdebug + php-debug adapter (DAP), and PHPStan 2.3 (level: max) or Psalm 6.19 (errorLevel 1) (static analysis; one analyser per project). Current stable line is PHP 8.5. Built for Neovim with the Owner's diver config (lsp/intelephense_ls, formatters/phpcsfixer, lua/dap/php); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: php
    lsp: intelephense
    formatter: php-cs-fixer
    dap: xdebug
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style PHP

## Purpose

Apply the Owner's Tiger Style standard to PHP code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_PHP.md](references/TIGER_STYLE_PHP.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-php/SKILL.md (~2140 est. tokens)
- references/TIGER_STYLE_PHP.md — 31523 bytes
- skill.yaml — 997 bytes
