<!-- TIGER_STYLE_R.md — Independent language adaptation; no active scripts. -->
# Tiger Style for R

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0 · **Target:** R 4.6 (4.6.1 on primo at census, 2026-10-17); air 0.8.0 formatter + language server · **Line width:** 80, subject to `air format` (`air.toml` `line-width`) · **Function review threshold:** 70 physical lines · **Platform:** Arch Linux; portable core, explicit OS adapters.

R's forgiving defaults — recycling, NA propagation, type-unstable simplification — are where defects live. Worked traps, reference module, census, package lane, sources (§§30–35): detail files at the end.

## 1. The Tiger Style Contract

Independent adaptation of TigerBeetle's Tiger Style and **Tiger Style for Lua, version 1.0**; not official TigerBeetle. Hierarchy: (1) correctness, invariants, bounds, authority; (2) predictable resources, measured optimisation; (3) readability, testability.

R type-checks almost nothing at definition time, so code reveals: input types/shapes, NA policy, maximum lengths, return type/shape, owners, failure behaviour. A session where it ran is evidence, not boundary checks. **MUST** = safety requirement; **SHOULD** = default, changeable with documented reason. Language facts vs project policy stay separate; 70/80 are review aids — never damage formatter output for a metric. Limits/naming here are policy, not R mandates.

Each public function records **input → validation → bounded computation → validated result → cleanup**, and whether failure leaves state unchanged, partially updated, or requiring recovery.

## 2. Language and Runtime Assumptions

Declare R version, script-vs-package lane (§32, detail file), and operating systems. Floor: R 4.6.

- `stringsAsFactors` defaults `FALSE` since R 4.0.0; code defending against the old default states supported versions.
- `sample()` changed in R 3.6.0; seeded results reproduce within a version line, not across it (§17).
- Untrusted deserialisation was the CVE-2024-27322 vector, fixed in R 4.4.0 (§18); a floor below 4.4 is a security finding.
- Base R is single-threaded; parallelism is process-based (§21). Vectorised primitives may use optimised libraries — timing claims are measured, not style claims.
- **air**: language server + formatter; one formatter per tree (§23). No R lint gate named (none in Diver; lintr absent on primo at census) — gates: parse, checks, format. DAP vscDebugger attach-only, absent at census. Detail: toolchain file. Missing tool = missing gate.

## 3. File and Module Layout

Scripts: purpose comment, attaches (once, with reasons, §13), constants (`UPPER_SNAKE_CASE`), validation helpers, leaves, orchestration, entry only when executed: `if (sys.nframe() == 0L) { main() }`. Packages: §32 (detail file). Sourcing only defines — no computation, I/O, `setwd()`, global `options()` (§11). One file, one concern.

## 4. Assertions, Preconditions, and Postconditions

`stopifnot()` for programmer invariants an internal caller has established; explicit `stop()` checks for external input, naming the violated property:

```r
if (!is.numeric(values) || is.complex(values) || is.object(values)) {
  stop("`values` must be a plain numeric vector")
}
```

- Warnings are not errors: overflow, recycling mismatches, `NaN` production warn while batch runs scroll past. Boundary code MUST NOT treat "it warned" as rejection; tests run `options(warn = 2)` (§28).
- `stopifnot` messages echo the expression; write assertions whose failing form teaches (`stopifnot(length(x) == length(y))`).
- No side-effect assertions; none depending on lazy order — an unforced promise may never evaluate.

## 5. Bound Everything

Bound separately: element count, element size, cumulative bytes, open connections, elapsed time, retry amplification. Examples, not defaults — derive from workload/deployment: 1,024 elements (reference module), 16 MiB input file (reject before parsing, never partially), 4,096 chars/field, 8 connections (queue or reject beyond), 3 attempts in one deadline (return the final classified failure), output rows derived from the input bound, asserted before writing.

