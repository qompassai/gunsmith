---
name: local-tiger-style-ruby
description: >
  Write or review Ruby code in the Owner's Tiger Style: safety-first Ruby standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Ruby - especially scripts, CLIs, services, Rake tasks, and Chef cookbooks. Toolchain pairing: ruby-lsp for LSP (diagnostics, completion, code actions, RuboCop integration), RuboCop for linting and autocorrect formatting (rubyfmt and standardrb also catalogued in Diver), rdbg (the debug gem) for DAP debugging. Covers frozen string literals everywhere, exception discipline (never rescue Exception), nil-vs-false absence semantics, pattern matching without fallthrough surprises, bounded I/O and retries, GVL-aware concurrency, and half-adversarial test splits. Trigger keywords: frozen_string_literal, RuboCop, rescue, GVL, Ractor, pattern matching, Data.define, Prism. See references/TIGER_STYLE_RUBY.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Ruby 3.4 (the house toolchain: ruby 3.4.10 with the Prism parser) with ruby-lsp and RuboCop for full LSP and lint support, and rdbg for DAP. Built for Neovim with the Owner's diver config (lsp/ruby_ls, formatters/rubocop, linters/rubocop, lua/dap/ruby); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: ruby
    lsp: ruby-lsp
    formatter: rubocop
    dap: rdbg
    scip_indexer: scip-ruby
allowed-tools: Read Edit Bash
---


# Tiger Style Ruby

## Purpose

Apply the Owner's Tiger Style standard to Ruby code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_RUBY.md](references/TIGER_STYLE_RUBY.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-ruby/SKILL.md (~1947 est. tokens)
- references/TIGER_STYLE_RUBY.md — 45098 bytes
- skill.yaml — 1169 bytes
