<!-- TIGER_STYLE_FISH.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Fish

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** fish 4 (reference build 4.9.3)
**Line-width review target:** 100 columns, subject to the language formatter
**Ordinary function review threshold:** 70 physical source lines
**Platform emphasis:** Arch Linux; portable core with explicit OS adapters

This guide follows the structure of the Lua guide while adapting contracts,
errors, numbers, ownership, concurrency, tooling, and examples to fish.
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
31. [Fish Is Not POSIX: The Difference Table](#31-fish-is-not-posix-the-difference-table)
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
state unchanged, partially updated, or requiring recovery. For a fish script
the commit is usually the final output or file change; a script that fails
halfway through a mutation has already answered the question wrong (§7, §19).

---

## 2. Language and Runtime Assumptions

Declare the target in the file header: fish major version and whether the
file is an **interactive config fragment** or a **kept script**. This guide's
reference is fish 4.9.3; fish 4 is the Rust-based rewrite of the shell
(fish 4.0 completed the C++→Rust port), and its language differs from the
3.x series in details this guide calls out where they matter.

Facts the guide relies on, from the fish documentation:

- Fish is **not POSIX** and does not try to be: no word splitting, no
  `$?` (it is `$status`), no subshell syntax, no `local` keyword. §31 is
  the difference table; code ported from bash must be re-derived, not
  transliterated.
- Every variable is a **list of strings**. A scalar is a one-element
  list; an unset variable and an empty list are different states (§8).
- Expansions do not split on whitespace. An unquoted `$var` passes each
  list element as its own argument; a quoted `"$var"` passes one
  argument with elements joined by spaces (§10, §26).
- Exit status is a first-class value: every command sets `$status`,
  and pipelines additionally set `$pipestatus` (§7).
- Command substitution runs in a child scope: variable changes inside
  `( ... )` do not escape it. Both `( ... )` and `$( ... )` are
  accepted by fish 4 (verified on the reference build).
- There is no exception mechanism, no `set -e`. Error handling is
  status checking, written out (§7).

### Toolchain pairing

The tools this guide assumes, verified against the Owner's diver catalogues:

- **LSP:** fish-lsp (ndonfris/fish-lsp; Diver `lsp/fish_ls.lua` pairs the
  server with the native syntax check below).
- **Lint:** the native parse check `fish --no-execute`, wired as Diver's
  fish linter (`linters/fish.lua`). It reports syntax errors with the
  offending line and a caret.
- **Formatting:** `fish_indent`, which ships with fish itself (Diver
  `formatters/fish_indent.lua`). It is opinionated and has no width or
  indentation options; `--check` is the gate form. Diver's adapter uses
  it as a stdin/stdout filter; the binary also offers `--write`.
- **Debugging (DAP):** not-configured. Fish has no DAP adapter in Diver;
  debugging is `status stack-trace` output, `functions --details`, and
  fixture-driven runs (§28).

A missing tool is a missing gate, not a passed one.

---

## 3. File and Module Layout

- A kept script starts with `#!/usr/bin/env fish` and the header
  contract (§24), then bound constants, then helper functions in
  dependency order, then the entry point at the bottom. A config
  fragment states what it is instead of pretending to be a script.
- Functions are autoloaded from `~/.config/fish/functions/` one file
  per function, named after the function — outside a repo, that
  directory *is* the module system. Kept project scripts define their
  functions in the file and do not depend on autoload order.
- Sourcing a file executes it. A file meant to be both sourced and run
  guards its entry point (`status filename` comparisons) or accepts
  that inclusion means execution; say which in the header.
- Imports do not exist; dependencies are commands and functions,
  declared in the header (§25).

---

## 4. Assertions, Preconditions, and Postconditions

Fish has no assert statement. Preconditions are ordinary `test`/`if`
checks at the boundary, and they stay in shipped code:

- Argument count and shape are checked against `$argv` before any use;
  a function that needs exactly two arguments says so and returns `2`
  (the usage status, §7) otherwise.
- File preconditions use `test -e/-f/-d/-r` or the `path is` filters;
  command preconditions use `command --query name` (quiet existence)
  — checked once, at the boundary, not rediscovered per loop iteration.
- Postconditions are verified before reporting success: a function
  that claims to have written a file tests that it exists and is
  non-empty when that is the contract. "The command ran" is not a
  postcondition; "the output is there and shaped right" is.
- Internal invariants that cannot be checked cheaply are comments
  with teeth: a `switch` whose default arm errors out is an assertion
  that survives; a comment alone is not.

---

## 5. Bound Everything

Quantities that grow with input get named constants (`set -l`, script
or function scope), units in the name:

| Quantity | Example name | Why |
|---|---|---|
| Loop iterations | `iterations_max` | `for` over a list is `count`-bounded or it is not bounded at all |
| Lines read | `records_max` | a `while read` over hostile stdin is an unbounded loop |
| Files visited | `files_max` | globs over a tree expand before the loop starts |
| Captured output | `output_lines_max` | `(cmd)` captures every line into memory (§15) |
| Retries | `attempts_max` | with a delay between attempts, never a tight spin |
| Message/line size | `line_chars_max` | one line of a stream is one allocation |

Check the counter where it grows (`if test $records -gt $records_max`),
fail with the §7 protocol, and never let the *consumer* of a captured
list discover the bound for you.

---

## 6. Control Flow

- Early `return`/`exit` for invalid cases; the happy path is the least
  indented path.
- `if cmd` tests status directly — prefer it over capturing `$status`
  into a variable and comparing, which races with every intervening
  command including the assignment's own expansions.
- `and`/`or` chains are for one-liners whose failure is the message;
  anything with a third step becomes an `if`.
- `switch` for dispatch on one value, with a `case '*'` arm that is an
  error unless "anything else" is genuinely valid (§4).
- Loops: `for` over a list, `while` over a condition with a counter
  (§5), `while read` with its status consumed (`read ...; or break`).
  A `while true` without a counter and a break condition is an
  unbounded loop wearing a costume.
- No recursion over input-shaped data; fish function calls are process
  state and stack depth is not a contract.

---

## 7. Error Handling

Status is the error channel, and it is lossy if ignored:

- After every command whose failure changes what happens next, check
  status: `if cmd`, `cmd; or return 1`, or capture `$status`
  **immediately** — any other command (including `set` with a command
  substitution) overwrites it.
- Pipelines: `$status` is the *last* stage's status. When an earlier
  stage matters (a producer, a filter), read `$pipestatus` before
  anything resets it, and say which stage each code belongs to.
- Statuses are part of the contract: `0` success; `1` general failure
  or "no result" (test/contains conventions); `2` usage error. A
  script's statuses are declared in its header (§24).
- Diagnostics go to stderr (`>&2`), name the script and the failing
  input, and stop there. Stdout is data; a diagnostic on stdout is a
  corrupted result (§17).
- Expected absence is not an error: `set --query`, `command --query`,
  and `contains` return `1` as a *query answer*. Treat query statuses
  as values, not failures.

---

## 8. Absence, False, and Defaults

Fish has three states where other languages have two, and conflating
them is the standard bug:

- **Unset**: `set --query name` is false. The variable does not exist.
- **Empty list**: the variable exists with zero elements;
  `count $name` is `0`. Expansion of an empty list in an argument
  position removes the argument entirely; in a quoted expansion it is
  one empty argument. Know which you need.
- **Empty string element**: a one-element list whose element is `""`;
  `test -z "$name"` is the test for it.

There is no truthiness: `if $flag` runs `$flag` as a command. Conditions
are commands — `test`, `contains`, `set --query` — returning status.
Defaults are assigned explicitly at the boundary:

```fish
if not set --query timeout_seconds
    set -l timeout_seconds 30
end
```

never as a side effect of an expansion buried mid-command.

---

## 9. Numbers, Counts, and Units

- Fish variables are strings; arithmetic is the `math` builtin
  (double precision; integer-looking results print without decimals)
  or `test` for integer comparisons. State the precision you rely on:
  doubles are exact integers only to 2^53, and `math` formatting
  (`--scale`) decides how a result prints — set it when bytes matter.
- `count` is the length function; counts are elements, not bytes.
  `string length` counts characters; byte counts come from the
  consumer's contract, not from fish string functions.
- Names carry units (`timeout_seconds`, `line_chars_max`,
  `size_bytes`): the reader has no type system to consult.
- Comparisons: `test $a -gt $b` is integer-only and errors on
  non-integers; `math` compares as doubles. Pick per contract and
  validate the shape first (§4) — `test` on `"abc"` is an error
  message, not a `false`.

---

## 10. Collections and Data Shapes

The list is the only collection; mastery is expansion discipline:

- `$list` unquoted = one argument per element. `"$list"` = one
  argument, elements joined by spaces. `$list[2]` is the second
  element (1-based); `$list[-1]` is the last; ranges `$list[2..4]`
  slice. Indexing past the end yields an empty expansion, not an
  error — bound-check with `count` when the index is data (§5).
- Cartesian expansion: `{$a,$b}` braces and adjacent lists multiply
  (`echo a{b,c}d` prints `abd acd`). Powerful for path building,
  explosive with data-shaped lists — bound the product (§5).
- `set name[$i] value` replaces one element; `set --append` and
  `set --prepend` grow the list deliberately. `set --erase name[$i]`
  removes an element; indexes shift.
- Splitting and joining are explicit: `string split`, `string join`,
  `string split0` for NUL-separated data (the only safe shape for
  filenames from another program, §19).
- Associative data has no native home: use parallel lists, or a
  delimiter-joined single list with a delimiter data cannot contain,
  and say so. Reaching for joined-string maps silently is how keys
  with spaces corrupt a script.

---

## 11. State and Mutation

- A script's state is its variables, the cwd, and the job table.
  Each gets an owner: variables are `set -l` in one function,
  cwd changes (`cd`) happen in one place and are restored or are the
  point of the script, jobs are waited for (§14, §21).
- Command substitution runs in a child scope: counters incremented
  inside `( ... )` are lost. Accumulate in the main flow, not inside
  a substitution.
- Universal variables (§13) are *cross-process persistent state*;
  a script mutating them mutates the user's future shells. That is
  configuration work, and it is never a side effect of a filter.
- `set` inside a function without a scope flag modifies the visible
  variable if one exists, else creates a function-local one — name
  the scope (`-l`/`-g`) at every `set` in kept code so the reader
  does not have to simulate the lookup.

---

## 12. Function Design

- Functions take input through `$argv`, validated at entry (§4), and
  return results by stdout *or* status — the contract says which.
  Diagnostics never share stdout with results (§7).
- Ordinary functions stay near or below 70 physical lines (§1);
  fish's line-oriented syntax makes long functions genuinely hard to
  audit, so the threshold bites here more than elsewhere.
- `functions --copy` and wrappers are how fish overrides behaviour;
  a wrapper that calls its own name recurses — call `command name`
  inside (§18).
- Event handlers (`--on-event`, `--on-variable`, `--on-signal`) are
  registered side effects: they belong in interactive config, are
  named in the header when a script installs one, and are erased
  (`functions --erase`) by whoever installed them when done.
- A function that erases or redefines another function is a state
  change of the worst kind; kept scripts do not do it outside a
  documented plugin protocol.

---

## 13. Scope

Fish scopes, innermost out: **local** (block/function), **global**
(the session), **universal** (persisted per-user in
`~/.local/share/fish/fish_variables`, shared by every fish process
the user runs, past and future).

- Default in kept code: `set -l` everywhere; `set -g` for deliberate
  script-level state, commented as such; `set -U` forbidden in
  scripts (§SKILL rule) and reserved for interactive preference
  setting by hand.
- Blocks (`begin ... end`) create a local scope for `set -l`; loops
  do not isolate iterations — a variable set in iteration one is
  visible in iteration two, which is how counters work and how
  leftovers leak. Initialise per-iteration state at the loop top.
- Exported (`set -x`) is an attribute, not a scope: it can ride on
  any scope and puts the variable into child processes' environments.
  Export at the boundary that spawns the child, and `--unexport`
  when the need passes.
- Shadowing a builtin or a user's function with a function of the
  same name is a scope decision with global reach; §18 covers the
  security side, the design rule is: don't, outside a named wrapper.

---

## 14. Resource Lifetime

- Files: opened by redirection are the shell's; closed when the
  command ends. Files a script creates (temp files, outputs) are the
  script's: create with `mktemp`, remove in the same function that
  created them, on failure paths too (a `function --on-process-exit`
  handler or explicit cleanup before each `return`).
- Background jobs (§21) are resources: `wait` reaps them; a script
  that exits leaving jobs running has leaked processes into the
  user's session.
- File descriptors: fish redirection is per-command (`2>file`,
  `>>file`); fish has no held-descriptor idiom like the POSIX
  `exec 3<>file` — a loop that re-opens its file per command pays
  the open per iteration, which is a §16 fact to design around, not
  a lifetime to fake.
- Locks: fish has none built in; a script that must exclude peers
  uses a lock *directory* (`mkdir` is atomic) with the owner named,
  and treats a stale lock as a reported error, not an invitation.

---

## 15. Memory and Allocation

- Memory grows with list sizes and captured output. `(cmd)` reads the
  command's entire stdout into a list, one element per line: the
  classic fish memory bug is capturing a firehose to count it.
  Stream with `while read` when the consumer is incremental (§5).
- Globs expand fully before execution: `for f in **.txt` materialises
  the tree walk as a list first. On big trees that list *is* the
  memory contract; bound it or walk with `find | while read` (§19).
- Universal variables are re-read and re-written by every fish
  process; growing them (long lists, embedded blobs) taxes every
  shell the user opens. Keep them tiny (§13).

---

## 16. Performance

- Fish startup and per-command fork/exec dominate script costs; the
  optimisations are structural: prefer builtins (`string`, `path`,
  `math`, `test`) over external `sed`/`awk`/`expr` calls in loops —
  a builtin costs no process.
- One external command over a whole stream beats one external
  command per line by orders of magnitude; if the design needs
  per-line externals, the design is a different program (§20).
- Command substitution hides processes: `(seq 100000)` in a loop is
  100,000 processes wearing a trench coat. Count processes, not
  lines, when reviewing.
- Measure with `time` on a realistic fixture; `fish --profile`
  exists for startup work. Do not optimise interactive feel at the
  expense of script contracts.

---

## 17. Determinism

- List order is insertion order and stable; glob expansion results
  are sorted by the shell. Iteration over either is deterministic —
  *if* the underlying directory order is not smuggled in through
  `find` or `ls` output, which arrives in filesystem order and must
  be sorted (the `path sort` filter or `sort` under `LC_ALL=C`).
- `string` case operations and `string match` collation follow the
  locale; byte-order contracts set `LC_ALL=C` at the call site.
- `random` is unseeded entropy; a script needing reproducible choice
  takes the seed (or the choice) as an argument. Time (`date`),
  `$fish_pid`, and job order are nondeterminism — keep them out of
  outputs that are compared byte-for-byte in tests (§28).
- Environment: a script's result must not depend on the user's
  interactive state (cwd excepted when declared, §24 header).
  Universal variables the script *reads* are dependencies; name
  them (§25).

---

## 18. Security

- **`eval` is forbidden on data.** `eval` exists, and there is no
  sanitised way to run a string containing record data as code.
  Restructure: dispatch with `switch`, build argv as a list.
- **Command-name injection:** a variable used as a command word runs
  whatever it names. Command words come from program text or a
  validated allowlist, never from data. Use `command cmd` /
  `builtin cmd` to bypass same-named functions when the genuine
  tool is meant (§12).
- **Option injection:** an expansion used as an argument can start
  with `-`. Separate options from data with `--` where the tool
  supports it, and `./`-prefix paths built from data (§19).
- **Universals as persistence:** `set -U` in anything automated is
  a persistence mechanism other tools will trip over (§13); it is
  also where a malicious function would hide. Audit it.
- **History:** interactive fish records commands in
  `~/.local/share/fish/fish_history`. Secrets typed at the prompt
  persist there; scripts that handle secrets read them from files
  or the environment, never from argv that history or `ps` can see.
- Private mode (`fish -P`/`--private`) disables history and
  universal persistence for the session; scripts handling sensitive
  material say whether they require it.

---

## 19. Filesystem Safety

- Filenames are arbitrary bytes except `/` and NUL: spaces, newlines,
  leading dashes, glob characters. The safe pipeline for names is
  NUL-separated data (`string split0`, `find -print0`) or fish's own
  glob with quoted patterns — never newline-separated names parsed
  back into lists.
- An unmatched glob is an error in fish (`No matches for wildcard`),
  which is a safety feature: a script that proceeds on an empty
  expansion by accident is a bug this catches. Where "no files" is
  valid, say so by testing the producer (`path filter` / `test`)
  rather than swallowing the error.
- Writes: fish redirection truncates on `>`. A script producing a
  file another process consumes writes a `mktemp` sibling and
  renames it (`mv` within one filesystem is atomic) — the rename is
  the commit (§1).
- `cd` failures are status failures: `cd $dir; or exit 1`. A script
  that continues in the wrong directory fails *dangerously*, not
  loudly (§7).

---

## 20. Processes and Shells

- Every external command is a child with a status (§7) and no
  timeout unless the script builds one (a bounded `while` poll or
  the external `timeout` command where available — named in the
  header when required).
- Pipelines: all stages run concurrently; a consumer that exits
  early SIGPIPEs the producer. Long pipelines in scripts name their
  stages and read `$pipestatus` (§7).
- Command substitution captures and waits: the substitution is done
  when the command is done. Streaming designs use `while read` over
  a pipeline, not captures (§15).
- A script that spawns a shell (`bash -c`, `sh -c`) with built text
  re-opens the injection surface fish removed; pass argv arrays to
  the child shell or do not spawn it (§18).

---

## 21. Concurrency and Async Work

Fish concurrency is job control: `cmd &` starts a job, `$last_pid`
names it, `jobs` lists the table, `wait` reaps.

- One owner per job (§14): the function that backgrounds work waits
  for it, on failure paths too. A job outliving its script attaches
  to the user's interactive session as a surprise.
- Bounded fan-out: at most `jobs_max` concurrent jobs (a named
  constant, §5), admitted by waiting for a slot — never by launching
  the whole list and hoping.
- Shared state between jobs is files, not variables: each job is its
  own process lineage for external commands. Two jobs appending to
  one file interleave at write granularity; one writer per file.
- Signals: interactive job control (`Ctrl-C`/`Ctrl-Z`) belongs to the
  terminal session; scripts that trap signals (`function --on-signal`)
  name the handler, keep it tiny, and restore default behaviour —
  or, more often, correctly do nothing and let the default kill run.

---

## 22. Naming

- Functions and variables: `snake_case`. Constants (bounds):
  `UPPER_SNAKE_CASE`, set once at the top of their owner.
- Units in names: `timeout_seconds`, `records_max`, `path_count`.
  Fish will not check them; the name is the type (§9).
- Verb-noun function names (`read_records`, `print_tally`); a
  function named after a builtin or common tool is a §13/§18 event,
  not a convenience.
- Predicates read as questions and return status: `is_ready`,
  `has_capacity` — used as `if is_ready`, never as string output
  later parsed back into a decision.

---

## 23. Formatting

`fish_indent` is the formatter and the whole policy:

- It ships with fish, takes no style options, and its output is
  canonical: 4-space block indentation, its own line-breaking for
  pipelines and continuations. `fish_indent --check file.fish`
  exits nonzero when a file differs from canonical form;
  `fish_indent` as a filter (Diver's adapter form) rewrites stdin
  to stdout, and `--write` formats in place.
- Do not hand-tune layout against it: a diff with `fish_indent`
  output is a formatting failure regardless of taste (§2).
- Lines fish_indent leaves long stay at or under the 100-column
  review target by shortening names and splitting conditions, not
  by trailing whitespace tricks.
- Comments are indented with their block; a comment that fish_indent
  moves was attached to the wrong line.

---

## 24. Comments and Documentation

The header comment is the contract and is mandatory for kept scripts:

- what it does, its arguments (count, shape, defaults), and what it
  reads on purpose (environment variables, universals, cwd);
- every §5 bound with its value;
- exit statuses (§7) and what each publishes;
- the target (§2): fish major version, script vs config fragment.

Inline comments explain why — a scope choice, a forced conversion, a
quoted expansion that must stay quoted even though it looks odd.
Function headers state the function's own contract in miniature:
inputs, outputs (stdout data *or* status), side effects.

---

## 25. Dependencies

- Commands are dependencies: list them in the header, check the
  load-bearing ones at the boundary (`command --query`), and fail
  with a named missing tool rather than a mid-run `Unknown command`.
- Functions from `~/.config/fish/functions/` are dependencies with a
  load order (autoload on first call). A kept script that uses them
  inherits the user's whole config as a dependency — prefer
  self-contained scripts, or state the dependency.
- Other fish files sourced at runtime (`source`, `.`) are code
  dependencies: pin their path, check existence before sourcing,
  and never source a path built from unvalidated data (§18).
- The interpreter is a dependency: fish version differences (§31)
  are handled by declaring the floor in the header, not by feature
  sniffing scattered through the code.

---

## 26. Language-Specific Engineering

Fish's own traps, each of which has bitten real scripts:

- **The vanishing argument.** `cmd $empty_list` passes *no*
  argument; `cmd "$empty_list"` passes one empty one. When a flag
  needs a value position held, quote deliberately (§8).
- **`$status` is perishable.** Any command — including the `set`
  meant to save it, if that `set` has a command substitution —
  replaces it. Save it in a plain `set -l code $status` as the very
  next token after the command (§7).
- **Lists in string clothing.** `set x a b` then `echo $x[1]`
  surprises bash natives twice (indexing from 1, and `$x` being all
  of it). Teach with `count`, not with folklore.
- **Cartesians.** `for p in $roots/$names` multiplies lists pairwise
  by position; `for p in {$roots,$names}` is different again;
  adjacent-string expansion `echo $prefix$suffix` performs a
  cartesian product of the two lists. Product sizes are bounds (§5).
- **`test` string vs integer.** `test "$n" -gt 3` needs an integer
  `n`; `test "$s" = "x"` is the string form. Feeding a non-integer
  to `-gt` is an error status (2 from `test`), silently "false" in
  an `if` — validate shape first (§9).
- **`read` splits only across multiple names.** With exactly one
  variable, `read -l line` assigns the whole line as one element
  (verified on the reference build); with several names it splits on
  spaces and the last variable takes the remainder. `read first rest`
  and `read line` are different contracts — pick deliberately.
- **Abbreviations are interactive-only.** `abbr` expansions never
  fire in scripts; a script that "works at the prompt" because of
  an abbreviation is broken as shipped.

---

## 27. Arch Linux Development

On Arch (the reference machine), fish and its tooling install as:

```bash
sudo pacman -S fish fish-lsp   # fish 4.9.3 (ships fish_indent); fish-lsp 1.1.5
```

Verified on the reference machine (2026-10-17): fish 4.9.3
(package `fish 4.9.3-1`) and fish-lsp 1.1.5 (package `fish-lsp
1.1.5-1`); `fish`, `fish_indent`, and `fish-lsp` all in `/usr/bin`.
The shell itself needs no provisioning dance: the parse check and
formatter ship with the same package the scripts run under.

The working loop:

```fish
fish --no-execute script.fish        # parse gate
fish_indent --check script.fish      # format gate
fish script.fish < fixture.txt       # reference run
```

---

## 28. Testing

Fish scripts are tested as processes: fixture in, bytes out, status
checked. Both halves are mandatory:

- **Validation cases (~50%):** no arguments where none are required;
  well-formed input at the exact bounds (records == `RECORDS_MAX`
  passes); empty input (valid, zero results) distinguished from
  malformed input; output byte-compared to the expected fixture.
- **Adversarial cases (~50%):** one record past the bound; an
  over-length line; a missing input file; a file that is a directory;
  arguments beginning with `-`; input with CRLF endings (the `\r`
  arrives inside the last field — decide what the contract does);
  a producer stage that fails mid-pipeline (assert `$pipestatus`
  handling); running under `env -i` with no universals and a bare
  environment, so interactive leakage (§17) fails the test instead
  of passing by accident.
- Gates in order: `fish --no-execute`, `fish_indent --check`, the
  fixture suite with statuses asserted. The `--no-execute` gate is a
  parse, not a proof — it does not run the script.
- Upstream's `littlecheck` harness exists for fish's own test suite;
  it is not installed on the reference machine and is not required:
  plain fixture scripts with `diff` and status assertions are the
  house pattern. A test that only echoes "ok" is not a test.

---

## 29. Review Checklist

- [ ] Header contract present: arguments, bounds, statuses,
      deliberate environment reads (§24).
- [ ] Every fallible command's status consumed correctly (`$status`
      immediately; `$pipestatus` for pipelines) (§7).
- [ ] Loops, reads, globs, captures bounded by named constants (§5).
- [ ] Scopes deliberate: `set -l` default, no `set -U` in scripts,
      exports at the boundary only (§13).
- [ ] Unset vs empty vs empty-string tested with the right probe
      (§8).
- [ ] No `eval` of data; command words and option positions defended
      (§18).
- [ ] Jobs owned and waited; temp files removed on all paths (§14).
- [ ] `fish --no-execute` and `fish_indent --check` clean (§28).

---

## 30. Anti-Patterns

- **The bash transliteration.** `$?`, backticks, `local x=`,
  `[[ ... ]]` pasted into a `.fish` file. It parses as *something*
  and means nothing intended (§31).
- **Universal-variable state.** A script that remembers via `set -U`
  has written to the user's every future shell (§13).
- **Status laundering.** `cmd | head -1` then reporting success:
  the producer's failure vanished into the pipe (§7).
- **The prompt-only script.** Works interactively thanks to an
  abbreviation, a universal, or a function in the user's config;
  fails as shipped. Test under `env -i` (§28).
- **Captured firehose.** `(cat huge.log)` counted with `count`
  instead of streamed (§15).
- **Recursive functions over input.** Depth is data (§6).
- **`eval` of a built string.** §18. There is no careful version.
- **Silent `cd`.** Continuing in the wrong directory after a failed
  `cd` (§19).

---

## 31. Fish Is Not POSIX: The Difference Table

| Concern | POSIX shell | fish 4 |
|---|---|---|
| Exit status | `$?` | `$status`; `$pipestatus` for stages |
| Variables | strings, split on expansion | lists; no word splitting |
| Local scope | `local` (extension) | `set -l`; blocks scope locals |
| Persistent variables | none built in | universal vars in `fish_variables` |
| Command substitution | `` `...` ``, `$(...)` | `( ... )`, `$( ... )` |
| Subshell | `( ... )` | none; substitutions use a child scope |
| Arithmetic | `$(( ... ))` | `math` builtin |
| String tests | `test`, `[ ]` | `test` plus the `string` builtin |
| Indexing | `${a[i]}` (ksh/bash arrays) | `$list[i]`, 1-based, negatives from the end |
| Unmatched glob | literal passthrough (default) | error: no matches |
| Functions | definitions, no autoload | autoload from `functions/` dir |
| Here-documents | `<<EOF` | none; use `printf`/`echo` pipelines or `string` |

Policy: treat fish as its own language that happens to launch the
same programs. A construct borrowed from POSIX shell is presumed
wrong until the fish documentation says otherwise.

---

## 32. Reference Module

The reference is the family severity tally (the AWK guide's §32
contract, same fixture, same expected bytes) implemented as a kept
fish script: at most **100,000 lines**, each at most **4,096
characters**. A line is a severity (`DEBUG`, `INFO`, `WARN`, `ERROR`)
as its first field, followed by any message. Malformed lines are
counted, never totalled. A bound violation prints one diagnostic to
stderr and exits `2` before any tally is printed; clean input exits
`0`; malformed lines print the tally and exit `1`. Output order is
fixed by an explicit order list, so the bytes match the AWK
reference exactly.

```fish
#!/usr/bin/env fish
# severity_tally.fish -- bounded severity tally for simple log records.
#
# Contract:
#   Input (stdin): one record per line: SEVERITY [message ...]
#   SEVERITY is the first field, exactly one of DEBUG, INFO, WARN,
#     ERROR.
#   Bounds: RECORDS_MAX lines; LINE_CHARS_MAX characters per line.
#   Output (stdout, fixed order): one "SEVERITY count" line for each
#     known severity, then "MALFORMED count". A bound violation
#     prints nothing to stdout.
#   Stderr: one diagnostic line per bound violation, with the
#     record number.
#   Exit status: 0 = all records well-formed; 1 = malformed records
#     seen (tally printed); 2 = bound violation (no tally printed).

function main
    set -l records_max 100000
    set -l line_chars_max 4096
    set -l order DEBUG INFO WARN ERROR
    set -l counts 0 0 0 0
    set -l malformed 0
    set -l records 0

    while true
        read -l line
        or break

        set records (math $records + 1)
        if test $records -gt $records_max
            echo "severity_tally: record bound exceeded at record $records" >&2
            return 2
        end
        if test (string length -- $line) -gt $line_chars_max
            echo "severity_tally: record length bound exceeded at record $records" >&2
            return 2
        end

        set -l trimmed (string trim -- $line)
        if test -z "$trimmed"
            set malformed (math $malformed + 1)
            continue
        end

        set -l severity (string split -f1 " " -- $trimmed)
        if contains -- $severity $order
            set -l index (contains -i -- $severity $order)
            set counts[$index] (math $counts[$index] + 1)
        else
            set malformed (math $malformed + 1)
        end
    end

    set -l index 1
    for severity in $order
        echo $severity $counts[$index]
        set index (math $index + 1)
    end
    echo MALFORMED $malformed

    if test $malformed -gt 0
        return 1
    end
    return 0
end

main
exit $status
```

Fixture `tally_in.txt` (the blank line is deliberate) and expected
stdout, byte-identical to the AWK reference's, exit status `1`:

```text
INFO service started
WARN disk above 80 percent
ERROR disk write failed
INFO request handled
BOGUS something else
ERROR second failure

DEBUG trace line
```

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

- **[F1]** [fish language documentation](https://fishshell.com/docs/current/language.html)
  — lists, expansions, scopes, status, job control.
- **[F2]** [fish commands: `set`](https://fishshell.com/docs/current/cmds/set.html)
  and [`string`](https://fishshell.com/docs/current/cmds/string.html),
  [`fish_indent`](https://fishshell.com/docs/current/cmds/fish_indent.html),
  [`fish`](https://fishshell.com/docs/current/cmds/fish.html) — flag and
  scope semantics used across §7, §8, §13, §23.
- **[F3]** [fish 4.0 release notes](https://fishshell.com/blog/2025/02/27/fish-4.0/)
  — the Rust rewrite and 4.x behaviour changes behind §2.
- **[F4]** [fish-lsp (ndonfris)](https://github.com/ndonfris/fish-lsp) —
  the LSP Diver wires in `lsp/fish_ls.lua`.
- **[F5]** Diver catalogue files consulted 2026-10-17: `lsp/fish_ls.lua`,
  `lua/formatters/fish_indent.lua` (the stdin/stdout filter form),
  `lua/linters/fish.lua` (the `--no-execute` wiring).

The numeric limits, naming choices, function-size review threshold, and
example API are this guide's policy choices, not claims that the language
specification mandates them.

---

# Compact Tiger Style Fish Card

<details>
<summary><strong>Open the condensed rules</strong></summary>

**Safety:** validate arguments and statuses at every boundary; bound
loops, reads, and captures; never `eval` data; never let a script write
universal variables; fail on stderr with a nonzero status.

**Performance:** builtins over per-line externals; stream instead of
capturing; count processes spawned, not just lines written.

**Developer experience:** header contract on every script; `set -l` by
default; fish_indent is the style, unargued; fixtures run under `env -i`
so interactive leakage fails loudly.

</details>

**Final rule:** a reviewer should be able to identify the program's limits,
invariants, state transitions, resource owners, failure behavior, and external
capabilities without reverse-engineering hidden conventions.