Bounds cover *derived* sizes: admitted inputs can cross-multiply (`merge()` duplicated keys, outer product) — size it from lengths held before materialising. Retries: idempotence, shared deadline, bounded backoff, injected jitter/seed (§17).

## 6. Control Flow: Vectorised Flow and Recycling

- Vectorised primitives (indexing, arithmetic, `match`, `cut`; `ifelse`-free) by default; data-frame row loops are a finding unless iteration carries contract-named state.
- `if` takes a single logical (length > 1 errors in current R, warned in older). Validate `length(cond) == 1L && !is.na(cond)` for external conditions; `NA` reaching `if` means validation failed earlier (§8).
- Loops: early exits, pre-allocated results (`vector("list", n)`, typed vectors); never grow with `c(x, new)` — quadratic copying (§15). Sequences via `seq_len`/`seq_along`, never `1:length(x)` (counts down on empty).
- Recycling extends the shorter operand; deliberate only as scalar-against-vector. Other mismatches are validated away first (§31, detail file).

## 7. Error Handling

- `stop()` rejects: precise message, no partial result. `warning()` = recoverable anomaly the caller must see; `message()` = diagnostics, never control flow.
- `tryCatch` catches only what the layer can interpret, re-signals the rest. `error = function(e) NULL` converts failure into absence (§8) — banned at boundaries.
- Errors carry the property, not the payload ("length 5000 exceeds maximum 1024"), never secret contents (§18).
- Custom condition classes (`class = c("my_error", "error", "condition")`) where package callers branch on failure kind (§32); scripts by message only with one caller. One idiom per project.
- Cleanup is `on.exit()`'s job (§14), registered at acquisition, not rebuilt in a handler.

## 8. Absence: NULL, NA, NaN, and Empty

Four distinct states: `NULL` no object (`is.null`); typed `NA` (`NA_integer_`, `NA_real_`) missing datum (`is.na`, `anyNA` — never `x == NA`); `NaN` undefined numeric, 0/0 (`is.nan`, implies `is.na`); length-0 (`numeric(0)`) valid empty (`length(x) == 0L`).

- `is.na(NaN)` is `TRUE`, `is.nan(NA_real_)` `FALSE` — test `is.nan` first to distinguish (§30 truth table, detail file).
- NA comparisons yield NA; `if (NA)` errors. Screen before conditions, join keys, aggregates; state the NA policy where data enters (`na.rm = TRUE` is a named decision, never a reflex), inner code asserts it held (§4).
- `NULL` arithmetic silently yields length-0; returning `NULL` on error hides an error in the type system (§7).
- All-NA/empty aggregates return NA/NaN with warnings (`mean(numeric(0))` is `NaN`): validate length and NA content first (§5).

## 9. Numbers, Counts, and Units

- `integer` is 32-bit (`1L`); overflow yields `NA` + warning, a corruption path (§4). Counters past 2^31 − 1 are doubles or validated; doubles hold integers exactly to 2^53.
- Counts/indices are integers (`1L` literals); long-vector lengths can exceed integer range — bound lengths far below it (§5).
- Equality is a contract decision: `identical()` exact (type, attributes, bits), `all.equal()` tolerance, `==` elementwise, may contain NA.
- Units in names: `timeout_ms`, `size_bytes`, `mass_kg`. `Date` counts days, `POSIXct` seconds; `POSIXct` without explicit `tz` is a bug awaiting a timezone change — set `tz = "UTC"` (or domain zone), print the zone.
- Money: integer minor units or string decimal, never a bare double sum.

## 10. Vectors, Lists, and Data Shapes

