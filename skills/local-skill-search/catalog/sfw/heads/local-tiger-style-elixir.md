---
name: local-tiger-style-elixir
description: >
  Write or review Elixir code in the Owner's Tiger Style: safety-first Elixir standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Elixir - especially services, OTP processes, and data pipelines on the BEAM. Toolchain pairing: ElixirLS for LSP, mix format for formatting (Diver's mix_format adapter), Credo as the catalogued linter (run as the mix credo project task; no standalone binary), and the ElixirLS debug adapter for DAP. Covers contract-first design with {:ok, _}/{:error, _} results, pattern-match validation, atom-exhaustion discipline, bounded process and message work, supervision as a failure contract, and half-adversarial test splits. Trigger keywords: Elixir, OTP, GenServer, supervision, pattern matching, pipe, mix format, Credo, atom exhaustion. See references/TIGER_STYLE_ELIXIR.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Elixir 1.20 on Erlang/OTP 29 (reference build) with ElixirLS for LSP and DAP support. Built for Neovim with the Owner's diver config (lsp/elixir_ls.lua, formatters/mix_format.lua, linters/credo.lua, lua/dap/elixir.lua); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: elixir
    lsp: elixir-ls
    formatter: mix_format
    dap: elixir-ls
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Elixir

## Purpose

Apply the Owner's Tiger Style standard to Elixir. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_ELIXIR.md](references/TIGER_STYLE_ELIXIR.md);
this file is the operational core. When the two disagree, the full
guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-elixir/SKILL.md (~1776 est. tokens)
- references/TIGER_STYLE_ELIXIR.md — 43280 bytes
- skill.yaml — 1145 bytes
