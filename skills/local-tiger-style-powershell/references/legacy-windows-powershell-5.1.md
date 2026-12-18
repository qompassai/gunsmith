# Windows PowerShell 5.1 — The Legacy Lane

Detail for §2 of [TIGER_STYLE_POWERSHELL.md](TIGER_STYLE_POWERSHELL.md). Open when a script must run under 5.1 or a 5.1 divergence is in question. Source tags [S9]/[S10] are defined in `tooling-arch-and-sources.md`. 5.1 is never a target and never silently assumed.

## The legacy lane: Windows PowerShell 5.1

Windows PowerShell 5.1 (Desktop edition, built on .NET Framework) ships
in-box with Windows and is governed by the Windows lifecycle; Microsoft
no longer updates it with new features, and its support runs through
Windows support channels [S9] [S10]. It is **not a target**. It survives
in this guide as one explicitly marked compatibility lane, for the
scripts that must still run under it:

- A script enters the lane by an explicit decision, recorded in its
  header. Nothing enters by accident, and nothing outside the lane is
  written to the 5.1 subset.
- A legacy-lane script is written to the 5.1 subset, encoded UTF-8
  **with BOM** (5.1 misreads BOM-less UTF-8 as the legacy ANSI code
  page), and tested on 5.1 itself — passing on 7.x proves nothing about
  5.1. Silence is the bug: 5.1 parses most 7.x scripts just far enough
  to fail somewhere expensive.
- Everywhere else in this guide, 5.1 is mentioned only where behavior
  genuinely differs, in a note marked **Legacy (5.1)**. Where behavior
  is identical on both lines, the guide says nothing about 5.1 at all.

The divergences that bite:

| Capability | pwsh 7.x (this guide's answer) | Legacy lane: Windows PowerShell 5.1 |
| --- | --- | --- |
| Ternary `?:`, null-coalescing `??`, null-conditional `?.` | Yes | No |
| Pipeline chain operators `&&`, `||` | Yes | No |
| `ForEach-Object -Parallel` | Yes | No |
| Default file encoding from cmdlets | UTF-8, no BOM | Varies by cmdlet (ASCII to UTF-16LE) |
| Encoding piped to native commands (`$OutputEncoding`) | UTF-8, no BOM | ASCII |
| FileSystem byte reads | `-AsByteStream` | `-Encoding Byte` (removed in 7.x) |
| Native argument passing | `$PSNativeCommandArgumentPassing`: `Windows` on Windows, `Standard` on non-Windows (7.3+) | Legacy quoting |
| `$PSNativeCommandUseErrorActionPreference` | Yes (7.4+) | No |
| Module discovery | `Microsoft.PowerShell.PSResourceGet` in-box (7.4+) | PowerShellGet |
| Executable | `pwsh.exe` | `powershell.exe` |

The legacy lane also carries surface that 7.x removed: the WMI v1
cmdlets (`Get-WmiObject` and family — the 7.x answer is the CIM
cmdlets), the `*-EventLog` cmdlets (the 7.x answer is `Get-WinEvent`),
the `*-Transaction` cmdlets, snapins, and PowerShell Workflow [S10].
Code on the primary line that needs a 5.1-only module does not move
into the lane; on Windows it imports the module through the Windows
PowerShell compatibility feature (`Import-Module
-UseWindowsPowerShell`) as a deliberate, documented exception [S10].