- Atomic vectors homogeneous; ladder logical < integer < double < complex < character — one stray string makes numbers text. Validate after `c()`/parser assembly (§4).
- A list return is a contract: names, order, element types fixed, documented (§12); index by name, not hoped position.
- Data frames: equal-length vector lists in a class. Production `df[["col"]]` (exact); `$` partial-matches, interactive only; `[[var]]` programmatic. Contractual `[` sets `drop` (`drop = FALSE` vs one-column collapse; §31).
- Factors are codes + levels; comparisons/merges follow the codes. `as.numeric(factor)` is codes, not values — via `as.character()` for values; `droplevels()` after subsetting when levels must reflect reality.
- `vapply(x, f, FUN.VALUE = numeric(1))` is the production map; the template is the shape contract. `sapply` simplifies by guesswork — banned in production; `lapply` where a list is the contract. `unlist`/`apply` likewise make return *type* a runtime surprise (§31).
- `ifelse()` strips attributes/classes (dates lose theirs); prefer `x[cond] <- v` or a typed alternative, tested (§28).

## 11. State and Mutation

- Copy-on-modify is value-like until environments, reference classes (R6), external pointers; contracts state which inputs are reference objects; a caller's value vector cannot be modified by the callee.
- Environments: the deliberate mutable exception (caches, registries, package state); mutators few, named, tested (§13).
- `options()`/`par()`/`setwd()`/attaches act at a distance: configuration via parameters; scripts set options at top, restore (`on.exit()`/`withr`) if outliving one call, stating the choice.
- `<<-` searches enclosing environments: banned outside a deliberate, documented state-machine idiom a reviewer can locate.

## 12. Function Design

- One function, one contract (§1); required data first, policy after with safe defaults (bounds default to §5 constants, not "unbounded").
- `...` only when forwarding to a named callee is the design; validate contents where a misspelling would vanish — an absorbed typo is an unrun check.
- Promises evaluate lazily, once, at first use — side effects/forcing order follow. `substitute()`/quoting only behind a small tested boundary, never a pipeline's public shape (§26).
- Implicit last-expression return for small leaves; early-`stop()` functions end with explicit `return()` or a single exit — one idiom per file.
- Defaults evaluate in the function environment at call time; defaults computing from globals are hidden inputs (§11), banned.

## 13. Scope: Environments and the Search Path

- Resolution: enclosing environments → namespace → search path; each layer can mask. Production `pkg::fun` — reviewed resolution is what runs.
- `library()`/`require()` attach once at top, as few as manageable; masking is a defect fixed by qualification, not reordering.
- `attach()` of data is banned in production: mutable, invisible bindings.
- Closures capture environments, not values; loop-variable factories share the variable — `force(i)` or build in a helper (§26).
- Namespaces are sealed (exports the door); scripts rely on distinctive names + `pkg::`.

## 14. Resource Lifetime: Connections and Devices

One owner per connection/device/sink, registering cleanup: `con <- file(path, open = "rb"); on.exit(close(con), add = TRUE)`. Always `add = TRUE` — replacement leaks. GC's eventual warned close is not a policy (§4). Graphics open/draw/`dev.off()` in one frame. DB/network disconnect likewise; pools have stated maxima (§5); clusters too (§21).

## 15. Memory and Allocation

- `x[1] <- 0` on a shared vector may duplicate it whole; `tracemem()` tells the truth in development. Amend unshared, or state the copy as the cost.
- Loop growth (§6) is the classic quadratic: pre-allocate to the §5 bound or accumulate a list, combine once.
- `object.size()` budgets, read in tests for reference shapes, so a tripling representation is a visible diff.
- Environments/external pointers close explicitly via owners (§14). Input-keyed caches cap entries and state eviction, else unbounded memory.

## 16. Performance

Measure (`system.time()`, `Rprof`) on representative data; R's constants punish ported assumptions. Vectorisation first, usually last needed — record-wise `vapply` loses by orders of magnitude to column primitives. Match before merge: `match()` keeps order, linear-ish; `merge()` sorts/duplicates/reorders, deliberate or never (§5). Read once, explicit column types (`colClasses`). Byte-compilation/JIT are recorded deployment settings (§2), not strategy; strategy is shapes (§§5, 10, 15).

