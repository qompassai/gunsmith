# Tiger Style R — Worked Traps and Reference Module

Detail for `TIGER_STYLE_R.md`: open when reviewing NA/recycling/drop behaviour or when a contract-shaped reference implementation is wanted. The main guide's rules govern; this file works them.

## 30. NA, NaN, and NULL: The Absences, Worked

The truth table every R programmer eventually pays for:

| Expression | Result | Why |
| --- | --- | --- |
| `is.na(NA)` | `TRUE` | The plain missing value. |
| `is.na(NA_real_)` | `TRUE` | Typed missing double. |
| `is.na(NaN)` | `TRUE` | `NaN` is a kind of NA for doubles. |
| `is.nan(NA_real_)` | `FALSE` | But a plain NA is not a NaN. |
| `is.na(NULL)` | `logical(0)` | NULL has no elements to be missing. |
| `is.null(NA)` | `FALSE` | NA is a value; NULL is the absence of one. |
| `NA == NA` | `NA` | Comparison with missing is missing. |
| `c(1, NA) + 1` | `2, NA` | NA propagates through arithmetic. |
| `sum(c(1, NA))` | `NA` | Until `na.rm = TRUE` — a contract decision (§8). |
| `if (NA) 1` | error | Conditions must be screened values. |

The pipeline consequence: one NA entering early exits as a column of
NAs, a `NaN` mean with a warning, or an empty join — at a distance
from its cause. This guide's answer is §8's rule applied at every
boundary: decide the NA policy where data enters, screen there, and
let inner code assert the policy held (§4).

---

## 31. Recycling, Drop, and Silent Shape Changes

Three shape traps account for a large share of production R defects:

**Recycling.** `c(1, 2, 3) + c(10, 20)` warns (lengths 3 and 2 are
incommensurate) but `c(1, 2, 3, 4) + c(10, 20)` is silent: the shorter
vector repeats exactly. Silent is the dangerous case — the result is
a plausible-looking vector of the right length computed from the
wrong pairings. §6's rule (equal lengths validated, scalar extension
the one deliberate case) removes the class.

**Drop.** `df[, 2]` returns a vector when the selection has one
column; `df[, 2, drop = FALSE]` returns a one-column frame. Code
written against the frame shape then fails — or worse, succeeds
differently — on the day the selection narrows. Any `[` whose result
shape is contractual sets `drop` explicitly.

**Simplification.** `sapply` returns a vector, a matrix, or a list
depending on the lengths it meets; `unlist` flattens and coerces;
`apply` coerces a data frame to a matrix (one character column makes
everything character). Each is a function whose return *type* is a
runtime surprise. §10's `vapply` template, explicit `lapply`, and
column-wise vectorised primitives are the replacements, and §28 tests
the boundary shapes that trigger the surprises.

---

## 33. Reference Module

The reference is one script-lane module: a bounded summary function
with a full contract, plus its own checks. It obeys every rule in this
guide: explicit shape validation before computation (§4), absence
states refused by class (§8), lengths bounded by a named constant
(§5), integer count semantics (§9), and checks that run identically
when the file is executed, sourced, or run with warnings promoted
(§27, §28).

Contract summary: `summarise_readings(values)` accepts a plain numeric
vector of **1 to 1,024** finite values and returns
`list(n, mean, min, max)`. Wrong type, a classed numeric (a factor, a
`Date`), any `NA`/`NaN`/`Inf`, an empty vector, or more than
`VALUES_MAX` values are errors — the summary of nothing, or of data
with holes, is a decision the caller must make, not a default this
function smuggles (§8).

```r
# Bounded summary of sensor readings.
#
# Contract: summarise_readings(values) takes a plain numeric vector of
# 1..VALUES_MAX finite values and returns list(n, mean, min, max).
# Anything else is an error: wrong type, a classed numeric (factor,
# Date), NA/NaN/Inf content, empty input, or too many values. The
# input is never modified and no global state is touched.

VALUES_MAX <- 1024L

summarise_readings <- function(values) {
  if (!is.numeric(values) || is.complex(values) || is.object(values)) {
    stop("`values` must be a plain numeric vector")
  }
  if (length(values) == 0L) {
    stop("`values` must not be empty")
  }
  if (length(values) > VALUES_MAX) {
    stop("`values` length exceeds VALUES_MAX (1024)")
  }
  if (any(!is.finite(values))) {
    stop("`values` must contain only finite values (no NA, NaN, or Inf)")
  }
  list(
    n = length(values),
    mean = mean(values),
    min = min(values),
    max = max(values)
  )
}

run_checks <- function() {
  cases <- 0L

  ok <- summarise_readings(c(1, 2, 3, 4))
  stopifnot(identical(ok$n, 4L), ok$mean == 2.5, ok$min == 1, ok$max == 4)
  cases <- cases + 1L

  single <- summarise_readings(42)
  stopifnot(identical(single$n, 1L), single$mean == 42, single$min == 42)
  cases <- cases + 1L

  at_max <- summarise_readings(numeric(VALUES_MAX))
  stopifnot(identical(at_max$n, VALUES_MAX), at_max$mean == 0)
  cases <- cases + 1L

  rejected <- list(
    "12",
    TRUE,
    c(1, NA),
    c(1, NaN),
    c(1, Inf),
    numeric(0),
    seq_len(VALUES_MAX + 1L),
    factor("a"),
    as.Date("2026-01-01"),
    c(1 + 1i)
  )
  for (bad in rejected) {
    raised <- tryCatch(
      {
        summarise_readings(bad)
        FALSE
      },
      error = function(e) TRUE
    )
    stopifnot(raised)
    cases <- cases + 1L
  }

  cat(sprintf("R: %d cases passed\n", cases))
}

if (sys.nframe() == 0L) {
  run_checks()
}
```

Check the refusals by hand once, because R's predicates overlap in
ways that invite seams: `is.numeric(1 + 1i)` is `TRUE`, so complex is
refused by name (`is.complex`) rather than by assumption; `is.object`
refuses the factor and the `Date` (both classed numerics);
`is.finite` refuses `NA`, `NaN`, and `Inf` in one pass, which is why
the absence screen is a single check instead of three. Writing the
checks in this order — type, emptiness, length, finiteness — means the
first applicable refusal is the one reported.

This is a deliberately small reference for contracts and absence
handling, not a claim to implement the file, process, or device
policies described elsewhere.

---

## 34. Suggested Repository Layout

Script lane:

```text
analysis/
  air.toml                 # formatter configuration (§23)
  R/
    summarise_readings.R   # functions only; sourcing defines, never runs (§3)
  run_analysis.R           # the conductor: attaches, bounds, calls, writes
  testdata/                # synthetic, bounded fixtures (§19)
```

Package lane: §32's conventional layout, unmodified.

Keep generated artifacts (rendered reports, `.RData`, figures) out of
the source tree or in a clearly generated directory the build can
delete; keep credentials out of everything (§18).
