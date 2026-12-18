---
name: local-tiger-style-powershell
description: >
  Write or review PowerShell in the Owner's Tiger Style: safety-first PowerShell standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging PowerShell - especially Windows automation, build/release scripts, and cross-platform tooling for the light-show and phlow Windows targets. Toolchain pairing: PowerShell Editor Services for LSP, PSScriptAnalyzer for linting (zero findings), Invoke-Formatter for formatting, the PowerShell Editor Services debug adapter for DAP debugging. Covers contract-first design, strict mode with a Stop error contract, pipeline object discipline, null and unwrapping discipline, bounded jobs and parallel work, native-command exit discipline, and half-adversarial test splits. Trigger keywords: pwsh, Set-StrictMode, ErrorActionPreference, LASTEXITCODE, splatting, pipeline unwrapping, PSScriptAnalyzer, Pester, ShouldProcess. See references/TIGER_STYLE_POWERSHELL.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires pwsh 7.x (7.6 LTS is the house target) with PowerShell Editor Services, PSScriptAnalyzer, and Pester for full LSP, lint, formatting, DAP, and test support. Windows PowerShell 5.1 appears only as the guide's named legacy-compatibility lane (§2 of the full guide), never as a target or a silent assumption. Built for Neovim with the Owner's diver config (lua/dap/powershell for the debug adapter); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: powershell
    lsp: powershell-editor-services
    formatter: invoke-formatter
    lint: psscriptanalyzer
    dap: powershell-editor-services
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style PowerShell

## Purpose

Apply the Owner's Tiger Style standard to PowerShell code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_POWERSHELL.md](references/TIGER_STYLE_POWERSHELL.md);
this file is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Target `pwsh` 7.x (Core edition, 7.6 LTS) by default: declare it in
   the script header and enforce it with `#Requires -Version` /
   `#Requires -PSEdition Core`. Windows PowerShell 5.1 (Desktop edition)
   is supported only inside the full guide's legacy lane (§2): a script
   enters it by explicit decision, is written to the 5.1 subset, and is
   tested on 5.1 itself. Never write code that silently assumes one host
   and runs on the other.
2. Lay the script out top-to-bottom: comment-based help, `#Requires`,
   `[CmdletBinding()] param(...)`, `Set-StrictMode -Version Latest`,
   `$ErrorActionPreference = 'Stop'`, bound constants, helper functions,
   then the main body. A script must not depend on profile state; automation
   runs it with `-NoProfile`.
3. Validate external input with explicit guards that `throw` a terminating
   error. Parameter validation attributes (`[ValidateRange()]`,
   `[ValidateNotNullOrEmpty()]`, `[ValidateScript()]`) are contracts, not
   decoration. Assertions exist only in tests (Pester); shipped code
   rejects bad input by throwing, never by hoping.
4. Bound everything with named constants: item counts, file bytes,
   recursion depth, job and runspace counts, retries, timeouts, captured
   output. PowerShell enumerates happily until the disk or the session
   dies; the bound is the author's job.
5. Review against the checklist below before calling the code done, with
   PSScriptAnalyzer at zero findings and the formatter applied.

## Operating Rules

- **Contracts first.** Every function answers: permitted inputs, rejected
  inputs, max work, what state changes, who owns each resource, failure
  behavior. State whether failure leaves state unchanged or partial.
- **Strict contract:** `Set-StrictMode -Version Latest` and
  `$ErrorActionPreference = 'Stop'` at the top of every script and module.
  Pass explicit `-ErrorAction Stop` on fallible calls whose failure the
  caller must not miss. Non-terminating errors are how scripts report
  success while doing nothing.
- **Pipeline of objects.** The pipeline carries typed objects end to end.
  Never parse formatted output; `Format-Table`, `Format-List`, and friends
  exist only at the display boundary, as the last pipeline stage before a
  human. Select, filter, and measure on objects.
- **Errors:** `throw` / `try` / `catch` / `finally` for terminating
  failures; rethrow with context rather than swallowing. Catch only what
  the layer can interpret. A caught failure must not fall through to an
  exit code of 0.
- **Native commands:** capture `$LASTEXITCODE` immediately after the call,
  before anything else runs. Set `$PSNativeCommandUseErrorActionPreference
  = $true` (7.4+) in strict scripts, or check the code by hand — but never
  neither. A nonempty stderr is not by itself a failed exit.
