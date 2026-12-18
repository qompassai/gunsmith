<!-- TIGER_STYLE_POWERSHELL.md — Independent language adaptation; no active scripts. -->
# Tiger Style for PowerShell

> **Safety first. Performance second. Developer experience third.**

**Target:** PowerShell 7.6 LTS (7.6.7, Core, .NET 10). **Legacy lane:** Windows
PowerShell 5.1, compatibility only (§2). **Review targets:** 100 columns;
ordinary functions near/below 70 lines. **Platforms:** Windows shipping targets
(light-show, phlow); Arch Linux development host. Detail: Detail Files below.

## 1. The Tiger Style Contract

An independent adaptation of TigerBeetle's Tiger Style (not an official
standard): (1) correctness, invariants, bounds, authority; (2) predictable
resource use, measured costs; (3) readable, reviewable, testable. Reveal
inputs, failure outcomes, maximum work, mutable state, owners, postconditions.
A clean PSScriptAnalyzer run is evidence, not a trust boundary — only the
script's guards stand between bad input and a state-changing command. **MUST**
= safety requirement; **SHOULD** = default changeable with documented reason.
Size targets are review aids; never damage formatter output for a metric.

Per public operation record **input → validation → bounded computation →
validated change → commit → cleanup**, and whether failure leaves state
unchanged, partial (nine files changed, tenth failed), or needing recovery.

## 2. Language and Runtime Assumptions

Declare edition, minimum version, supported versions, and OSes in the header;
enforce with `#Requires`. Primary line `pwsh` 7.x: 7.6 LTS (7.6.7, Core,
.NET 10, supported until 2028-11-14), 7.7 in preview; 7.4/7.5 left support
2026-11-10 and are migration sources, not targets (pins reviewed 2026-10-15;
sources in the tooling detail file). A 7-only script opens with
`#Requires -Version 7.0 -PSEdition Core`. Never assume profile, current
directory, or execution policy; automation invokes `-NoProfile -File`.

**Legacy lane (5.1):** Windows PowerShell 5.1 (Desktop, .NET Framework) ships
in-box, gets no new features, is not a target. Entry is an explicit header
decision; lane code uses the 5.1 subset, UTF-8 **with BOM** (5.1 misreads
BOM-less UTF-8 as legacy ANSI), tested on 5.1 itself — 7.x passing proves
nothing. Elsewhere 5.1 appears only where behavior differs, marked **Legacy
(5.1)**. Divergence table, removed surface (WMI v1→CIM, `*-EventLog`→
`Get-WinEvent`, transactions, snapins, Workflow), `Import-Module
-UseWindowsPowerShell` route: legacy detail file.

## 3. File and Script Layout

One script, one job: comment-based help; `#Requires`; `[CmdletBinding()]` +
typed, validated `param(...)`; `Set-StrictMode -Version Latest`;
`$ErrorActionPreference = 'Stop'`; bound constants; helpers smallest first,
orchestration last; explicit `exit` where CI/other programs invoke it. Modules:
`.psm1` + `.psd1`, explicit `FunctionsToExport` never `'*'`; importing contacts
no service, starts no job, rewrites no configuration. Thin `.ps1` over a module
beats a thousand-line body.

## 4. Assertions, Preconditions, and Postconditions

No `assert` in shipped code; checks that matter run in production. **Parameter
attributes** for shape (`[ValidateNotNullOrEmpty()]`, `[ValidateRange()]`,
`[ValidateCount()]`, `[ValidateSet()]`, `[ValidateScript()]`), firing before
the body on every call including pipeline — missing attribute on a public
parameter = missing contract. **Explicit guards** for the rest, throwing a
terminating error with a stable, searchable message
(`throw "TooManyItems: count $count exceeds $ItemCountMax"`); writing an error
record and continuing is not a guard. **Postconditions** after changes the
script does not fully control (native tool, remote call), verified before
reporting success. Assertions proper live in Pester. Never mutate or decide
authorization inside a checking condition.

## 5. Bound Everything

