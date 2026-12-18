---
name: local-tiger-style-awk
description: >
  Write or review AWK code in the Owner's Tiger Style: safety-first AWK standard with explicit contracts, bounded record processing, and disciplined field handling. Use when writing, regenerating, refactoring, reviewing, or debugging AWK - especially one-pass log filters, report generators, and text pipelines that must behave identically under gawk and portable awks. Toolchain pairing: awk-language-server for LSP, gawk --lint (Diver's catalogued linter) for diagnostics; no formatter is catalogued in Diver for AWK and no DAP exists. Covers contract-first pattern-action design, FS/RS discipline, numeric-string conversion traps, bounded getline and record counts, deterministic output ordering, and half-adversarial test splits. Trigger keywords: gawk, mawk, pattern-action, FS, RS, getline, OFMT, sorted_in, --lint. See references/TIGER_STYLE_AWK.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires an AWK implementation (gawk 5.4 reference; portable subset checked under mawk) and awk-language-server for LSP support. Built for Neovim with the Owner's diver config (lsp/awk_ls.lua, linters/gawk.lua); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: awk
    lsp: awk-language-server
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style AWK

## Purpose

Apply the Owner's Tiger Style standard to AWK. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_AWK.md](references/TIGER_STYLE_AWK.md); this file is
the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the implementation contract up front: portable POSIX AWK, or
   gawk with named extensions. The reference implementation is gawk 5.4;
   portable work is also run under mawk before it is called done.
   A gawk-only feature used silently is a portability bug.
2. Lay the program out top-to-bottom: header comment carrying the
   contract, named bound constants in `BEGIN`, validation helpers, the
   record rules in input order, then `END` reporting. One program, one
   input shape, one output shape.
3. Validate every record before it touches state: field count, field
   shape, line length, record count. Reject by counting the rejection
   and failing in `END`; never let a malformed record mutate a total.
4. Bound everything with named constants: records, line length, fields
   per record, array keys, output lines, numeric totals.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every program answers: accepted record shapes,
  rejected shapes and their fate, max records/fields/keys, what state
  accumulates, failure behaviour (exit code, partial output or none).
- **Errors:** AWK has no exceptions. Signal failure with a flag plus
  `exit` from `END` so no partial result is published; diagnostics go
  to `/dev/stderr` with the record number (`FNR`/`NR`) attached.
- **Bound everything.** Cap records read, per-record length (`length($0)`),
  fields (`NF`), distinct array keys, and every running total with a
  pre-addition overflow check (`value > TOTAL_MAX - total`).
- **Control flow:** pattern order is program order; put guards first,
  use early `next` for rejected records, and keep one action per rule.
  No rule may fall through into state mutation by accident.
- **Absence discipline:** an uninitialised value is both `""` and `0`;
  never rely on that duality. Test fields explicitly (`NF < 2`), and
  never compare a possibly-string field with a number without forcing
  the conversion you mean (`field + 0` or `field ""`).
- **Names:** `snake_case` variables and functions, `UPPER_SNAKE_CASE`
  for bound constants set in `BEGIN`, units in names
  (`record_count`, `line_bytes_max`). Prefix globals owned by `main`
  logic; function parameters are the only locals AWK has — declare
  extra locals in the parameter list after a run of spaces.
- **Formatting:** 4-space indent inside actions, one statement per
  line, braces on the pattern line (`pattern {`). No formatter is
  catalogued in Diver for AWK, so formatting is by hand and by review;
  do not invent flags for one.
- **Functions:** ordinary functions stay near or below 70 lines and
  take every value they use as a parameter — AWK passes arrays by
  reference and scalars by value, and silently reads globals.
- **Resources:** files opened with `getline` or `print >` are owned by
  the program; `close()` each one on every path that opens it. Never
  leave a command pipeline (`| getline`) unclosed.
- **Security:** never build a `system()` call, a `getline` command, or
  an output filename from record data. Treat `var=value` command-line
  operands and filenames containing `=` as the injection surface they
  are: pass `--` and `./`-prefixed paths. Prefer `gawk --sandbox` for
  programs that read untrusted text.
- **Processes:** AWK is a filter in a pipeline; keep stdout for the
  result only, diagnostics on stderr, and the exit code honest.
  A pipeline must be able to see the failure.
- **Determinism:** array iteration order is unspecified. Print results
  in a fixed key order, or sort externally under `LC_ALL=C`; gawk's
  `PROCINFO["sorted_in"]` is a gawk-only mechanism and must be named
  as such where used. Set `OFMT`/`CONVFMT` explicitly; the default
  `OFMT` is `"%.6g"` and will silently round printed totals.
- **Comments explain why**, not what. The header comment carries the
  public contract: input shape, output shape, bounds, exit codes.

## Output Contract

AWK you produce for the Owner must: state its implementation contract
(portable or named gawk extensions), validate every record before
mutation, bound records/fields/keys/totals with named constants, print
results in a deterministic order, set `OFMT` explicitly when printing
computed numbers, publish no partial result on failure, and pass
`gawk --lint` clean (plus a mawk run when portability is claimed).

## Review Checklist

- [ ] Implementation contract declared; every extension named or absent.
- [ ] Records, line length, fields, keys, and totals bounded by named
      constants; overflow checked before addition.
- [ ] Malformed records counted and reported with record numbers;
      failure exits nonzero from `END` with no partial result.
- [ ] No string/number comparison relies on implicit conversion.
- [ ] Output order deterministic without relying on array iteration.
- [ ] `OFMT`/`CONVFMT` set where computed numbers are printed.
- [ ] Every `getline`/output file closed; no `system()` or filename is
      built from record data.
- [ ] `gawk --lint -f` clean; mawk run recorded when portable.