- **Absence discipline:** compare `$null` on the left — `$null -eq $value`
  — because `-eq` against a collection is a filter, not a test. Distinguish
  `$null`, `''`, `@()`, and a single unwrapped scalar; force array context
  with `@(...)` wherever a count or index follows. `0` and `$false` are
  valid values, not absence.
- **Bound everything.** No unbounded recursion, enumeration, job creation,
  or retry. Cap `Get-ChildItem -Recurse` with depth/count budgets;
  `Wait-Job -Timeout` and `ForEach-Object -Parallel -ThrottleLimit` are
  the shapes of bounded waiting and bounded fan-out.
- **Names:** approved verbs only (`Get-Verb`), `Verb-Noun` PascalCase
  functions, PascalCase parameters, units in names (`$SizeBytes`,
  `$TimeoutSeconds`), bound constants with `Max`/`Min` suffixes. Full
  cmdlet names in scripts — aliases are an interactive convenience.
- **Formatting:** one formatter — `Invoke-Formatter` with the repository's
  checked-in settings file; 4-space indent, 100-column review target.
  UTF-8 encoding stated explicitly on every file write; only a
  legacy-lane file (§2 of the full guide) carries a BOM.
  PSScriptAnalyzer (with the formatting rules enabled) reports zero
  findings.
- **Functions:** advanced functions with `[CmdletBinding()]`, typed
  parameters, `[OutputType()]`, and comment-based help. State-changing
  functions declare `SupportsShouldProcess` and honor `-WhatIf` /
  `-Confirm`. Ordinary functions stay near or below 70 lines.
- **Resources:** one clear owner per file handle, job, runspace, and
  session. `try`/`finally` disposes `.NET` objects, removes jobs, and
  closes sessions on every path. Nothing relies on garbage collection
  timing for correctness.
- **Security:** execution policy is **not** a security boundary — say so
  wherever it comes up; it stops accidents, not attackers. The real
  boundaries are constrained language mode under AppLocker/WDAC,
  Authenticode signing where scripts are deployed, and least privilege.
  `Invoke-Expression` on untrusted input is banned. Credentials travel as
  `PSCredential` or through SecretManagement — never as plaintext strings,
  never in logs, never on a command line.
- **Processes:** build native argument lists deliberately and splat them;
  the `--%` stop-parsing token is a documented last resort, not a style.
  Every started process has an owner that waits with a timeout and reaps
  it; redirected output goes to bounded destinations.
- **Determinism:** hashtable enumeration order is not a contract — sort
  keys before serializing. Pin encoding, newlines, and culture-invariant
  formatting for anything persisted or compared; `Get-Random` never mints
  a token.
- **Comments explain why**, not what. Comment-based help carries the
  public contract: parameters, outputs, side effects, failure behavior.
  Diagnostics go through `Write-Verbose` / `Write-Information`, not
  `Write-Host`, in anything meant to be reused.

## Output Contract

PowerShell you produce for the Owner must: declare its host (pwsh 7.x by
default; 5.1 only inside the named legacy lane)
and run identically under `Set-StrictMode -Version Latest` with
`$ErrorActionPreference = 'Stop'`; validate input with throwing guards;
bound all enumeration, jobs, retries, and output with named constants;
keep objects in the pipeline until the display boundary; capture and
check every native exit code; dispose every owned resource in `finally`;
ship with comment-based help on exported functions; and pass the review
checklist with PSScriptAnalyzer at zero findings.

## Review Checklist

- [ ] Host declared (pwsh 7.x target; 5.1 only as the named legacy
      lane); `#Requires` present; no 7-only syntax in legacy-lane code.
- [ ] StrictMode Latest + Stop contract set; fallible calls carry explicit
      `-ErrorAction`; no caught failure exits 0.
- [ ] All enumeration, recursion, jobs, retries, and captures bounded by
      named constants.
- [ ] `$null` compared on the left; array unwrapping forced or handled;
      `$null` / `''` / `@()` / `0` / `$false` kept distinct.
- [ ] Pipeline carries objects; `Format-*` only at the display boundary;
      nothing parses formatted text.
- [ ] Every native call's `$LASTEXITCODE` captured immediately and acted
      on; argument lists built by splatting, not string glue.
- [ ] Paths from data use `-LiteralPath`; recursive deletes resolve and
      verify their root before running.
- [ ] No `Invoke-Expression` on untrusted input; no plaintext credentials;
      execution policy never cited as a security control.
- [ ] Every resource has one owner; `finally` disposes, removes, closes.
- [ ] Functions ≤ ~70 lines, lines ≤ 100 cols, one formatter, analyzer
      clean, comment-based help on exported functions.