Bound separately, with named constants: item count, item size, depth,
cumulative bytes, concurrent/waiting work, elapsed time, retry amplification.
Examples (derive per workload): 16 MiB input before parsing; 10,000 items,
truncation reported never silently partial; `Get-ChildItem -Depth 8`; 8 jobs
(`-ThrottleLimit 8`), queued deliberately or rejected; `Wait-Job -Timeout 120` → stop, collect, throw; 3 attempts
in one deadline; captured output to a file, read back bounded. A materializing
stage (`Sort-Object`, `Group-Object`, `@(...)`) turns a streaming bound into a
memory bound — say which the code relies on. Retries require idempotence: one
shared deadline, bounded backoff, injected/seeded jitter, no nested retry
multiplication.

## 6. Control Flow

Early returns; after guards, the happy path reads straight down. `foreach`
statement = materialized, bounded, stateful (a memory statement);
`ForEach-Object` = streaming transform (a latency statement); choose on
purpose. `switch` is a loop — every matching clause fires without `break` — so
end clauses deliberately, `default` throws. No truthiness shortcuts where `0`,
`''`, `@()` are meaningful; positive conditions; `-not` chains over three
clauses are a review finding.

## 7. Error Handling

**Non-terminating errors** (script continues, exit can still be 0) suit
per-item work, trap elsewhere. **Terminating errors** (`throw`,
`-ErrorAction Stop`, validation) unwind to `try`/`catch`. Contract:
`$ErrorActionPreference = 'Stop'` atop every script/module, explicit
`-ErrorAction Stop` at trust boundaries. Jobs/runspaces/remote sessions do not
inherit preferences; re-set inside. `catch` names what it expected, adds
context, rethrows or classifies; bare `catch { }` forbidden, warn-and-exit-0
worse — manufactured success.

Native commands set `$LASTEXITCODE`, captured in the very next statement (any
intervening command can reset it) and honored per the tool's nonzero
vocabulary. 7.4+: `$PSNativeCommandUseErrorActionPreference = $true` in strict
scripts; keep the manual check where nonzero codes carry information. Scripts
other programs invoke end in a deliberate `exit` (0 or a small documented
nonzero set) — never let the last pipeline statement decide.

## 8. Absence, False, and Defaults

`$null` on the **left**: `$null -eq $value`. On the right, `-eq` against a
collection is a filter returning matching elements — truthy exactly when you
meant "missing". Empty output is not `@()`: nothing yields `$null` in scalar
context, one result unwraps to the scalar; force `$items = @(Get-Thing ...)`
before counting, indexing, `.Count`/`.Length`. `''`, `0`, `$false` are values:
`[string]::IsNullOrEmpty()`/`IsNullOrWhiteSpace()` name the absence tested,
`if ($value)` names none; `$PSBoundParameters.ContainsKey('Name')`
distinguishes "not passed" when explicit `''`/`0` is a real instruction.
StrictMode Latest makes uninitialized variables and nonexistent properties
throw instead of yielding `$null`. `??` (7.x) only where `$null` itself — not
emptiness or falseness — is the absence handled.

## 9. Numbers, Counts, and Units

Literals start `[int]` and silently promote (`[long]`, `[double]`,
`[decimal]`/BigInteger); a total quietly became `[double]` loses exactness
above 2^53. Type budgeted values (`[long] $total`), validate magnitude first,
check before adding by subtraction from the bound, which cannot overflow:
`if ($value -gt $TotalMax - $total) { throw ... }`. `[decimal]` for money,
never `[double]`; reject/handle `NaN` and infinity where ordering is assumed.
Durations `[timespan]` or `$TimeoutSeconds`; sizes carry units (`$SizeBytes`,
`$LogBytesMax`); suffixes are 1024-powers (`1MB` = 1,048,576). Persisted,
compared, or exchanged numbers use `[cultureinfo]::InvariantCulture`; ambient
culture is display only.

## 10. Collections and Data Shapes

