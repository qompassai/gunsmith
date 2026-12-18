---
name: local-tiger-style-csharp
description: >
  Write or review C# code in the Owner's Tiger Style: safety-first C# standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging C# - especially engine-facing libraries and gameplay code (Unity/Godot export targets) and plain .NET tools and services. Toolchain pairing: the Roslyn language server (Microsoft.CodeAnalysis.LanguageServer) for LSP (diagnostics, completions, code actions), CSharpier for formatting, netcoredbg for DAP debugging. Covers contract-first design, nullable-reference-type discipline, bounded async work, exception policy, and half-adversarial test splits. Trigger keywords: nullable, async, ConfigureAwait, IDisposable, LINQ, record, pattern matching, Span. See references/TIGER_STYLE_CSHARP.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires the .NET 10 SDK (LTS) with the Roslyn language server (Microsoft.CodeAnalysis.LanguageServer), CSharpier pinned as a dotnet tool, and netcoredbg for full LSP, formatting, and DAP support. Built for Neovim with the Owner's diver config (lsp/roslyn_ls, formatters/csharpier, lua/dap/csharp); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    evidence:
        strength: independent
        supporting-families: 1
        maturity: provisional
    language: csharp
    lsp: roslyn_ls
    formatter: csharpier
    dap: netcoredbg
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style C#

## Purpose

Apply the Owner's Tiger Style standard to C# code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_CSHARP.md](references/TIGER_STYLE_CSHARP.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-csharp/SKILL.md (~2223 est. tokens)
- references/TIGER_STYLE_CSHARP.md — 64803 bytes
- skill.yaml — 952 bytes
