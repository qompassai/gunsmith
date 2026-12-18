# Memory, Performance, and Determinism

Detail for [TIGER_STYLE_POWERSHELL.md](TIGER_STYLE_POWERSHELL.md). Open when a script's memory, speed, or output stability is in question.

## 15. Memory and Allocation

The pipeline streams; most author habits collect. `Sort-Object`,
`Group-Object`, `Select-Object -Unique`, `@(...)` around a producer, and
assigning a pipeline to a variable materialize the full set — sometimes the
right trade, always a decision with a bound (§5). Silent multipliers: `$Error`
retains every error record of the session; `Get-Content` yields a string per
line, `-Raw` one per file (bound the file first); `ConvertFrom-Json` builds
the whole graph before the first property is read. Each runspace/job carries
its own copy of what was passed in — 50 MB to 16 jobs is an 800 MB decision;
send paths and identifiers, let workers read under their own bound. Measure
with `Measure-Object` and `[GC]::GetTotalMemory($false)` before reaching for
a profiler.

## 16. Performance

`Measure-Command` around the smallest honest unit, representative data, before
changing anything. Costs concentrate: **per-item pipeline overhead** (~a
function call per object; over a million small objects, hot stages become a
`foreach` statement or `.NET` method — `$list.Where({...})` still pays
scriptblock cost per item; state the measured difference when it drives the
design); **array `+=`** O(n²) (§10) — build with `List[T]` or emit to the
pipeline; **repeated discovery** (`Get-Command`, `Get-Module`, provider
lookups in a loop — hoist them); **fan-out startup** (`ForEach-Object
-Parallel` and jobs pay per-runspace setup; below a few hundred milliseconds
of work per item, serial is faster *and* simpler; parallelism is justified by
measurement and capped by `-ThrottleLimit`, never by vibes). Batch I/O: one
bounded `Get-Content -Raw` beats ten thousand line events; one bulk native
invocation beats a spawn per file.

## 17. Determinism

Same input, same bytes out, for anything persisted, hashed, compared, or
shipped. **Ordering:** hashtable enumeration is an implementation detail —
serialize from `[ordered]@{}` or sort keys; `Sort-Object` naming properties,
pinning `-CaseSensitive`/culture where the consumer compares text.
**Encoding/newlines:** stated on every write (UTF-8; BOM only legacy-lane,
§2), newline convention fixed — a checkout flipping line endings flips hashes
and breaks signature checks. **Culture:** invariant formatting, unambiguous
timestamps (`yyyy-MM-ddTHH:mm:ssZ`); display formatting is a separate final
step. **Randomness:** `Get-Random` for jitter and sampling only; tokens and
identifiers from `[System.Security.Cryptography.RandomNumberGenerator]`; test
seeds are parameters, not ambient state.