Arrays fixed-size; `+=` copies, O(n²) — accumulate in `List[T]`, convert once.
Hashtables unordered; `[ordered]@{}` for serialized/displayed/compared shapes;
hashtable is also the splat shape (§20). Records: `[pscustomobject]@{ ... }`
stable properties, or a `class` when behavior belongs with data; validate
external records before depending on properties. Emitting a collection
enumerates it; return intact only deliberately (`return ,$array`,
`-NoEnumerate`), documented. Explicit `-Depth` on `ConvertTo-Json` (default 2
truncates); `-AsHashtable` vs object shape chosen per call.

## 11. State and Mutation

Assume a dirty session, modules a shared one. Smallest owning scope:
function-local default; `$script:` only with owner+lifetime comment;
`$global:` only for the session user's own values — a library writing it
unasked is a finding. Validate fully, then mutate, then verify (§4). Objects
are references: "tidying" an input mutates the caller's data — copy, or
document the borrow. In `process`, earlier items' state is live; decide what
may accumulate (§5).

## 12. Function Design

Advanced functions: `[CmdletBinding()]`, `[OutputType()]`, typed validated
parameters, `ValueFromPipeline` where real. Approved verbs only (`Get-Verb`;
`Fetch`/`Grab`/`Process` are naming bugs), singular nouns. `begin`/`process`/
`end` are semantics — pipeline input without `process` handles only the last
item. State-changers declare `SupportsShouldProcess` and gate on
`$PSCmdlet.ShouldProcess(...)`; a deleter without `-WhatIf` does not ship. One
stable output shape or throw, never object/string/`$false` alternation; every
uncaptured expression is output, so audit strays (`$null = ...`, `[void]...`).
Near/below 70 lines; separate reading, validation, computation, effect.

## 13. Scope

Child scopes read parents; StrictMode and preferences flow downhill;
dot-sourcing leaves variables and functions behind. Invoke with `&` unless
dot-sourcing is the documented point. Automatic variables (`$_`, `$PSItem`,
`$input` — single-use — `$args`, `$matches`, `$error`, `$host`, `$profile`)
read-only in practice. Jobs/runspaces/remoting are a different session: pass
values explicitly (`$using:`, `-ArgumentList`), re-establish StrictMode and
`$ErrorActionPreference`. Module state behind functions; exported variables are
an API that can never change safely.

## 14. Resource Lifetime

Memory is managed, commitments are not: files, `.NET` streams/clients, jobs,
runspace pools, CIM/remoting sessions, temp files. One owner, `try`/`finally`
(job: `Wait-Job -Timeout`, `Receive-Job -ErrorAction Stop`, finally
`Stop-Job`/`Remove-Job -Force` silently-continue). `IDisposable` disposed in
`finally` — no `using` statement, so `finally` is the contract. Temp files
(`[IO.Path]::GetTempFileName()`, unique temp directory) removed by their
creator on every path. Sessions removed in `finally` by their opener. Cleanup
failure reported alongside success, never swallowed.

## 15–17. Memory, Performance, Determinism

Pipeline streams; `Sort-Object`/`Group-Object`/`-Unique`/`@(...)`/assignment
materialize — a decision with a bound (§5). `$Error` retains every record;
`Get-Content -Raw` is one string per file (bound first); `ConvertFrom-Json`
builds the whole graph; each runspace copies its payload (50 MB × 16 = 800 MB —
send paths/identifiers). Measure first (`Measure-Command`,
`[GC]::GetTotalMemory($false)`): per-item pipeline overhead, `+=` O(n²),
repeated discovery in loops, fan-out startup (below a few hundred ms/item,
serial wins); batch I/O and native calls. Determinism for persisted/hashed/
shipped output: `[ordered]@{}` or sorted keys, named sort properties with
pinned case/culture, stated encoding/newlines, invariant culture
(`yyyy-MM-ddTHH:mm:ssZ`), `Get-Random` for jitter only, `RandomNumberGenerator`
for tokens, test seeds as parameters. Full §§15–17: performance detail file.

## 18. Security

**Execution policy is not a security boundary** — it prevents accidental
execution; `-ExecutionPolicy Bypass` is normal and documented. Never cite it
as protection. Real boundaries: constrained language mode under AppLocker/WDAC,
Authenticode signing with `AllSigned` where deployed scripts run, least
privilege. Sign estate scripts deployed to Windows; unsigned scripts from
shares/downloads are untrusted input.

