---
name: local-tiger-style-powershell
description: >
  Write or review PowerShell in the Owner's Tiger Style: safety-first PowerShell standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging PowerShell - especially Windows automation, build/release scripts, and cross-platform tooling for the light-show and phlow Windows targets. Toolchain pairing: PowerShell Editor Services for LSP, PSScriptAnalyzer for linting (zero findings), Invoke-Formatter for formatting, the PowerShell Editor Services debug adapter for DAP debugging. Covers contract-first design, strict mode with a Stop error contract, pipeline object discipline, null and unwrapping discipline, bounded jobs and parallel work, native-command exit discipline, and half-adversarial test splits. Trigger keywords: pwsh, Set-StrictMode, ErrorActionPreference, LASTEXITCODE, splatting, pipeline unwrapping, PSScriptAnalyzer, Pester, ShouldProcess. See references/TIGER_STYLE_POWERSHELL.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires pwsh 7.x (7.6 LTS is the house target) with PowerShell Editor Services, PSScriptAnalyzer, and Pester for full LSP, lint, formatting, DAP, and test support. Windows PowerShell 5.1 appears only as the guide's named legacy-compatibility lane (§2 of the full guide), never as a target or a silent assumption. Built for Neovim with the Owner's diver config (lua/dap/powershell for the debug adapter); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: powershell
    lsp: powershell-editor-services
    formatter: invoke-formatter
    lint: psscriptanalyzer
    dap: powershell-editor-services
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style PowerShell

## Purpose

Apply the Owner's Tiger Style standard to PowerShell code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_POWERSHELL.md](references/TIGER_STYLE_POWERSHELL.md);
this file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-powershell/SKILL.md (~2448 est. tokens)
- references/TIGER_STYLE_POWERSHELL.md — 66982 bytes
- skill.yaml — 1239 bytes
