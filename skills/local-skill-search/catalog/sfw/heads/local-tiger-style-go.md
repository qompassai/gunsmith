---
name: local-tiger-style-go
description: >
  Write or review Go code in the Owner's Tiger Style: safety-first Go standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Go - especially CLIs, services, and tooling. Toolchain pairing: gopls for LSP (diagnostics, completions, code actions), gofmt and goimports for formatting, delve (dlv) for DAP debugging. Covers contract-first design, errors-as-values with %w wrapping, bounded goroutines and retries, and half-adversarial test splits. Trigger keywords: goroutine leak, data race, error wrapping, nil map, context cancellation, cgo. See references/TIGER_STYLE_GO.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires the Go toolchain with gopls, gofmt/goimports, and delve (dlv) for full LSP, formatting, and DAP support. Built for Neovim with the Owner's diver config (lsp/gopls, formatters/gofmt, lua/dap/go); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: go
    lsp: gopls
    formatter: gofmt
    dap: delve
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Go

## Purpose

Apply the Owner's Tiger Style standard to Go code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_GO.md](references/TIGER_STYLE_GO.md); this file is
the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-go/SKILL.md (~1671 est. tokens)
- references/TIGER_STYLE_GO.md — 33439 bytes
- skill.yaml — 903 bytes
