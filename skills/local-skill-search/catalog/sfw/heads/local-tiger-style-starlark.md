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
content_label: sfw
metadata:
    language: starlark
    lsp: bzl,starlark
    formatter: buildifier
    dap: not-applicable
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-starlark/SKILL.md (~1841 est. tokens)
- references/TIGER_STYLE_STARLARK.md — 42061 bytes
- skill.yaml — 1392 bytes