## 17. Determinism

- Caller sets seed once, passes derived seeds down; library code never `set.seed()`. R version beside published seeded results (§2); parallel seeds per worker, never `set.seed(Sys.time())` (§21).
- Collation is locale-dependent unless pinned: persisted output sorts `method = "radix"` (C-locale, byte-stable) or states its locale. Same data, same bytes, any machine.
- Reduction order affects floating point (`sum()` long-double/pairwise by platform): bit-stability states the order or uses tolerance (§9).
- `Sys.time()`/`Sys.Date()`/`Sys.getenv` enter via parameters; embedded timestamps come from arguments. Record `sessionInfo()` beside published numbers (§27).

## 18. Security

- **Deserialisation is code-adjacent:** `readRDS()`/`load()` of untrusted data was CVE-2024-27322 (embedded-expression promise evaluation), fixed R 4.4.0. Below that floor, never; at any floor, foreign RDS/workspaces need a trust decision.
- **`eval(parse(text = …))` on external text is RCE.** Banned. Data as data (CSV/JSON, explicit types, §16); expressions as reviewed code.
- **`source()` executes** — package-level trust bar (§25); URL/writable paths fail it.
- **Startup files execute** (`.Rprofile`, `.Renviron`, site profiles): batch runs state startup policy (`--vanilla`-class `Rscript`, §27) if the profile is unreviewed.
- **Shell:** pasted-string `system()`/`system2()` is injection with external components; argv + `shQuote()`, or no shell (§20).
- **Secrets** out of code, fixtures, comments, `save.image()` dumps (serialised session memory, §19). Shipped package data is publication: bounded, documented, secret-free (§32).

## 19. Filesystem Safety

Paths are parameters with stated base; no `setwd()` side effects (§3). Explicit encoding (`fileEncoding = "UTF-8"`) and column types — locale parses fail §17 elsewhere. Atomic writes: temp file in destination directory, close, check, `file.rename()`. Check serialized bytes (`nchar()` ≠ UTF-8 bytes, §5). Never recursive-`unlink` external paths without validating resolution inside the intended root; prefixes are not containment.

## 20. Processes and Shells

`system2(command, args)` argv form is shell-free; `system("...")` builds a shell string (§18); `shQuote()` external arguments if a shell is unavoidable. Bound captured output (`stdout = TRUE` accumulates in memory) or redirect to a size-policied file (§5). Check status explicitly — non-zero warns, not errors (§4); timeout stated per call. Launch failure, non-zero exit, and timeout are three outcomes, three responses (§7).

## 21. Concurrency: Sequential by Default

Sequential, one process; concurrency = processes (clusters, separate `Rscript` jobs), each copying data — budget per worker (§15) from the bound (§5). Owners stop clusters/sockets in `on.exit` (§14). Per-worker outputs combined by owner; shared appends race. Seeds derive per worker (§17).

## 22. Naming

Functions/variables/arguments `snake_case` (units: `timeout_ms`); constants `UPPER_SNAKE_CASE`; S3 classes lower case, dotted only by legacy; files lower snake matching the main export. No new dotted names — dot reads as S3 dispatch or field access. Names carry types/units (§9).

## 23. Formatting

One formatter: **air** (§2), root `air.toml` (Diver markers: `air.toml`, `DESCRIPTION`, `.git`); two-space, width 80 default. Layout only — its diff is never semantic. Styler-history trees use styler only; Diver listing both is a menu, not a pipeline. Gate: `air format --check`.

## 24. Comments and Documentation

Comments carry what types cannot (§1): NA policy, bounds, units, why a surprising idiom is right. Packages: roxygen2 (`#'`) → `.Rd` (§32), types/shapes/return/NA/error, credential-free example. Scripts: header — purpose, inputs, outputs, bounds, how to run. No example secrets/personal data (§18).

## 25. Dependencies

