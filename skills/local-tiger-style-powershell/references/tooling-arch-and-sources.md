# Arch Development, Repository Layout, and Sources

Detail for [TIGER_STYLE_POWERSHELL.md](TIGER_STYLE_POWERSHELL.md). Open when setting up the Arch toolchain, laying out a repository, or checking a version pin or source.

## 27. Arch Linux Development

The estate develops on Arch and ships to Windows, so `pwsh` on Linux is
the daily driver and the first line of defense: a script that passes on
Linux and fails on Windows usually failed over paths, case sensitivity,
or line endings — all cheaper to learn here.

- Install PowerShell from the AUR (`powershell` binary package) or from
  Microsoft's release tarball; either way, verify the download against
  the release's published SHA-256 hashes before installing. PowerShell
  Editor Services is likewise available as an AUR package
  (`powershell-editor-services`, 4.7.0). Review `PKGBUILD`, sources,
  and checksums before building any AUR package, as with every AUR
  install in this estate. [S6] [S8] Editor Services is the whole
  editor pairing, not only the language server: its debug adapter
  is also the estate's DAP debugging route (diver's
  `lua/dap/powershell`), so the version pinned here is the version
  the debugger runs.
- Build and test as an ordinary user; never `sudo pwsh` to work around
  a permissions fact that will differ on the target machine anyway.
- Cross-platform rules, enforced by running the gates on Linux: build
  paths with `Join-Path`, branch on `$IsWindows`/`$IsLinux` only where
  behavior genuinely differs, remember Linux filesystems are
  case-sensitive (a `Config.ps1`/`config.ps1` mismatch is invisible on
  Windows and fatal here), and keep `.ps1` line endings at LF in the
  repository with `.gitattributes` so checkouts do not churn.
- `pwsh` honors XDG locations on Linux (`~/.config/powershell` for the
  profile, `~/.local/share/powershell` for modules); keep configuration,
  caches, and state in their proper places and honor explicit overrides.
- The same gates run here as in Windows CI: `Invoke-ScriptAnalyzer` at
  zero findings, `Invoke-Formatter` check, and the Pester suite. A gate
  that only exists on one platform is a rumor on the other.
- Do not put credentials in the repository, a build cache, an
  environment dump, or a command line. Validation recipes run only
  after reviewing the repository and its pinned dependencies.

```powershell
pwsh --version
pwsh -NoProfile -Command "Invoke-ScriptAnalyzer -Path . -Recurse -Settings ./PSScriptAnalyzerSettings.psd1 -EnableExit"
pwsh -NoProfile -Command "Invoke-Pester -Path ./Tests -Output Detailed"
```

---

## 40. Suggested Repository Layout

A minimal PowerShell repository in this style:

```text
<module-name>/
    <ModuleName>.psd1            # manifest: explicit exports, pinned versions
    <ModuleName>.psm1            # implementation; public functions documented
    PSScriptAnalyzerSettings.psd1
    Tests/
        <FunctionName>.Tests.ps1 # Pester: validation + adversarial halves
    docs/
        TIGER_STYLE_POWERSHELL.md
    examples/
        Get-BoundedTotal.ps1     # the section 31 reference script
```

Standalone scripts live beside the work they automate, with the same
settings file and test discipline. Keep development-tool configuration,
dependency pins, and CI checks under version control. Keep generated
output, transcripts, caches, and credentials out of version control, and
record tool versions (`pwsh`, PSES, PSScriptAnalyzer, Pester) in CI
logs, with environment values redacted.

---

## 41. Sources

The supplied Tiger Style guides for Lua (version 1.0) and Python supply
the document structure and engineering priorities. Their
language-specific rules are adapted, not mechanically renamed. Primary
conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language and tool references (reviewed 2026-10-15; use documentation
matching your pinned version):

- **[S2]** [PowerShell current-version listing (PowerShell docs, community support page)](https://github.com/sdwheeler/powershell-docs/blob/HEAD/reference/docs-conceptual/install/community-support.md)
- **[S3]** [Install PowerShell on Windows — channels as reviewed 2026-10-15](https://learn.microsoft.com/en-us/powershell/scripting/install/install-powershell-on-windows?view=powershell-7.6)
- **[S4]** [about_PowerShell_Editions — Core vs Desktop, edition compatibility](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_editions?view=powershell-7.6)
- **[S5]** [What's new in PSScriptAnalyzer (1.25.0 current; 1.24.0 notes reviewed)](https://learn.microsoft.com/en-us/powershell/utility-modules/psscriptanalyzer/whats-new-in-pssa?view=ps-modules)
- **[S6]** [PowerShell Editor Services v4.7.0 release](https://github.com/PowerShell/PowerShellEditorServices/releases/tag/v4.7.0)
- **[S8]** [AUR: powershell-editor-services 4.7.0](https://aur.archlinux.org/packages/powershell-editor-services)
- **[S9]** [PowerShell support lifecycle — 7.6 LTS released 2026-03-18, supported until 2028-11-14; 7.5 and 7.4 (LTS) end of support 2026-11-10; Windows PowerShell 5.1 support runs through Windows](https://learn.microsoft.com/en-us/powershell/scripting/install/powershell-support-lifecycle)
- **[S10]** [Differences between Windows PowerShell 5.1 and PowerShell 7.x — removed cmdlets and modules, encoding changes, the `pwsh.exe` rename, Windows PowerShell compatibility](https://learn.microsoft.com/en-us/powershell/scripting/whats-new/differences-from-windows-powershell)
- **[S11]** [PowerShell releases — 7.6.7, 7.5.12, and 7.4.21 current on their lines; 7.7.0-preview.5 in preview](https://github.com/PowerShell/PowerShell/releases)

Release currency was verified against the publishers' own pages on
2026-10-15: PowerShell 7.6.7 (LTS), 7.5.12, and 7.4.21 were the current
builds on their lines and 7.7.0-preview.5 the current preview
[S11]; the support dates in §2 are Microsoft's published
end-of-support dates [S9]. Pester 6.1.0 was the current gallery line
(5.9.1 the last 5.x). Where a vendor page lagged the release it
describes, the release itself governed. The numeric limits, naming
choices, function-size review threshold, and example API are this
guide's policy choices, not
claims that the language specification mandates them.
