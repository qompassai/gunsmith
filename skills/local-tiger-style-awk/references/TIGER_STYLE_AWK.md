<!-- TIGER_STYLE_AWK.md — Independent language adaptation; no active scripts. -->
# Tiger Style for AWK

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** GNU Awk (gawk) 5.4; portable subset per POSIX AWK
(IEEE Std 1003.1) verified under mawk 1.3.4
**Line-width review target:** 100 columns, subject to the language formatter
**Ordinary function review threshold:** 70 physical source lines
**Platform emphasis:** Arch Linux; portable core with explicit OS adapters

This guide follows the structure of the Lua guide while adapting contracts,
errors, numbers, ownership, concurrency, tooling, and examples to AWK.
It remains usable as plain Markdown; the rich-documentation sections are
optional and contain no required remote assets or executable scripts.

## Table of Contents

1. [The Tiger Style Contract](#1-the-tiger-style-contract)
2. [Language and Runtime Assumptions](#2-language-and-runtime-assumptions)
3. [File and Module Layout](#3-file-and-module-layout)
4. [Assertions, Preconditions, and Postconditions](#4-assertions-preconditions-and-postconditions)
5. [Bound Everything](#5-bound-everything)
6. [Control Flow](#6-control-flow)
7. [Error Handling](#7-error-handling)
8. [Absence, False, and Defaults](#8-absence-false-and-defaults)
9. [Numbers, Counts, and Units](#9-numbers-counts-and-units)
10. [Collections and Data Shapes](#10-collections-and-data-shapes)
11. [State and Mutation](#11-state-and-mutation)
12. [Function Design](#12-function-design)
13. [Scope](#13-scope)
14. [Resource Lifetime](#14-resource-lifetime)
15. [Memory and Allocation](#15-memory-and-allocation)
16. [Performance](#16-performance)
17. [Determinism](#17-determinism)
18. [Security](#18-security)
19. [Filesystem Safety](#19-filesystem-safety)
20. [Processes and Shells](#20-processes-and-shells)
21. [Concurrency and Async Work](#21-concurrency-and-async-work)
22. [Naming](#22-naming)
23. [Formatting](#23-formatting)
24. [Comments and Documentation](#24-comments-and-documentation)
25. [Dependencies](#25-dependencies)
26. [Language-Specific Engineering](#26-language-specific-engineering)
27. [Arch Linux Development](#27-arch-linux-development)
28. [Testing](#28-testing)
29. [Review Checklist](#29-review-checklist)
30. [Anti-Patterns](#30-anti-patterns)
31. [Implementation Differences: gawk, mawk, BWK awk](#31-implementation-differences-gawk-mawk-bwk-awk)
32. [Reference Module](#32-reference-module)
33. [Sources](#33-sources)

---

## 1. The Tiger Style Contract

This is an independent language adaptation of the engineering philosophy in
TigerBeetle's Tiger Style and the supplied **Tiger Style for Lua, version 1.0**.
It is not an official TigerBeetle standard. The hierarchy is a project policy:

1. Preserve correctness, invariants, resource bounds, and authority boundaries.
2. Make resource use predictable and optimize measured costs.
3. Make the implementation easy to read, review, test, and maintain.

The implementation should reveal permitted inputs, failure outcomes, maximum
work, mutable state, resource owners, and success postconditions. A compiler
check is useful evidence, not a replacement for a runtime trust boundary.

**MUST** marks a safety requirement of this guide. **SHOULD** marks a default
that may be changed with a documented reason. Language facts and project policy
are deliberately separate. The 70-line function threshold and 100-column target
are review aids; never damage idiomatic formatter output to satisfy a metric.

At each public operation, record: **input → validation → bounded computation →
validated change → commit → cleanup**. State precisely whether failure leaves
state unchanged, partially updated, or requiring recovery. For an AWK filter
the "commit" is the `END` report: intermediate state is private, and a failed
run publishes no partial result (§7).

---

## 2. Language and Runtime Assumptions

Declare the implementation contract in the program header: **portable POSIX
AWK**, or **gawk** with every extension named. The reference implementation
for this guide is gawk 5.4.1 (API 4.1, verified on the target machine).
Portable claims are verified under mawk 1.3.4 as well; BWK awk ("the one
true awk") is the historical baseline and accepts the same portable subset.

Facts the guide relies on, all from POSIX or the gawk manual:

- AWK is a pattern–action language. Input is split into records (by `RS`,
  default newline) and fields (by `FS`). There is no module system, no
  exception mechanism, and exactly one pass over the input unless the
  program re-reads a file with `getline`.
- Every value is a number, a string, or a dual "numeric string" whose
  comparison behaviour depends on how it was obtained (§9). Uninitialised
  values are simultaneously `""` and `0` (§8).
- Arrays are associative, unordered, and one-dimensional; multi-dimensional
  data is simulated with `SUBSEP`-joined keys. Array iteration order is
  unspecified in every implementation (§17).
- Numbers are double-precision floats. Integer arithmetic is exact only
  up to 2^53 (§9).
- `gawk --lint` warns about extensions and portability hazards;
  `gawk --posix` disables extensions. Neither is a substitute for running
  the second implementation (§28).

### Toolchain pairing

The tools this guide assumes, with the role each one carries — all verified
against the Owner's diver catalogues before being named here:

- **LSP:** awk-language-server (Beaglefoot's server; Diver
  `lsp/awk_ls.lua`, server name `awk`, binary `awk-language-server`
  0.10.6 on the reference machine).
- **Lint:** `gawk --lint`, wired as Diver's catalogued AWK linter
  (`linters/gawk.lua`). It is the diagnostics gate for this guide.
- **Formatting:** no formatter is catalogued in Diver for AWK. The
  formatter map registers an `awkfmt` adapter name, but no adapter file
  ships in `lua/formatters/`, so no working formatter pairing is claimed;
  formatting is manual (§23). Do not invent one.
- **Debugging (DAP):** not-configured. AWK has no DAP adapter in Diver;
  debugging is `printf`-to-stderr and fixture-driven (§28). gawk ships
  `gawk --debug` (dgawk) upstream, but it is not wired in Diver and this
  guide does not depend on it.

A missing tool is a missing gate, not a passed one.

---

## 3. File and Module Layout

One `.awk` file is one program with one contract. Layout, top to bottom:

1. Header comment: contract, bounds, exit codes (§24).
2. `BEGIN`: named bound constants, `FS`/`RS`/`OFS` policy, state
   initialisation. No I/O beyond that setup.
3. Helper functions (validation first, then computation).
4. Record rules, in the order a record meets them: bound guards,
   shape validation, then state mutation.
5. `BEGINFILE`/`ENDFILE` blocks when multiple files are the contract.
6. `END`: the report and the exit-code decision. Nothing else prints
   to stdout.

Programs are invoked as `awk -f program.awk -- input...`; never embed a
program in a shell one-liner for kept code — an unreviewable `-e` string
is how quoting bugs and injections enter a pipeline. Keep kept programs
in files under version control with their fixtures (§28).

---

## 4. Assertions, Preconditions, and Postconditions

AWK has no `assert` statement and no way to strip checks at runtime, so
precondition checking is ordinary control flow, and it stays in the
shipped program:

- **Preconditions on records** are rules placed before any mutation:
  field count, field shape, numeric range. A record that fails is
  counted as rejected and reaches no total (§7).
- **Invariants over accumulated state** (a count that must never exceed
  its bound, a total checked before addition) are re-checked at the
  mutation site, not assumed from an earlier rule.
- **Postconditions** belong in `END`: before printing, the report code
  verifies the failure flag and the bounds one final time. If a
  postcondition cannot hold, the program exits nonzero and prints
  nothing (§1, §7).

A check that cannot fail is documentation, not a check; remove it or
make it load-bearing.

---

## 5. Bound Everything

Every quantity that grows with input gets a named constant, set in
`BEGIN`, with the unit in its name:

| Quantity | Example name | Why |
|---|---|---|
| Records read | `RECORDS_MAX` | `NR` grows without limit on hostile input |
| Bytes per record | `LINE_BYTES_MAX` | one record is one allocation; cap `length($0)` |
| Fields per record | `FIELDS_MAX` | cap `NF` before field loops |
| Distinct array keys | `KEYS_MAX` | associative arrays grow per new key (§15) |
| Value magnitude | `VALUE_MAX` | doubles lose integer precision past 2^53 |
| Running totals | `TOTAL_MAX` | check `value > TOTAL_MAX - total` before `+=` |
| Output lines | derived | output is a function of the bounds above |

Rules:

- Check the record bound with `NR` (all files) or `FNR` (per file),
  whichever the contract means, in the first rule of the program.
- Check `length($0)` before splitting work on a record; in gawk,
  `length()` counts characters in multibyte locales, so treat the byte
  bound as approximate there and say so (§31).
- Count distinct keys explicitly (`if (!(key in seen)) { if (++keys > KEYS_MAX) fail... }`);
  `length(array)` for a count is not portable either: POSIX does not
  define it for an array argument, gawk defines it, mawk 1.3.4 accepts
  it, and BWK awk historically rejects it — portable programs keep
  their own counter.
- A bound violation is a contract failure (§7): diagnostic to stderr
  with the record number, exit nonzero, no partial result.

---

## 6. Control Flow

Pattern order is execution order — that is the whole control-flow
model, and the guide's rules follow from it:

- Guards first. Bound checks and shape validation precede every rule
  that mutates state, and end with `next` (or `nextfile`) so a rejected
  record cannot fall through into a total.
- One action per rule. A rule that validates *and* accumulates *and*
  prints hides its failure modes; split it.
- Prefer early `next` over nested `if` pyramids inside one action.
- `while`/`for` loops carry their own bounds (§5): a loop over fields
  is bounded by `FIELDS_MAX`, a loop over a computed range by its named
  limit. Never loop `for (k in array)` when order matters (§17).
- `getline` loops must test the return value every iteration: `1` is a
  record, `0` is end of file, `-1` is an error. An unchecked `getline`
  loop is an infinite loop or a silent truncation (§14, §26).
- Recursion is available in gawk and mawk user functions, but stack
  depth is unbounded input-shaped state: do not recurse over input
  structure. Iterate.

---

## 7. Error Handling

AWK has no exceptions, no `errno` discipline worth trusting across
implementations, and `exit` inside a rule still runs `END`. The error
model is therefore explicit and small:

- **Expected rejection** (malformed record): count it, remember it,
  `next`. The tally of rejections is part of the output contract.
- **Contract failure** (bound violation, unreadable required file):
  write one diagnostic line to `/dev/stderr` naming the program, the
  failure, and the record number; set a `failed` flag; `exit` with the
  failure code. `END` sees the flag and exits with the same code
  *without printing results* — no partial publication (§1).
- **Exit codes are part of the contract** and are declared in the
  header: `0` clean, `1` rejections seen (results still printed), `2`
  contract failure (no results). A pipeline that cannot see failure
  will treat garbage as data.
- `print` failures (disk full, closed pipe) are not reliably detectable
  in portable AWK; gawk reports some on `close()` and at exit. Where
  the consumer matters, close stdout explicitly in a gawk program and
  check, or have the consumer validate the output shape (§28).
- Never print diagnostics to stdout. Stdout is the result; mixing the
  two corrupts both.

---

## 8. Absence, False, and Defaults

AWK's absence model is a trap with three teeth:

- An uninitialised variable is **both** `""` and `0` (POSIX calls it
  uninitialized; it compares equal to each in the matching context).
  Initialise every accumulator in `BEGIN`; never let "not yet set"
  carry meaning.
- A missing field is not an error: `$5` on a 3-field record is `""`,
  and referencing it can *extend* the record when assigned. Test
  `NF` before touching fields (§4).
- `0` and `""` are false; every other string, including `"0"` obtained
  from a non-field source and `"false"`, is context-dependent: the
  string `"0"` is false in a Boolean context only when it is a numeric
  string (e.g. a field or `getline` input). Do not test truthiness of
  data; compare explicitly (`flag == 1`, `value != ""`).

Defaults belong in `BEGIN`, assigned once, named, and visible — not
sprinkled as `x = x ? x : default` through the rules, which re-runs
the absence trap at every use.

---

## 9. Numbers, Counts, and Units

- All arithmetic is double precision. Integers are exact up to 2^53;
  beyond that, `a + 1 == a` can hold. Bound magnitudes (§5) instead of
  discovering this in production. gawk's `-M`/`--bignum` (MPFR) is a
  gawk-only escape hatch; a program that needs it says so in its
  contract (§2).
- A field is a *numeric string*: it compares numerically against
  numbers and string-wise against strings. `"10" < "9"` is false when
  both are fields (numeric comparison) and true when both are string
  constants. Force the conversion you mean: `field + 0` for numeric,
  `field ""` for string (§26).
- String→number conversion takes the longest numeric prefix: `"12x"`
  converts to `12`, `"x12"` to `0`. Validation must check the whole
  field shape first (§4) — a regex like `/^-?[0-9]+$/` — never the
  converted value alone.
- Printing is conversion too. The default `OFMT` is `"%.6g"`, so a
  computed total of `1234567` prints as `1.23457e+06`. Print integers
  with `printf "%d"` and set `OFMT`/`CONVFMT` explicitly whenever a
  converted value reaches output (§17).
- Units live in names: `line_bytes_max`, `elapsed_seconds`,
  `count_records`. AWK will not check them for you; the name is the
  only type the reader gets.

---

## 10. Collections and Data Shapes

AWK offers exactly one collection: the associative array.

- Keys are strings. A numeric key is converted with `CONVFMT`
  (default `"%.6g"`), so keys `1e20` and `1e20 + 1` can collide after
  conversion; validate and bound key shape (§5), and build composite
  keys with `SUBSEP` (`a[part SUBSEP whole]`), never with a printable
  separator that data can contain.
- `key in array` tests membership without creating the element;
  touching `array[key]` creates it. Membership-before-mutation is the
  bounded-key pattern of §5.
- `delete array[key]` removes one element; `delete array` clears the
  whole array and is supported by gawk, mawk, and current BWK awk.
  Split/join helpers are `split(string, array, regexp)` (returns the
  count) and gawk's `asort`/`asorti` — sorting built-ins are gawk-only;
  portable programs sort externally (§17).
- A record is also a data shape: `$0` and the fields are two views of
  one value. Assigning to a field rebuilds `$0` with `OFS`; assigning
  to `$0` re-splits the fields. Pick the view a rule works in and do
  not mix them in one action.

---

## 11. State and Mutation

Program state is the set of globals: accumulators, arrays, and the
current record. Rules:

- Scalars are assigned in `BEGIN` or in exactly one owning rule.
  Two rules writing the same accumulator is two owners — merge them
  or rename until the ownership is obvious.
- Arrays passed to functions are passed **by reference** and can be
  mutated by the callee; scalars are passed by value. A function that
  mutates an array argument declares it in its header comment (§24).
- Field assignment mutates the record and rebuilds `$0` (§10). Treat
  `$0` as owned by the input loop: pass field values to functions,
  not `$i` expressions the callee must re-derive.
- `END` reads state; it never repairs it. A total that needs fixing
  in `END` was mutated wrongly in a rule.

---

## 12. Function Design

- Functions are the only modularity AWK has; use them for validation
  and computation, keep pattern-action glue in rules.
- Every value a function uses arrives as a parameter. Reading a global
  from inside a function is hidden coupling AWK will not warn about;
  globals a function *owns* (a failure flag) are named in its comment.
- Local variables are declared as extra parameters after the real
  ones, conventionally separated by a run of spaces. A variable that
  is neither parameter nor declared local is a global — the classic
  AWK bug is a loop counter leaking into global state and corrupting
  the caller's variable of the same name.
- Ordinary functions stay near or below 70 physical lines; a function
  that needs more is two functions (§1).
- Return values are values, not output: functions that print are
  report functions and live next to `END`.

---

## 13. Scope

Scope in AWK is binary: global, or function-local-via-parameters (§12).
There are no block scopes, no namespaces, and no private variables.

- Name globals as if the whole program is one namespace: a short
  program prefix or a clear owner word (`tally_count`, not `count`,
  when three counts exist).
- Function names are global too; two libraries concatenated into one
  program share everything. Kept AWK is one file per program (§3)
  partly for this reason.
- gawk offers `@namespace` blocks (gawk 5.x) to partition names; it is
  a gawk-only feature and changes resolution rules — portable programs
  do not use it, and gawk programs that do say so in the contract.

---

## 14. Resource Lifetime

Resources are files and command pipelines opened by `getline`,
`print > file`, and `print | command`.

- One owner per resource: the rule or function that opens it closes
  it with `close(name)`, on success and failure paths alike. An
  unclosed output file can lose buffered data; an unclosed command
  pipeline is a child process whose exit status nobody read.
- `close()` returns a status in gawk for command pipelines; check it
  when the pipeline's success matters (§7).
- Input files named on the command line are owned by the runtime;
  files opened by `getline < file` are owned by the program. Know
  which you are holding.
- `getline` from a file that does not exist sets a state where every
  retry also fails; check the first return value before looping (§6).

---

## 15. Memory and Allocation

AWK manages memory for you; the guide manages *growth*:

- Memory grows with: the current record (bounded by `LINE_BYTES_MAX`),
  the key set of every array (bounded by `KEYS_MAX`), and output
  buffering. Those three bounds are the memory contract (§5).
- Retained state must be proportional to the declared key bound,
  never to the record count: a tally keyed by a validated field is
  bounded; an array that stores every record is a file held in RAM.
- `delete` elements that are done (per-file state at `ENDFILE`) so a
  long multi-file run does not accumulate one file's keys into the
  next file's totals.

---

## 16. Performance

AWK is a one-pass stream processor; its performance rules are
structural, not micro:

- The pass is O(records). Any per-record work that re-reads a file,
  spawns a command (`getline` from a pipe per record), or runs a
  dynamic regex (§18) breaks the model and dominates the runtime.
- Compile regexes once: a regex constant is compiled per program; a
  regex built from a variable is compiled per use in some
  implementations and is a correctness hazard in all (§26). Hoist.
- Field access is cheap; `$0` rebuilds are not free. Rules that assign
  to fields and then read many fields pay a re-split each time (§10).
- Measure with `time` on a realistic fixture before optimising; AWK
  programs are usually I/O-bound, and the fix is a better pipeline
  shape, not a cleverer action.

---

## 17. Determinism

- **Array iteration order is unspecified** — in gawk it is an internal
  hash order, in mawk another. Output built from `for (k in array)`
  is non-deterministic across implementations and versions. Print in a
  fixed key order (an order array, as in §32), or sort externally with
  `LC_ALL=C sort`, or use gawk's `PROCINFO["sorted_in"]` — gawk-only,
  named as such where used.
- Set `OFMT` (number→output-string) and `CONVFMT` (number→string for
  keys and concatenation) explicitly when values reach output or keys;
  defaults differ in effect, not in value, and surprise is the bug.
- Locale changes collation and decimal points: a program whose output
  is consumed by another program runs under `LC_ALL=C` at the call
  site, and the guide's fixtures record the locale.
- Record the implementation and version in test output (`gawk 5.4.1`);
  identical text under two implementations is the portability evidence
  (§28), not an assumption.

---

## 18. Security

AWK programs sit inside pipelines and eat other programs' output; the
threats are concrete:

- **Command injection.** Never pass record data to `system()`, to a
  `getline` command string, or to a `print | command` string. If a
  command must run, its text is a program constant.
- **Filename injection.** A filename taken from data can be `-`
  (stdin), start with `-` (an option), or contain `=` — and an awk
  command-line operand of the form `name=value` is an **assignment**,
  not a file. Filter programs take input paths from the caller, after
  `--`, `./`-prefixed (§19).
- **Dynamic regex.** A pattern built from untrusted text is a regex
  the attacker wrote: at best a wrong match, at worst pathological
  backtracking-free but exponential-free — AWK regexes are POSIX ERE
  and do not backtrack catastrophically, but a data-built pattern can
  still match everything. Match data with `index()`/`substr()` when
  the needle is data, not a pattern.
- **Environment.** `ENVIRON` is input. Do not let `ENVIRON` values
  select files, commands, or field separators without validation.
- gawk's `--sandbox` disables `system()`, command pipelines, and
  file redirection from within the program. Use it for programs whose
  job is pure filtering of untrusted text, and say so in the header.

---

## 19. Filesystem Safety

- Input arrives as paths on the command line or stdin. Prefer stdin
  for pipeline work: it removes the filename-attack surface (§18)
  entirely.
- An output file named in the program (`print > "fixed-name"`) is a
  program constant in a directory the caller chose; AWK truncates it
  on first write. Never derive it from input.
- AWK has no atomic write, no fsync, no locking. A program producing
  a file another process consumes writes to a caller-managed temp
  path and the *caller* renames; do not fake atomicity in AWK.
- Multi-file input: `FNR`/`NR` and `FILENAME` are data about the run;
  log them in diagnostics (§7), validate per-file state at `ENDFILE`
  (§11).

---

## 20. Processes and Shells

- The program itself is usually a child of a shell pipeline. Its
  contract with the parent is: stdout = result, stderr = diagnostics,
  exit code = verdict (§7). Honour it and pipelines become debuggable.
- `system()` and command pipelines make AWK a parent. Every such call
  is a subprocess with no timeout, no output bound, and a shell in the
  middle (`/bin/sh -c`). This guide's default is: do not spawn from
  AWK. A program that must, names the constant command, closes the
  pipeline, and checks `close()`'s return (§14).
- `fflush()` exists in gawk and current POSIX; portable programs that
  need interleaved stdout/stderr ordering note the dependency.

---

## 21. Concurrency and Async Work

None. An AWK program is a single sequential process: one record at a
time, no threads, no signals discipline beyond the default, no async.
Concurrency enters only when a pipeline runs several programs at once
(`producer | awk | consumer`), and then:

- Each stage is independently bounded (§5); a fast producer and a
  slow consumer meet at a pipe buffer, and back-pressure is the
  kernel's, not yours.
- Two AWK processes appending to one file interleave at write
  granularity with no locking. One writer per output file, always.
- gawk ships a two-way pipe (`|&`) and networking extensions; both
  are gawk-only, outside the portable contract, and outside this
  guide's process model (§20). A program needing them is a gawk
  program that says so (§2) — or a different language.

---

## 22. Naming

- Variables and functions: `snake_case`. Bound constants:
  `UPPER_SNAKE_CASE`, assigned in `BEGIN`.
- Names carry units and shapes: `record_count`, `line_bytes_max`,
  `field_total`, `seen_keys`. A bare `n`, `tmp`, or `x` is a defect
  outside a two-line action.
- Field aliases: when a field has a meaning, copy it to a named
  variable at the top of the action (`severity = $1`) and work with
  the name; readers should not have to count `$` signs.
- Built-in names (`NF`, `NR`, `FS`, `RS`, `OFMT`, `SUBSEP`, `FNR`,
  `FILENAME`, `ARGV`, `ARGC`, `ENVIRON`) are never reused as
  user variables — AWK will let you clobber some of them, which is
  exactly why the rule exists.
- Function names are verbs (`tally_record`, `fail_contract`); array
  names are plural nouns (`counts`, `seen`).

---

## 23. Formatting

No formatter is catalogued in Diver for AWK (§2), so the style is
manual and review-enforced:

- 4-space indentation inside actions and functions; continuation
  lines indented past the statement they continue.
- `pattern {` opens on the pattern line; `}` closes on its own line
  at the pattern's indent. One statement per line.
- Spaces around operators and after commas; no space between a
  user-function name and its `(` — POSIX forbids the blank there and
  implementations differ on what they make of it; keep them joined.
- Regex constants in `/.../`; string-built regexes are a §18 topic,
  not a formatting choice.
- Lines at or under 100 columns; long patterns are split by naming a
  sub-pattern variable only when the split keeps the meaning clearer.

---

## 24. Comments and Documentation

The header comment is the contract, and it is mandatory. It states:

- what the program reads (record shape, separators) and writes
  (output shape, order);
- every bound from §5 with its value;
- the exit codes from §7 and what each publishes;
- the implementation contract from §2 (portable, or gawk + named
  extensions).

Inline comments explain *why* a rule exists — the conversion forced,
the bound enforced, the implementation difference dodged (§31) —
never restate the action in English. Function headers state array
parameters they mutate (§11) and globals they own (§12).

---

## 25. Dependencies

An AWK program's dependencies are its implementation and the pipeline
around it:

- The implementation is the dependency: pin the contract (§2), test
  against the second implementation (§28), and record versions.
- gawk extensions are dependencies with names: `asort`, `mktime`,
  `PROCINFO`, `@namespace`, bitwise functions — each one narrows the
  set of machines the program runs on. §31 lists the sharp edges.
- Pipeline neighbours (`sort`, `cut`, a producer) are dependencies of
  the *job*, not the program; the program's contract (§24) states the
  input shape it requires rather than assuming a producer's habits.
- There is no package manager and no library path in portable AWK;
  reuse is by copying a reviewed program and its fixtures, not by
  `-i`/include chains (gawk's `@include` is, again, gawk-only).

---

## 26. Language-Specific Engineering

The traps that are AWK's own:

- **Numeric strings.** The dual-typed field (§9) is the language's
  sharpest edge. Rules: compare field-to-field or field-to-variable
  only after deciding the comparison type; force with `+ 0` or `""`;
  never compare a field against a *string constant that looks numeric*
  expecting a string comparison — the constant makes it numeric.
- **`getline` forms.** `getline` (into `$0`), `getline var`,
  `command | getline var`, `getline var < file` — each has different
  effects on `NF`, `NR`, and `FNR`. Use one form per program where
  possible; always consume the return value (§6, §14).
- **`split` with a single-space separator** is special: `split(s, a, " ")`
  splits on runs of whitespace like default field splitting, while
  other single characters are literal. `FS = " "` has the same special
  meaning; `FS = "\t"` does not mean "tabs and spaces".
- **Assigning to a field beyond `NF`** extends the record with empty
  fields and rebuilds `$0`; assigning `NF` itself truncates or extends
  the record in gawk. Avoid both outside deliberate record building.
- **`printf` formats are the output type system.** `%d` truncates a
  double toward zero; `%s` on a number applies `CONVFMT`. Pick the
  format per value, deliberately (§9).
- **`exit` runs `END`** (and `END`'s own `exit` sets the final code).
  Structure failure paths around that fact (§7), never against it.
- **`nextfile` in `BEGINFILE`-less programs** and `FNR == NR` idioms
  for two-file joins are gawk/portable-standard now (POSIX includes
  `nextfile`); `BEGINFILE`/`ENDFILE` are gawk extensions older POSIX
  lacked — current POSIX (Issue 8) includes them; mawk 1.3.4 supports
  `nextfile` but not `BEGINFILE`/`ENDFILE`. Check before use (§31).

---

## 27. Arch Linux Development

On Arch (the reference machine), the implementations install as:

```bash
# GNU Awk (reference implementation) and the language server:
sudo pacman -S gawk awk-language-server
# mawk, the portability check, is a separate small package:
sudo pacman -S mawk
```

Verified on the reference machine (2026-10-17): gawk 5.4.1 (pacman
package `gawk 5.4.1-1`), awk-language-server 0.10.6, `/usr/bin/awk`
resolves to gawk; mawk is *not* installed there and is run for
portability checks in the build sandbox (mawk 1.3.4). A machine whose
`/usr/bin/awk` is mawk (Debian's default) will run portable programs
identically and gawk programs not at all — another reason the contract
is declared in the header (§2), not discovered in production.

The working loop:

```bash
gawk --lint -f program.awk -- fixture.txt   # diagnostics gate
gawk -f program.awk -- fixture.txt          # reference run
mawk -f program.awk fixture.txt             # portability run
```

---

## 28. Testing

AWK programs are tested as filters: fixture in, expected bytes out,
exit code checked. Both halves of the split are mandatory:

- **Validation cases (~50%):** empty input; one well-formed record;
  every accepted shape; the exact bound (records == `RECORDS_MAX`
  passes); multi-file input resetting per-file state.
- **Adversarial cases (~50%):** records == `RECORDS_MAX + 1`; a record
  of `LINE_BYTES_MAX + 1` bytes; missing fields; extra fields; a field
  that is `"12x"` (numeric prefix) and `"x12"`; a huge numeric field
  (`1e400`, which converts to Inf in doubles on input in gawk — test
  what your implementation does and bound against it); CRLF line
  endings (the `\r` lands in the last field); a filename operand
  containing `=`; NUL bytes in a record (gawk tolerates them in
  strings, mawk may not — a recorded difference, §31).
- Gates, in order: `gawk --lint -f program.awk` clean (no warnings),
  reference run byte-identical to the expected fixture, mawk run
  byte-identical when portability is claimed, exit codes asserted for
  every fixture.
- Fixtures live beside the program (§3); expected output is generated
  by review, never by capturing whatever the program printed.

---

## 29. Review Checklist

- [ ] Header contract present: shapes, bounds, exit codes,
      implementation (§24).
- [ ] Every §5 bound enforced at its site; totals checked before
      addition.
- [ ] Validation precedes mutation in rule order; rejection counted.
- [ ] No implicit string/number comparison; conversions forced (§9).
- [ ] Output order deterministic; `OFMT`/`CONVFMT` deliberate (§17).
- [ ] No data reaches `system()`, a command string, or a filename (§18).
- [ ] Every opened file/pipeline closed; `getline` returns consumed
      (§14).
- [ ] Functions take parameters; locals declared; no leaked counters
      (§12).
- [ ] `gawk --lint` clean; fixtures pass under gawk and, if claimed,
      mawk (§28).

---

## 30. Anti-Patterns

- **The one-liner that grew.** A 300-character `awk '...'` in a shell
  script: unreviewed, unquoted-safely, untested. Move it to a file.
- **Silent extension creep.** `asort` appears; the program now needs
  gawk and says nothing. §2 exists to prevent this.
- **Trusting the conversion.** `if ($3 > 100)` on a field that can be
  `"abc"` (converts to 0, passes quietly). Validate shape first (§4).
- **Printing in rules, totalling in END.** Partial output on failure;
  §7's whole model inverted.
- **Hash-order output.** `for (k in counts) print k, counts[k]` —
  different bytes on the next implementation (§17).
- **`getline` without the return value.** An infinite loop or silent
  EOF read as data (§6).
- **`system("..." $0)`.** Command execution with attacker text (§18).
  There is no sanitised version of this in AWK; restructure the job.
- **Global counter leak.** A function's loop variable not declared
  local overwrites the caller's (§12) — the bug `gawk --lint` and
  code review exist to catch.

---

## 31. Implementation Differences: gawk, mawk, BWK awk

Only differences that bite real programs; the full matrices live in
the gawk manual's compatibility chapter and the mawk changelog.

| Feature / behaviour | gawk 5.4 | mawk 1.3.4 | BWK awk |
|---|---|---|---|
| `length(array)` | defined | accepts (1.3.4); not portable | historically rejected |
| `asort` / `asorti` | yes | no | no |
| `PROCINFO["sorted_in"]` | yes | no | no |
| `BEGINFILE` / `ENDFILE` | yes | no | yes (recent) |
| `nextfile` | yes | yes | yes |
| Interval expressions `{n,m}` | yes | yes (1.3.4-2020+) | yes |
| `delete array` (whole) | yes | yes | yes |
| `--lint`, `--posix`, `--sandbox` | yes | no | no |
| Multibyte-aware `length()` | yes (locale) | byte count | varies by build |
| NUL bytes in records | tolerated | may truncate | varies |
| `@namespace`, `@include` | yes | no | no |

Policy: the portable subset is the intersection — POSIX pattern-action
core, no extensions, own key counter, external sort. Anything outside
it is a gawk program with the feature named in its header (§2).

---

## 32. Reference Module

The reference is a bounded severity tally over simple log records. It
admits at most **100,000 records**, each at most **4,096** in `length()`
units. A record is a severity (`DEBUG`, `INFO`, `WARN`, `ERROR`) in
field 1, followed by any message fields. Malformed records are counted,
never totalled. A bound violation prints one diagnostic to stderr and
exits `2` **before any tally is printed** — no partial result. Clean
input exits `0`; input with malformed records prints the tally and
exits `1`. Output order is fixed by an order array (§17), so gawk and
mawk produce byte-identical output.

Time is O(records); retained state is the four counters plus the
order array — constant, independent of the record count (§15).

```awk
# severity_tally.awk -- bounded severity tally for simple log records.
#
# Contract:
#   Input record:  SEVERITY [message ...]     (fields split on FS)
#   SEVERITY is field 1, exactly one of DEBUG, INFO, WARN, ERROR.
#   Bounds: RECORDS_MAX records; LINE_BYTES_MAX per record (length()
#     units -- characters in gawk under a multibyte locale, sec. 31).
#   Output (stdout, fixed order): one "SEVERITY count" line for each
#     known severity, then "MALFORMED count". A bound violation
#     prints nothing to stdout.
#   Stderr: one diagnostic line per bound violation, with record no.
#   Exit codes: 0 = all records well-formed; 1 = malformed records
#     seen (tally printed); 2 = bound violation (no tally printed).

BEGIN {
    RECORDS_MAX = 100000
    LINE_BYTES_MAX = 4096
    order[1] = "DEBUG"
    order[2] = "INFO"
    order[3] = "WARN"
    order[4] = "ERROR"
    for (i = 1; i <= 4; i++) {
        counts[order[i]] = 0
    }
    malformed = 0
    failed = 0
}

function fail_contract(message) {
    printf "severity_tally: %s at record %d\n", message, NR > "/dev/stderr"
    failed = 1
    exit 2
}

NR > RECORDS_MAX {
    fail_contract("record bound exceeded")
}

length($0) > LINE_BYTES_MAX {
    fail_contract("record length bound exceeded")
}

NF == 0 {
    malformed++
    next
}

$1 in counts {
    counts[$1]++
    next
}

{
    malformed++
}

END {
    if (failed) {
        exit 2
    }
    for (i = 1; i <= 4; i++) {
        printf "%s %d\n", order[i], counts[order[i]]
    }
    printf "MALFORMED %d\n", malformed
    exit (malformed > 0 ? 1 : 0)
}
```

Fixture `tally_in.txt` (the blank line is deliberate — `NF == 0` is
malformed, §8):

```text
INFO service started
WARN disk above 80 percent
ERROR disk write failed
INFO request handled
BOGUS something else
ERROR second failure

DEBUG trace line
```

Expected stdout, byte-identical under gawk and mawk, exit code `1`:

```text
DEBUG 1
INFO 2
WARN 1
ERROR 2
MALFORMED 2
```

Run instructions and actual validation results are recorded with this
collection's validation notes. This is a deliberately small reference
for contracts, bounds, and failure publication, not a claim to
implement the process or security policies described elsewhere.

---

## 33. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching your
pinned version):

- **[A1]** [IEEE Std 1003.1-2024, awk utility](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/awk.html)
  — record/field model, numeric strings, special patterns, exit behaviour.
- **[A2]** [GNU Awk User's Guide (gawk 5.4)](https://www.gnu.org/software/gawk/manual/)
  — `--lint`, `--posix`, `--sandbox`, `PROCINFO`, `getline` forms,
  compatibility chapter used for §31.
- **[A3]** [mawk 1.3.4 manual page](https://invisible-island.net/mawk/manpage/mawk.html)
  — supported features and differences used for the portable subset.
- **[A4]** [awk-language-server (Beaglefoot)](https://github.com/Beaglefoot/awk-language-server)
  — the LSP Diver wires in `lsp/awk_ls.lua`; version 0.10.6 verified on
  the reference machine.
- **[A5]** Diver catalogue files consulted 2026-10-17: `lsp/awk_ls.lua`
  (server `awk`), `linters/gawk.lua` (the `gawk --lint` wiring),
  `lua/formatters/init.lua` (the `awkfmt` registry entry whose adapter
  file is absent — §2 records the consequence).

The numeric limits, naming choices, function-size review threshold, and
example API are this guide's policy choices, not claims that the language
specification mandates them.

---

# Compact Tiger Style AWK Card

<details>
<summary><strong>Open the condensed rules</strong></summary>

**Safety:** validate every record before it mutates state; bound records,
line length, fields, keys, and totals; treat filenames, `=` operands, and
`ENVIRON` as hostile input; never let data reach a command string.

**Performance:** one pass, O(records); hoist regex constants; spawn nothing;
retained state proportional to the key bound, never the record count.

**Developer experience:** header contract on every program; deterministic
output order; `gawk --lint` clean; fixtures byte-checked under both
implementations when portability is claimed.

</details>

**Final rule:** a reviewer should be able to identify the program's limits,
invariants, state transitions, resource owners, failure behavior, and external
capabilities without reverse-engineering hidden conventions.