**`Invoke-Expression` on untrusted input is banned** (§20 splats instead);
same for `ScriptBlock.Create`, string-composed `Invoke-Command`, downloaded
one-liners — never used, never shipped. Credentials are objects:
`[securestring]` in `PSCredential`, from SecretManagement vaults (SecretStore or OS store) at use, never
in logs/transcripts/output/command lines; `ConvertTo-SecureString -AsPlainText`
only at a documented vault/prompt boundary. A data filename starting with `-`
is an option (§19/§20). Remoting delegates authority: allowlist targets, SSH
host-key verification, JEA over broad admin. Transcripts/verbose leak echoed
secrets — logging reviewed, not merely enabled.

## 19. Filesystem Safety

`-LiteralPath` wherever a path comes from data, else brackets/wildcards
(`report[2026].txt`) silently select a different file set; wildcard expansion
is requested, never triggered by a filename existing. Build paths with
`Join-Path`/`[IO.Path]::Combine`, segments separate, `..` visible in review.
Recursive deletion ceremony: resolve absolute, verify containment in the
intended root on the resolved path (not a string prefix), verify not the root
or a drive/volume root, refuse empty/`$null` roots — with StrictMode and
`-WhatIf` rehearsal, this prevents the empty-variable deletion at filesystem
root. Prefer exclusive creation (`New-Item` without `-Force`, `CreateNew`)
over `Test-Path` plus hopeful write. Write for replacement: temp file in the
destination directory, verify, move over target. State the ACL outcome for
sensitive files; do not inherit the directory's grant by default.

## 20. Processes and Shells

Argument mode is not expression mode (commas bind arrays, quotes differ).
Arguments in an array, splatted: `& $tool @argumentList`, one element one
argument; hashtable splats for cmdlets. No parentheses-with-commas calls —
`Get-Thing(1, 2)` passes one array argument. `--%` is a documented last resort.
Exit codes manual (§7); `Start-Process -Wait -PassThru` `.ExitCode` for
elevated/detached launches, output to bounded files (full pipe = hang).
Executable from trusted configuration, absolute where it matters — `PATH` is a
suggestion. Since 7.3 `$PSNativeCommandArgumentPassing`: `Windows` on Windows,
`Standard` elsewhere (Legacy for cmd.exe/batch). **Legacy (5.1):** pre-quoted
arguments or `ProcessStartInfo.ArgumentList`.

## 21. Concurrency and Parallel Work

`Start-Job` process/high-cost/long work; `Start-ThreadJob` runspace/low-cost/
I/O-bound; `ForEach-Object -Parallel` pool/bounded transforms; manual pools for
library control. All: bound fan-out (`-ThrottleLimit` constant) and wait —
unbounded parallel over unbounded enumeration is a fork bomb with good
branding. State does not cross free: re-import, re-set StrictMode/preferences,
pass data explicitly, inspect per-worker errors. Results unordered: sort/key
first; one failure is classified data, not discarded work nor batch success.
Remoting adds §18 target validation.

## 22–25. Naming, Formatting, Documentation, Dependencies

Approved `Verb-Noun` PascalCase, singular nouns; full-word PascalCase
parameters, positive switches; units in names (`$LogBytesMax`), bounds named
for resource+limit; files follow the function; **no aliases in code** — spell
`Invoke-Expression` so §18's ban is greppable. One formatter
(`Invoke-Formatter`, checked-in `PSScriptAnalyzerSettings.psd1`, OTBS preset):
4-space, same-line braces, 100-column target, UTF-8 no BOM (legacy with),
`.gitattributes` endings; never two formatters or hand-alignment. Comment help
on every export; body comments explain why; `Write-Verbose`/`-Information`/
`-Warning` streams, `Write-Host` interactive only; secrets in no stream.
Dependencies pinned exactly (`RequiredVersion`, `Install-PSResource` in CI);
prefer in-box/estate; repository trust configured, never flipped mid-incident;
`#Requires -Modules` states the floor; review install/import code. Full
§§22–25: naming/formatting detail file.

## 26. Language-Specific Engineering

