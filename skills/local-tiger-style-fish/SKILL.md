---
name: local-tiger-style-fish
description: >
  Write or review fish shell code in the Owner's Tiger Style: safety-first fish standard with explicit contracts, bounded work, and disciplined variable scope. Use when writing, regenerating, refactoring, reviewing, or debugging fish - especially kept scripts, functions, and config that must run non-interactively and fail loudly. Toolchain pairing: fish-lsp for LSP, fish_indent for formatting (ships with fish itself), and the native fish --no-execute parse check Diver wires as its fish linter; no DAP is catalogued for fish. Covers contract-first script design, list and scope discipline (local/global/universal), status-based error handling with $status and $pipestatus, quoting and expansion traps, bounded loops and reads, and half-adversarial test splits. Trigger keywords: fish shell, set -l, universal variables, fish_indent, string builtin, command substitution, $status. See references/TIGER_STYLE_FISH.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires fish 4 (reference: 4.9.3) with fish_indent, and fish-lsp for LSP support. Built for Neovim with the Owner's diver config (lsp/fish_ls.lua, formatters/fish_indent.lua, linters/fish.lua); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: fish
    lsp: fish-lsp
    formatter: fish_indent
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Fish

## Purpose

Apply the Owner's Tiger Style standard to fish. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_FISH.md](references/TIGER_STYLE_FISH.md); this
file is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the target up front: fish 4 (reference build 4.9.3) and
   whether the code is an interactive config fragment or a kept,
   non-interactive script. A script must not depend on interactive
   state (abbreviations, universal variables, `config.fish` order).
2. Lay the file out top-to-bottom: shebang/header comment carrying the
   contract, bound constants, helper functions, then the main flow.
3. Validate external input at the boundary: argument count and shape,
   file existence with `test`/`path is`, command results by `$status`.
   Reject with a diagnostic on stderr and a nonzero `exit`.
4. Bound everything with named constants: loop iterations, lines read,
   files visited, bytes captured from a command substitution.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every script and function answers: permitted
  arguments, rejected arguments, max work, what state it changes
  (including none), failure behaviour (status code, message, partial
  output or none).
- **Errors:** fish has no exceptions; status is the error channel.
  Check `$status` (or use `and`/`or` and `if` conditions) after every
  command whose failure matters, and never let a failed command's
  output flow into the next stage unexamined. Pipeline stages report
  through `$pipestatus`; `$status` alone is only the last stage's.
- **Bound everything.** Loops over lists, globs, and `read` lines get
  explicit counters against named maxima. A command substitution
  captures an unbounded list — cap what consumes it.
- **Control flow:** early `return`/`exit` for invalid cases; `switch`
  for value dispatch; plain `for`/`while` for stateful work. No
  recursion over input-shaped data.
- **Absence discipline:** an unset variable and an empty list are
  different facts — `set --query name` tests existence, `count $name`
  tests emptiness. Never use one for the other. A variable expansion
  of an empty list vanishes from the command line entirely; quote
  (`"$name"`) when an empty argument must still be an argument.
- **Names:** `snake_case` for functions and variables, units in names
  (`timeout_seconds`, `files_max`). Prefix script-owned globals;
  locals are `set -l` by default, always.
- **Scope discipline:** `set -l` inside functions; `set -g` only for
  deliberate script state; **`set -U` (universal) is forbidden in
  kept scripts** — it persists to `~/.local/share/fish/fish_variables`
  and leaks across sessions and machines' expectations. Exports are
  `set -x` at the boundary that needs them, nowhere else.
- **Formatting:** fish_indent is the formatter, unconfigured and
  unconfigurable — it ships with fish and defines the canonical
  layout. `fish_indent --check` is the gate. Do not fight it or
  substitute another style.
- **Functions:** ordinary functions stay near or below 70 lines, take
  input via `$argv` validated at entry, and communicate results by
  stdout (data) or status (verdict) — never both for the same fact.
- **Resources:** background jobs are owned: start them deliberately,
  `wait` for them, and know that an unreaped job outlives the
  function's return. Temp paths come from `mktemp` and are removed on
  every exit path the script controls.
- **Security:** never `eval` a string containing data; never build a
  command line by concatenating unquoted expansions. Fish's lack of
  word-splitting is protection only while expansions stay unquoted
  *and* list-shaped on purpose. Prefer `command`/`builtin` when a
  function of the same name could shadow the tool you mean.
- **Processes:** every external command gets its inputs as separate
  arguments (fish lists make this natural), and its failure is
  checked; ignoring a child's status is lying about having run it.
- **Determinism:** glob results and `for` over a list are ordered;
  `string` operations on text are locale-sensitive — set `LC_ALL=C`
  for byte-order contracts. Do not let the user's interactive
  environment (cwd, umask, universal variables) change a script's
  result; state dependencies in the header.
- **Comments explain why**, not what. The header comment carries the
  public contract: arguments, bounds, exit statuses, environment the
  script reads on purpose.

## Output Contract

Fish you produce for the Owner must: run under `fish` non-interactively,
validate arguments and statuses at every boundary, bound loops/reads/
captures with named constants, keep state `set -l` unless a wider
scope is the documented point, never write universal variables from a
script, publish no partial result on failure, and pass
`fish --no-execute` plus `fish_indent --check` clean.

## Review Checklist

- [ ] Header contract present: arguments, bounds, exit statuses,
      deliberate environment reads.
- [ ] Every fallible command's `$status` (or `$pipestatus`) checked;
      failure exits nonzero with a stderr diagnostic.
- [ ] Loops, reads, glob walks, and captures bounded by named
      constants.
- [ ] Scope deliberate: locals by default, no `set -U` in scripts,
      exports only at the boundary.
- [ ] Existence vs emptiness tested with `set --query` / `count`,
      not by truthiness folklore.
- [ ] No `eval` of data; no command names or paths built from
      unvalidated expansions.
- [ ] Background jobs owned and waited; temp files removed.
- [ ] `fish --no-execute` and `fish_indent --check` both clean.
