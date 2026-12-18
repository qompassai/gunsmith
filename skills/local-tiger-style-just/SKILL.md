---
name: local-tiger-style-just
description: >
  Write or review justfiles in the Owner's Tiger Style: safety-first standard for the just command runner with explicit contracts, guards, bounded work, and disciplined side effects. Use when writing, regenerating, reviewing, or debugging justfiles and just recipes. Toolchain pairing: just-lsp for LSP, just's own formatter (`just --fmt --unstable`, as Diver invokes it) for formatting; no DAP - a command runner has no debugger. Covers settings discipline (explicit shell, no ambient dotenv), parameters and variables as the input contract, guard assertions with failure messages, dependency and module structure, quoting and injection discipline, destructive-recipe confirmation, working-directory semantics, and half-adversarial test splits. Trigger keywords: just, justfile, recipe, just --fmt, just-lsp, set shell, mod, import, confirm, dry-run. See references/TIGER_STYLE_JUST.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires just (guide target: 1.58) and just-lsp for LSP support. Built for Neovim with the Owner's diver config (lsp/just_ls.lua; formatters/just_fmt.lua runs `just --fmt --unstable --justfile -` over stdin); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: just
    lsp: just
    formatter: just
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Just

## Purpose

Apply the Owner's Tiger Style standard to justfiles. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_JUST.md](references/TIGER_STYLE_JUST.md);
this file is the operational core. When the two disagree, the full guide
wins. A justfile is a project's command surface: every recipe is a small
public API that runs shell with the user's authority, so contracts,
guards, and quoting are the whole game.

## Workflow

1. Declare the floor up front: the minimum `just` version the file
   relies on (features are version-gated — modules stabilised in
   1.31, and newer attributes/settings arrive per release; the manual
   is the authority), the platforms it supports, and the shell it
   sets. just promises backward compatibility (no 2.0; breaking
   changes are opt-in per justfile), so a stated floor stays valid.
2. Lay the justfile out top-to-bottom: settings first, then exported
   and plain variables, then the default/listing recipe, public
   recipes grouped, private helpers last (marked `[private]`).
3. Guard every recipe that can do harm or take unbounded input: a
   first body line (or a dependency guard recipe) that checks its
   parameters and fails with a message naming the bound — a recipe has
   no type system, so the guard *is* the contract's enforcement.
4. Bound everything with named variables: counts, sizes, retry
   numbers, timeouts, parallelism. A recipe never loops over an
   unchecked external list (files from `find`, lines from a pipe)
   without a stated cap or a streamed design.
5. Review against the checklist below before calling the justfile done.

## Operating Rules

- **Contracts first.** Every recipe answers: its parameters and their
  permitted values, its working directory, what it reads, what it
  writes or destroys, its exit behaviour. Doc comments (`#` lines above
  the recipe — they become `--list` output and `[doc]` text) carry it.
- **Settings are explicit:** `set shell := [...]` names the shell and
  its flags (e.g. `["bash", "-euo", "pipefail", "-c"]`); `set
  dotenv-load` stays off unless the file says otherwise; `set export`
  is not enabled globally — variables are exported individually only
  when child processes genuinely need them.
- **Quoting is the injection boundary.** Recipe parameters and
  variables are interpolated into shell text; anything derived from
  outside (a parameter, an env value, a filename) is passed through
  `quote()` or used as a positional argument with `set
  positional-arguments` where the recipe is a script. Bare
  `{{param}}` into a command line with an unvalidated value is the
  just form of SQL injection.
- **Backticks are execution at evaluation time:** a variable assigned
  from `` `cmd` `` runs when the justfile is *evaluated* — including
  for `just --list`. Such variables are for cheap, side-effect-free
  probes (a version string), never for work; work lives in recipes.
- **Failures fail:** recipes check exit codes naturally (each line is
  its own invocation under the default model — know that, and use a
  shebang recipe or `set shell` with `-e` semantics where line-to-line
  state or atomic failure matters). `|| true` and `-`-prefixed lines
  are named exceptions with a comment, never decoration.
- **Destructive recipes are marked:** `[confirm]` (with a prompt that
  names the target), a parameter guard, and no default invocation
  path reaches them. `rm -rf` over a variable is guarded by a
  non-empty, under-project check.
- **Working directory is stated:** recipes run in the justfile's
  directory by default (not the invoker's) — recipes that depend on
  the invoker's location use `invocation_directory()` explicitly or
  `[no-cd]` deliberately, and the doc comment says which.
- **Names:** recipes and variables are `snake_case` (just also admits
  `-`; this guide fixes one dialect: `snake_case`), constants as
  `UPPER_SNAKE_CASE` variables at the top; groups via `[group('...')]`
  when `--list` output needs structure.
- **Determinism:** recipes produce the same effect from the same
  inputs; anything time- or random-shaped (`datetime()`, `uuid()`)
  is the documented point of the recipe or is removed. `--dump` and
  `--fmt` output is stable and gated.

## Output Contract

Justfiles you produce for the Owner must: state their version floor and
shell in settings, document every public recipe, guard parameters and
destructive actions, bound loops and fan-out with named variables,
quote every externally-derived interpolation, fail loudly on error,
be `just --fmt`-clean, and pass the review checklist.

## Review Checklist

- [ ] Version floor, platforms, and shell stated; settings block minimal and explicit.
- [ ] Default recipe is a listing/help or the project's documented entry point.
- [ ] Every public recipe has a doc comment carrying its contract.
- [ ] Parameters validated by a guard before any side effect.
- [ ] Destructive recipes carry `[confirm]` plus a target guard.
- [ ] No bare interpolation of external values; `quote()`/positional discipline (§18 of the guide).
- [ ] No backtick variables doing work at evaluation time.
- [ ] Working-directory assumptions written down per recipe that cares.
- [ ] `just --fmt --check`, `just --dump`, and `just --dry-run` over the safe recipes all green.
- [ ] Helpers `[private]`; groups used where the recipe count earns them.