Output pollution (`$list.Add($x)` returns the count); `-contains` collection on
the left; unlike-type comparison coerces right to left (`'10' -gt 9` ≠
`9 -gt '10'`); `switch -Regex` cost — bound input; automatic-variable
collisions (`$error`, `$host`, `$matches`, `$profile`, `$pid`, `$pwd`);
preferences do not cross boundaries; **legacy (5.1)** parser accepts
7.x-looking code, so `#Requires` guards against failing after the first state
change; provider paths are not file paths; Windows case-insensitivity fails on
Linux. Full traps + anti-pattern table: language-traps detail file.

## 27. Arch Linux Development

Develop on Arch, ship to Windows; Linux-pass/Windows-fail usually means paths,
case, or endings. `Join-Path` always; `$IsWindows`/`$IsLinux` only for genuine
differences; case-sensitive filesystem; LF via `.gitattributes`; ordinary user,
never `sudo pwsh` around permissions; XDG honored (`~/.config/powershell`,
`~/.local/share/powershell`); identical gates both platforms (analyzer zero,
formatter, Pester); no credentials in repo/cache/env dump/command line. Install
routes (AUR or Microsoft tarball, SHA-256 verified; Editor Services 4.7.0 = LSP
+ estate DAP via diver's `lua/dap/powershell`; PKGBUILD review), gate commands,
layout, sources: tooling detail file.

## 28. Testing

Pester (6.1.0; 5.9.1 last 5.x; pin one line — write `Should -Invoke`). Half
validation: shape, bounds at the limit, idempotent queries, `-WhatIf`
untouched, postconditions. Half adversarial: unwrapping (one scalar, zero
`$null`), `$null` in collections, `''`/`0`/`$false` not missing, native nonzero
both streams / missing from `PATH`, immediate exit capture, hostile paths
(`[`, `]`, spaces, leading `-`), clean `-NoProfile` + legacy on 5.1 with parse
gate, non-invariant-culture pass. Mocks isolate externals; never production,
real profiles, or network by default; review bugs earn adversarial regressions.
Full §28: language-traps detail file.

## 29. Review Checklist

- [ ] Host enforced (`#Requires`); legacy passes on 5.1 itself. StrictMode Latest; `Stop` re-set in jobs/runspaces/remoting.
- [ ] Throwing guards; parameter attributes on public functions. All work bounded by named constants.
- [ ] `$null` left; `@(...)` where counted; `$null`/`''`/`@()`/`0`/`$false` distinct.
- [ ] Objects to pipeline end; `Format-*` display-only; no formatted text parsed.
- [ ] Native exit codes captured immediately; arguments splatted. Deletes pass §19; data paths `-LiteralPath`.
- [ ] No `Invoke-Expression` on untrusted input; no plaintext credentials; execution policy never a cited control.
- [ ] One owner + `finally` per job/session/stream/temp file. Ordering/encoding/newlines/culture pinned.
- [ ] Analyzer zero; formatter clean; ~70-line functions; complete comment help; Pester green `-NoProfile`, adversarial half included.
- [ ] Exceptions name owner, reason, evidence, review date.

**Final rule:** limits, invariants, state transitions, owners, failure
behavior, and external capabilities are identifiable without reverse-engineering
hidden conventions.

## Detail Files

Same directory as this guide; open with `muse.read` when the topic arises.

- `legacy-windows-powershell-5.1.md` — §2 legacy lane in full; before any 5.1 work.
- `performance-memory-determinism.md` — §§15–17 in full; memory/speed/output stability.
- `naming-formatting-docs-dependencies.md` — §§22–25 in full; naming/formatting/docs/dependencies.
- `language-traps-and-testing.md` — §§26, 28, 30 in full; reviewing for traps or writing Pester suites.
- `reference-script.md` — bounded-total script (≤1,024 items, ≤1,000,000, 12 self-checks) + resource models.
- `tooling-arch-and-sources.md` — Arch install/gates, Editor Services pin, layout, sources [S2]–[S11] (2026-10-15).
- `documentation-media.md` — images/HTML/CSS/video/JS and renderer compatibility; publishing rich documentation.