Versioned always: `DESCRIPTION`, or version note/lockfile/renv for scripts; "latest tidyverse" is not a version. Prefer base R for small jobs; each package is install time, drift, trust (§18) — single-function adoption bears proof. State the trust posture (CRAN/Bioconductor/GitHub; pin GitHub commits). Security floors (§2) declared, checked at load/CI.

## 26. Language-Specific Engineering

- **Forcing:** snapshot-at-call means `force(x)` with the reason stated, usually a binding about to change (§13).
- **S3** is naming + `UseMethod` (`generic.class`); methods must not widen the generic's contract. S4/reference classes/R6: deliberate adoption, not drift.
- **Partial matching** (`$`, argument names, some `[[`): exact names, `exact = TRUE` where available, complete call-site names under ambiguity (§13 in miniature).
- **Attributes are data** (class, levels, names, dim, tz); silent droppers (`ifelse`, bare `c()` across classes, accidental `unname`) cause §31 bugs — verify survival across transforms.
- **`options()` is process-global** (§11): read documented options, restore only your own; requiring a value means requiring a parameter.

## 27. Arch Linux Development

Supported Arch, coherent full updates, no partial upgrades, ordinary user. Census (primo, 2026-10-17): R 4.6.1, air 0.8.0 (`~/.cargo/bin`); styler/lintr/testthat/vscDebugger absent — dependent gates unavailable (§2). Validation recipe, startup/`sessionInfo()`: toolchain detail file.

## 28. Testing

Script `run_checks()`/companion, or package framework (§32; suites unrun where testthat is absent, §27). Half validation, half adversarial.

- Validation: happy, minimum, exactly-at-bound (§5); return assertions exact in type/length/names (§10); seeded results bit-reproducible in the declared version line (§17).
- Absence attacks: `NULL`, all-`NA`, mixed `NaN`, length-0 → contracted refusal, not warning-scrolled `NaN` (§§8, 30).
- Length attacks: mismatched lengths (§31), one past cap, file one byte past byte cap. Type attacks: factor for numbers, character digits, data frame for vector — rejected, not coerced. Attribute attacks: `Date` for a count, names steering indexing.
- Whole suite reruns under `options(warn = 2)` (§§4, 27); passing only with warnings-as-warnings hides recycling/overflow.

## 29. Review Checklist

- [ ] Runtime, lane, dependency versions declared; external input `stop()`-validated, invariants in `stopifnot` only.
- [ ] NULL/NA/NaN/length-0 distinct, tested; lengths equal before arithmetic; recycling deliberate or absent.
- [ ] `vapply` + `FUN.VALUE`; `drop = FALSE` where collapse traps; `seq_len`/`seq_along`.
- [ ] Bounds named: lengths, rows, bytes, connections, attempts, derived sizes.
- [ ] Owners + `on.exit(..., add = TRUE)`; `pkg::fun`; no `attach()`; caller-set seed.
- [ ] No `eval(parse())`, untrusted `readRDS`/`source`; shell argv + `shQuote`.
- [ ] `air format --check` clean; checks green under `Rscript` and `warn = 2`.
- [ ] Exceptions name owner, reason, evidence, review date.

**Final rule:** a reviewer identifies limits, invariants, state transitions, resource owners, failure behavior, and external capabilities without reverse-engineering hidden conventions.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-r/references/worked-traps-and-reference-module.md` — §§30–31, 33–34: absence truth table, recycling/drop/simplification worked, reference module (`summarise_readings`: 1–1,024 finite → `list(n, mean, min, max)`), layout. Open for absence/shape review or a contract-shaped implementation to copy.
- `~/workspace/custom-skills/local-tiger-style-r/references/toolchain-packages-and-sources.md` — §2 toolchain in full, §27 census + validation commands, §32 package lane (`R CMD check`, testthat), §35 sources. Open for toolchain/package/source work; census 2026-10-17 — recheck installed/absent status first.
