---
name: local-tiger-style-vim
description: >
  Write or review Vim script in the Owner's Tiger Style: safety-first standard for Vim 9 and legacy dialects with explicit contracts, bounded work, and disciplined side effects. Use when writing, regenerating, refactoring, reviewing, or debugging Vim script - plugins, autoload libraries, commands, mappings, or editor automation - for Vim itself or for files that must also load in Neovim. Toolchain pairing: vim-language-server for LSP (diagnostics, completion), vint for linting; no formatter is catalogued for Vim script in Diver - the editor's own indent files and this guide's layout rules are the format. No DAP is catalogued for Vim script. Covers the Vim9-vs-legacy dialect decision (Neovim does not run Vim9), function! abort discipline, scope prefixes, ==# and is comparison discipline, autoload contracts, and half-adversarial test splits. Trigger keywords: Vim script, Vim9, vim9script, autoload, plugin, function!, abort, vint, .vim. See references/TIGER_STYLE_VIM.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Vim 9.2 for the Vim9 dialect (verified: Vim 9.2, patches 1-1178, and vint 0.3.21 on the reference machine, 2026-10-17) and vim-language-server for LSP support where installed. Neovim (0.13 on the reference machine) loads the legacy dialect only. Built for Neovim with the Owner's diver config (lsp/vim_ls, linters/vint with --enable-neovim); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: vim
    lsp: vim-language-server
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Vim

## Purpose

Apply the Owner's Tiger Style standard to Vim script. Priority order,
always: **Safety > Performance > Developer Experience.** The full
guide lives in
[references/TIGER_STYLE_VIM.md](references/TIGER_STYLE_VIM.md); this
file is the operational core. When the two disagree, the full guide
wins. Vim script configures and extends the editor its user is
sitting in, so a script's failure is never remote: contracts and
bounds are what stand between a helper and a broken editing session.

## Workflow

1. Declare the target before writing: **Vim 9 only** (Vim9 dialect is
   available and preferred), **Neovim also** (legacy dialect —
   Neovim does not implement Vim9), or **legacy maintenance** (match
   the file's existing dialect; never mix dialects in one file). The
   declaration is the first line's job: `vim9script` or the absence
   that means legacy.
2. Lay the file out by Vim's own loading contract: guard and
   `cpoptions` save at the top for `plugin/` files, `scriptencoding`
   where non-ASCII appears, definitions in dependency order, commands
   and mappings at the bottom, state restore at the end.
3. Assert with the mechanisms the dialect has: `abort` on every
   function that can meet an error, explicit argument validation at
   command boundaries, and `assert_*` functions in the test files —
   never in shipped code paths.
4. Bound everything with named script-local constants: lines scanned,
   items collected, `system()` output, recursion through mappings or
   autocmds. An editor is an unbounded environment; the script brings
   its own limits.
5. Review against the checklist below before calling the file done.
   The gate is a headless load (`vim -Nu NONE -es`) plus `vint`, on
   the real file, not a reading of it.

## Operating Rules

- **Contracts first.** Every function answers: argument types it
  accepts (Vim coerces silently — decide where coercion is allowed),
  what it returns on degenerate input, which buffers/windows/options
  it touches, and what an error leaves behind.
- **Dialect discipline.** Vim9 for Vim-only targets: typed `def`
  functions, `var`/`final`, block scoping, real lists/dicts. Legacy
  for anything Neovim must load, written to the legacy rules below —
  the two dialects never share a file.
- **`function!` plus `abort`, always** (legacy): redefinable on
  reload, and the first error stops the function instead of
  continuing on a half-true state. A function that must continue
  after errors says so and handles them one by one with `try/catch`
  on named exception patterns.
- **Scope prefixes are the type system you have** (legacy): `l:`,
  `a:`, `s:`, `g:` written explicitly everywhere — an unprefixed name
  inside a function is a bug that happens to work until it doesn't.
  Script-local (`s:`) by default; global only as the plugin's
  documented interface.
- **Comparisons are exact.** `==#`/`!=#` for case-sensitive strings,
  `==?` only when case-insensitivity is the point, `is`/`isnot` for
  identity of lists/dicts and for type-sensitive checks. Bare `==`
  obeys the user's `'ignorecase'` and coerces strings to numbers —
  both are forbidden surprises.
- **Autoload is the library mechanism:** a function `foo#bar#baz()`
  lives in `autoload/foo/bar.vim`, and the file defines nothing else
  before its first function that would force early loading. `plugin/`
  files stay thin: guards, defaults, commands, mappings.
- **Side effects are named and fenced.** A function that changes
  options, jumps windows, or writes files says so in its name or its
  header comment; pure computation lives in autoload and is testable
  headlessly (§28 of the guide).
- **Options are the caller's.** Save and restore every option a
  function must change (`&l:` local forms preferred); `set` in a
  helper is a mutation of the user's editor. The `cpoptions`
  save/restore idiom wraps every `plugin/` file that uses line
  continuations.
- **External commands** go through `system()`/`systemlist()` with a
  List argument (no shell), or `job_start` with explicit argv; output
  is bounded before it is trusted, `v:shell_error` is checked, and
  `shellescape()` guards the rare string form.
- **Names:** functions `PascalCase` after their autoload prefix
  (`qompass#lint#Run`), commands defined with `-nargs` and
  `-complete` stated, user commands in `plugin/` named for the
  plugin's namespace. Script-local constants are `s:UPPER_SNAKE`
  carrying units (`s:max_lines_scanned`).
- **Comments explain why** — the Vim quirk, the version floor, the
  user's option being defended — never what the next line plainly does.

## Output Contract

Vim script you produce for the Owner must: declare its dialect and target
on the first lines, load cleanly under `vim -Nu NONE -n -es` (and
under Neovim for legacy targets), carry `abort` and explicit scopes
in every legacy function, compare with `==#`/`is` discipline, bound
every scan and external call with a named constant, restore every
option it touches, pass `vint` clean, and pass the review checklist.

## Review Checklist

- [ ] Dialect and target declared; file never mixes dialects.
- [ ] Guards (`g:loaded_*`, `v:version`/feature checks) match the target floor.
- [ ] Every legacy function has `!` and `abort`; scopes explicit throughout.
- [ ] No bare `==` on strings; `is` used where identity is meant.
- [ ] Autoload path matches function prefix; `plugin/` files stay thin.
- [ ] Options saved/restored; `cpoptions` idiom intact; no stray global state.
- [ ] `system()` calls List-form, bounded, `v:shell_error` checked.
- [ ] Headless load gate and `vint` both green; tests use `assert_*` (§28).
