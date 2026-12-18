# Reference Script and Resource Models

Detail for [TIGER_STYLE_POWERSHELL.md](TIGER_STYLE_POWERSHELL.md). Open when implementing or reviewing bounded accumulation, or when a worked example of the guide's contracts is needed.

## 31. Reference Script

The reference totals at most **1,024 nonnegative integers**, with a
maximum total of **1,000,000**. It validates count first, then visits
elements in order, throwing on the first invalid element or budget
breach. It checks `value > TotalMax - total` *before* adding, so the
comparison itself cannot overflow and no silent promotion to `[double]`
can occur. Input arrives as `[object[]]` on purpose: a `[long[]]`
parameter would silently coerce `1.5` to `2` and `'12'` would fail with
an unhelpful conversion error, while the contract is to *classify* bad
items. Elements must be exact integer types (`[int]`, `[long]`, and
friends); `[bool]` is rejected explicitly, because a boolean is not a
count even where the runtime would coerce one. The input is never
modified and no partial result is published: the function either returns
the validated total or throws.

Time is O(n) with n ≤ 1,024 for the arithmetic loop; auxiliary state is
one `[long]` accumulator. Run it with
`pwsh -NoProfile -File Get-BoundedTotal.ps1 -Test` to execute the
self-checks (4 success cases, 8 rejection cases) without touching
anything outside the session.

```powershell
#Requires -Version 7.0 -PSEdition Core
<#
.SYNOPSIS
    Bounded total over nonnegative integers (Tiger Style reference).

.DESCRIPTION
    Accepts at most 1024 items, each an exact integer type and >= 0,
    and returns their total, which must not exceed 1000000. Throws a
    terminating error naming the violated bound. Input is borrowed for
    the call only; it is not modified or retained.

.PARAMETER Items
    The values to total, as an object array so item types are checked
    rather than coerced.

.PARAMETER Test
    Runs the built-in validation and adversarial cases, then exits.

.EXAMPLE
    ./Get-BoundedTotal.ps1 -Items 1, 2, 3
    Returns 6.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $false)]
    [AllowEmptyCollection()]
    [object[]] $Items = @(),

    [Parameter()]
    [switch] $Test
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$script:ItemCountMax = 1024
$script:TotalMax = 1000000

function Get-BoundedTotal {
    [CmdletBinding()]
    [OutputType([long])]
    param(
        [Parameter(Mandatory = $true)]
        [AllowEmptyCollection()]
        [object[]] $Items
    )

    if ($Items.Count -gt $script:ItemCountMax) {
        throw "TooManyItems: count $($Items.Count) exceeds $script:ItemCountMax"
    }
    [long] $total = 0
    foreach ($value in $Items) {
        if ($null -eq $value) {
            throw "InvalidItem: null element"
        }
        $isInteger = $value -is [sbyte] -or $value -is [byte] -or
            $value -is [int16] -or $value -is [uint16] -or
            $value -is [int] -or $value -is [uint32] -or
            $value -is [long] -or $value -is [uint64]
        if ($value -is [bool] -or -not $isInteger) {
            throw "InvalidItem: expected an exact integer, got $($value.GetType().Name)"
        }
        if ($value -lt 0) {
            throw "InvalidItem: negative value $value"
        }
        if ([long] $value -gt $script:TotalMax - $total) {
            throw "TotalExceeded: total would exceed $script:TotalMax"
        }
        $total += [long] $value
    }
    return $total
}

if ($Test) {
    $successCases = @(
        @{ Items = [object[]] @(); Expected = 0 },
        @{ Items = [object[]] @(1); Expected = 1 },
        @{ Items = [object[]] @(999999, 1); Expected = 1000000 },
        @{ Items = [object[]] (@(0) * 1024); Expected = 0 }
    )
    foreach ($case in $successCases) {
        if ((Get-BoundedTotal -Items $case.Items) -ne $case.Expected) {
            throw "self-test: success postcondition failed"
        }
    }
    $rejectedCases = @(
        @{ Items = [object[]] @('12'); Id = 'InvalidItem' },
        @{ Items = [object[]] @(1.5); Id = 'InvalidItem' },
        @{ Items = [object[]] @($true); Id = 'InvalidItem' },
        @{ Items = [object[]] @(-1); Id = 'InvalidItem' },
        @{ Items = [object[]] (@(0) * 1025); Id = 'TooManyItems' },
        @{ Items = [object[]] @(1000001); Id = 'TotalExceeded' },
        @{ Items = [object[]] @(1000000, 1); Id = 'TotalExceeded' },
        @{ Items = [object[]] @([long]::MaxValue); Id = 'TotalExceeded' }
    )
    foreach ($case in $rejectedCases) {
        try {
            $null = Get-BoundedTotal -Items $case.Items
            throw "self-test: invalid request was accepted"
        } catch {
            if ($_.Exception.Message -notlike "$($case.Id)*") { throw }
        }
    }
    Write-Output "PowerShell: 12 cases passed"
    exit 0
}

if (-not $PSBoundParameters.ContainsKey('Items')) {
    throw "Items is required unless -Test is given"
}

Get-BoundedTotal -Items $Items
```

---

## 38. Mathematics and Resource Models

Use mathematics to state a checkable contract, with a prose fallback.
The reference script's budget check is the general pattern for bounded
accumulation: before adding `value` to a running `total` bounded by
`TotalMax`, require

$$
0 \leq value,\qquad value \leq TotalMax - total.
$$

Checking the subtraction form, rather than `total + value <= TotalMax`,
means the test itself cannot overflow the integer type — in PowerShell
terms, it also cannot trigger the silent promotion to `[double]` that
would quietly retire the contract (§9).

For fan-out admission with at most $J$ active jobs, each retaining at
most $M_{job}$ of payload, and a serialized result budget of $M_{out}$:

$$
M_{retained} \leq M_{base} + J \cdot M_{job} + M_{out}.
$$

Count per-runspace copies of passed-in data in $M_{job}$ (§15); the
model covers only the categories explicitly included. No equation here
is a hard-real-time guarantee.
