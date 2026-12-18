# Naming, Formatting, Documentation, and Dependencies

Detail for [TIGER_STYLE_POWERSHELL.md](TIGER_STYLE_POWERSHELL.md). Open when naming, formatting, documenting, or adding a module dependency.

## 22. Naming

Functions: approved `Verb-Noun`, PascalCase, singular nouns, verb checked
against `Get-Verb`. Parameters: PascalCase full words matching domain cmdlet
vocabulary (`-ComputerName`, `-LiteralPath`, `-TimeoutSeconds`); switches are
positive statements; an inverting boolean needs a name that survives being
read aloud in review. Variables: PascalCase across function boundaries,
camelCase acceptable for tight locals; units and meaning in the name
(`$LogBytesMax`, `$DeadlineUtc`), never `$x`, `$temp2`, `$data`. Bounds named
for resource and limit (`$ItemCountMax`, `$JobCountMax`, `$RetryCountMax`) so
§5 audits from names alone. Files follow the function shipped
(`Get-WidgetStatus.ps1`, `Get-WidgetStatus.Tests.ps1`); module names are
stable product names. **No aliases in code** (`gci`, `?`, `%`, `iex` are prompt
shorthand) — spell `Invoke-Expression` so §18's ban is greppable.

## 23. Formatting

One formatter, configured once, checked in CI: **`Invoke-Formatter`**
(PSScriptAnalyzer formatting rules, the PowerShell Editor Services engine)
fed by a checked-in `PSScriptAnalyzerSettings.psd1`. Shape: 4-space indent,
open braces same line (`CodeFormattingOTBS` preset as starting point);
100-column review target, indivisible strings/URLs may exceed; one statement
per line; pipeline stages break at the pipe per the settings file, not the
author's mood. Encoding is formatting because it changes bytes: UTF-8 without
BOM — **Legacy (5.1):** with BOM (§2). Line endings set by `.gitattributes`,
not the last editor. Never two formatters in sequence, never hand-align what
the formatter owns; formatter/reviewer disagreement changes the settings file
once, deliberately, repo-wide.

## 24. Comments and Documentation

Comment-based help is the documentation contract: every exported function
carries `.SYNOPSIS`, `.DESCRIPTION`, one `.PARAMETER` per parameter, `.EXAMPLE`
blocks that actually run, `.OUTPUTS` matching §12's stable shape. Modules
published beyond the estate add platyPS external XML help generated from that
same source, so the two cannot drift. Body comments explain *why* — the bound
chosen, the tool quirk, the legacy difference; a comment restating the line
below it is deleted in review. Diagnostics use their streams: `Write-Verbose`
narration, `Write-Information` capturable data, `Write-Warning` for what a
human must see. `Write-Host` belongs to interactive prompts and installers
addressing a person; `PSAvoidUsingWriteHost` keeps it out of reusable code.
Secrets never appear in any stream (§18) — verbosity is not a waiver.

## 25. Dependencies

A gallery module is code executed with your authority. **Pin versions:**
`RequiredVersion` (or reviewed range with `MaximumVersion`) in manifests; CI
installs exact versions with PSResourceGet (`Install-PSResource`); a bump is a
reviewed diff, not a `-Force` side effect. **Prefer in-box and estate
modules;** a new gallery dependency answers what it does that in-box cmdlets
do not, who maintains it, and when it was last released. **Trust is configured,
not clicked:** repository trust (`Set-PSResourceRepository
-InstallationPolicy Trusted`) set deliberately in setup documentation, never
flipped mid-incident to make an install proceed. **`#Requires -Modules`**
states the floor in the file, failing at launch clearly instead of mid-run
confusingly. Install-time and import-time code both execute: review a module's
scripts before first install on a machine that matters, as §27 requires
reviewing an AUR build script.
