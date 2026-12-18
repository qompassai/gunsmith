# Language Traps, Testing, and Anti-Patterns

Detail for [TIGER_STYLE_POWERSHELL.md](TIGER_STYLE_POWERSHELL.md). Open when reviewing for PowerShell-specific traps, writing Pester suites, or checking an anti-pattern.

## 26. Language-Specific Engineering

Traps recognized on sight. **Output pollution:** a stray `$list.Add($x)`
returns the new count and changes the function's return — capture, `[void]`,
or `$null =`, deliberately. **`-eq` filters collections** (§8); `-contains`
takes the collection on the **left** (`$allowed -contains $value`), `-in`
exists because the order is a trap. **Unlike-type comparison coerces the right
side to the left's type** — `'10' -gt 9` and `9 -gt '10'` differ; type values
before comparing across a boundary (§9). **`switch` keeps going** (§6);
`switch -Regex` over untrusted input inherits regex cost — bound input first.
**Automatic-variable collisions** (`$error`, `$host`, `$matches`, `$profile`,
`$pid`, `$pwd`) shadow machinery; StrictMode catches some, review the rest.
**Preferences do not cross boundaries** (jobs, runspaces, remoting,
`powershell.exe` from `pwsh`) — re-establish (§13). **Legacy (5.1):** the
parser accepts 7.x-looking code further than expected; without `#Requires` a
script can start on the wrong host and fail *after* its first state change —
the header is the guard. `Get-Content` on a file being written, registry/
environment providers behaving like filesystems, and Windows case-insensitive
assumptions failing on Linux (§27) round out the list: provider paths are not
file paths; path semantics are per-platform facts.

## 28. Testing

**Pester** (6.1.0 current; 5.9.1 last 5.x — pin one line per repository, since
6 removed legacy assertions such as `Assert-MockCalled`; write `Should
-Invoke`, which both accept). Split roughly in half by design.
**Validation half:** promised behavior — correct output shape, bounds
respected *at* the limit (count exactly at max passes, deadline met),
idempotence of queries, `-WhatIf` leaving state untouched, postconditions
after changes. **Adversarial half:** the language's classic attacks —
*unwrapping* (exactly one item scalar, exactly zero `$null`, fed to every
counting/indexing consumer); *null placement* (`$null` inside collections to
`-eq` filters; explicit `''`/`0`/`$false` not treated as missing); *native
failure* (nonzero with output on both streams, tool missing from `PATH`, exit
code checked after an intervening command proving immediate capture);
*hostile paths* (`[`, `]`, spaces, leading `-` against every path parameter —
where missing `-LiteralPath` gets caught); *legacy lane* (clean `-NoProfile`
session; lane code also on 5.1 itself; 7-only syntax in a lane file fails the
parse gate, not the user); *culture* (a non-invariant-culture pass, so ambient
parsing fails in the suite, not production). Mocks (`Mock`, `Should -Invoke`)
isolate external commands; tests never contact production machines, real user
profiles, or the network by default. Every bug fixed in review earns a
regression test in the adversarial half — that is where it lived.

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `Invoke-Expression $stringFromData` | A call with a splatted argument array |
| Parsing `Format-Table` output | Objects until the display boundary |
| `if ($value -eq $null)` | `if ($null -eq $value)` |
| `Remove-Item "$dir\*"` unchecked | Resolve, verify containment, then delete (§19) |
| Default `$ErrorActionPreference` and hope | `'Stop'` plus explicit `-ErrorAction` at boundaries |
| Checking `$LASTEXITCODE` after other commands | Capturing it in the next statement |
| Plaintext password parameters | `PSCredential` / SecretManagement vaults |
| `Get-ChildItem -Recurse` unbounded | `-Depth`, item budgets, truncation reported |
| `$array += $item` in a loop | `List[T]` accumulation, converted once |
| Aliases and positional parameters in scripts | Full cmdlet and parameter names |
| `Format-*` mid-pipeline | Formatting as the final, display-only stage |
| Citing execution policy as protection | Constrained language mode, signing, least privilege |

