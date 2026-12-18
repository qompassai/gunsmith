---
name: local-tiger-style-starlark
description: >
  Write or review Starlark (.bzl, BUILD, WORKSPACE, MODULE.bazel) in the Owner's
  Tiger Style: safety-first standard for a deterministic, hermetic
  configuration language - explicit load graphs, bounded evaluation, and
  fail-fast contracts. Use when writing, regenerating, refactoring, reviewing,
  or debugging Starlark - especially Bazel build logic, macros, and rules.
  Toolchain pairing: bzl and starlark language servers (both catalogued in
  Diver) for LSP, buildifier for formatting and linting; no DAP applies -
  Starlark is an evaluation language, not a debuggable process. Covers
  spec-vs-Bazel dialect discipline (32-bit ints, no floats, no recursion),
  frozen globals and load-time mutation rules, fail() as the only error
  channel, depset/provider layering as Bazel API (not language), deterministic
  evaluation, and half-adversarial tests (buildifier lint-clean plus
  starlark-rust eval smoke with negative cases). Trigger keywords: buildifier,
  bazel, depset, fail(), load(), frozen, MODULE.bazel, .bzl macro, hermetic.
license: Apache-2.0
compatibility: >
  Requires buildifier for formatting and linting and, for evaluation smoke tests, a Starlark implementation (house: buildifier 10.1.0 and starlark-rust 0.13.0 on primo; bazelisk 1.29.0 fetches Bazel where a full build is the gate). Built for Neovim with the Owner's diver config (lsp/bzl_ls and lsp/starlark_ls); usable by any coding agent that can read the guide and invoke the tools.
metadata:
    language: starlark
    lsp: bzl,starlark
    formatter: buildifier
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Starlark

## Purpose

Apply the Owner's Tiger Style standard to Starlark. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_STARLARK.md](references/TIGER_STYLE_STARLARK.md);
this file is the operational core. When the two disagree, the full guide
wins. Starlark is a configuration language whose entire value proposition
is *deterministic, hermetic evaluation*: the same inputs produce the same
build graph, everywhere, forever. Every rule below protects that property.

## Workflow

1. Name the dialect before writing: the Starlark spec (arbitrary-precision
   ints, floats exist) or Bazel's dialect (32-bit ints, no floats, no
   sets) — and which files (BUILD vs .bzl) the code targets, because
   Bazel restricts BUILD files further. Write to the stricter reading
   when code must run in both.
2. Lay the file out: module docstring, `load()`s (top of file, always),
   constants, private helpers (`_name`), public functions and macros,
   rule definitions last. Alphabetical within groups where dependency
   order allows.
3. State the contract in docstrings with `Args:`/`Returns:` sections —
   buildifier's docstring lints require them, and they are the only
   interface documentation a macro's callers get.
4. Validate inputs at the boundary and `fail()` with a prefixed message
   on violation. There are no exceptions to catch; failure is total
   and immediate, which is a feature — design for it.
5. Gate: buildifier format-check, buildifier lint (`-warnings all`
   clean), and an evaluation smoke test (starlark-rust or a real
   Bazel run) including the negative cases, before the change is done.

## Operating Rules

- **Contracts first.** Every public function answers: argument types
  and bounds, return shape, failure modes. BUILD-file callers cannot
  inspect types; the docstring is the type system.
- **Dialect discipline.** No recursion (forbidden outright), no
  `while`, no floating point, no sets in Bazel-dialect code; ints are
  32-bit signed there — a computation that can overflow wraps nothing:
  it errors, so bound accumulations before they can (§5 of the guide).
- **Frozen means frozen.** Module globals are immutable once loading
  finishes; never write logic that mutates another module's value, a
  loaded list/dict, or a parameter a caller passed. Copy, then modify.
- **`fail()` is the error channel.** Messages are prefixed with the
  helper's name and state the violated bound and the actual value.
  Never return sentinel "error values" (-1, None, empty) from a
  function whose contract can be violated — fail, don't encode.
- **Determinism is non-negotiable.** Dict iteration order is fixed by
  insertion — rely on it, don't fight it; when output feeds a build
  action, sort explicitly at the boundary. No dependence on
  evaluation environment: no time, no randomness, no host lookups —
  the language offers none, and reaching around it (via host-specific
  builtins) is a finding.
- **Names:** functions, macros, variables, and constants in
  `snake_case` (constants `UPPER_SNAKE` for module-level limits, per
  house style); private helpers `_prefixed`; file names `snake_case`.
  Units and kinds in names: `timeout_seconds`, `srcs_list`.
- **Formatting and lint:** buildifier is the one formatter and the
  linter (Diver runs it with `-lint warn -warnings all` and a `-type`
  derived from the file name: build, workspace, bzl, module). Zero
  warnings is the bar; a suppressed warning is documented or fixed.
- **Load graph hygiene.** `load()` only at top level, only string
  literals, symbols imported are used (buildifier flags the rest).
  A .bzl that loads a .bzl that loads the first is a cycle the build
  will reject — keep the graph a shallow DAG by design, not by luck.
- **Macros vs rules.** A macro generates targets at loading time; a
  rule executes at analysis. Put validation in the macro or rule that
  fails *earliest* with the clearest message, and never hide target
  creation inside a function that reads like a pure helper — name it
  as a macro (`_macro` conventions per project) so the side effect is
  visible at the call site.
- **depset discipline.** depsets are the Bazel API's ordered-set
  structure, not a list: never iterate one to compute a length or an
  index, never convert to a list except at action-argument
  boundaries, and always name the order (`postorder` default) when
  constructing one whose traversal order matters.

## Output Contract

Starlark you produce for the Owner must: state its dialect, validate inputs
and `fail()` with prefixed bounded messages on violation, respect
freezing (copy before mutating), keep the load graph acyclic and
top-level, be buildifier format-clean and lint-clean under
`-warnings all`, and pass an evaluation smoke test including negative
cases — or, in BUILD files, a `bazel query`/build of the affected
targets where Bazel is the gate.

## Review Checklist

- [ ] Dialect named; no spec-only features (floats, bignum math) in Bazel code.
- [ ] No recursion, no `while`, no mutation of frozen or caller-owned values.
- [ ] Every public function bounded: sizes checked, totals capped where ints accumulate.
- [ ] `fail()` messages prefixed, stating the bound and the actual value.
- [ ] Docstrings carry Args/Returns; module docstring present.
- [ ] `load()`s top-level, used, and acyclic.
- [ ] depsets never iterated for logic; `to_list()` only at action boundaries.
- [ ] buildifier format-check and `-warnings all` lint both clean.
- [ ] Eval smoke run: valid cases pass, contract violations fail with the intended message.
