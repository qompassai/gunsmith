---
name: local-tiger-style-typescript
description: >
  Write or review TypeScript code in the Owner's Tiger Style: safety-first TypeScript standard with explicit contracts, assertions, bounded work, and disciplined ownership. Applies whenever TypeScript is written, regenerated, refactored, reviewed, or debugged under the strict profile TypeScript 7.0+ (native compiler; 6.0 retained only as the API sidecar for tooling) and a current ES target (ES2025-era; set target/rootDir/types explicitly), for Node services and Deno projects alike. Toolchain pairing: ts_ls (against the 6.x API, or TypeScript 7's bundled native language server; deno_ls for Deno) for LSP, biome for formatting and linting, the Node DAP adapter for debugging. Covers contract-first design, strict null handling, exhaustive switches, bounded async work, and half-adversarial test splits. Catches any-casts, unhandled promises, and non-exhaustive narrowing. See references/TIGER_STYLE_TYPESCRIPT.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Node.js (or Deno) with typescript-language-server (ts_ls against the 6.x API, or TypeScript 7's bundled native language server; deno_ls for Deno), biome, and a Node DAP adapter for full LSP, formatting, and debugging. Built for Neovim with the Owner's diver config (lsp/ts_ls, formatters/biome, lua/dap/node); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    evidence:
        strength: independent
        supporting-families: 1
        maturity: provisional
    language: typescript
    lsp: ts_ls
    formatter: biome
    dap: node
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style TypeScript

## Purpose

Apply the Owner's Tiger Style standard to TypeScript code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_TYPESCRIPT.md](references/TIGER_STYLE_TYPESCRIPT.md);
this file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-typescript/SKILL.md (~1932 est. tokens)
- references/TIGER_STYLE_TYPESCRIPT.md — 36059 bytes
- skill.yaml — 1164 bytes
