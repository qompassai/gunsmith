---
name: local-tiger-style-rego
description: >
  Write or review Rego policies in the Owner's Tiger Style: safety-first standard
  treating policies as pure, total decision functions with deny-by-default
  posture, bounded evaluation over untrusted input, and tests as part of the
  policy. Use when writing, regenerating, reviewing, or debugging Rego for
  Open Policy Agent (OPA), conftest, or admission control. Toolchain pairing:
  regal for LSP (Diver's LANG_TODO tracker names regal and rego; Regal ships
  the language server), opa fmt for formatting (Diver: formatters/opa_fmt),
  regal lint and opa check for linting (Diver also catalogues the
  conftest-based opa_checks Terraform-plan linter); no DAP is catalogued for
  Rego. Covers Rego v1 syntax (OPA 1.x), undefined versus false, partial rules
  and comprehensions, negation as failure, input/data contracts with JSON
  Schema, bundle discipline, and half-adversarial test splits. Trigger
  keywords: OPA, deny contains, undefined, partial rule, opa test, regal lint,
  bundle, admission control.
license: Apache-2.0
compatibility: >
  Requires OPA 1.x (1.21.2 on primo at census) for check, format, and test gates; Regal is catalogued in Diver but was not installed on primo at census, so its lint gate is recorded as unavailable there until installed. Built for Neovim with the Owner's diver config (formatters/opa_fmt; linters/regal, linters/opa_checks); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: rego
    lsp: regal
    formatter: opa
    dap: not-applicable
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Rego

## Purpose

Apply the Owner's Tiger Style standard to Rego policy code. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in
[references/TIGER_STYLE_REGO.md](references/TIGER_STYLE_REGO.md); this
file is the operational core. When the two disagree, the full guide wins.
A policy is a decision function other systems trust: its failure mode
must be **deny**, its evaluation must be **bounded**, and its meaning
must be legible to a reviewer who has never seen the input it will meet.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-rego/SKILL.md (~1677 est. tokens)
- references/TIGER_STYLE_REGO.md — 46331 bytes
- skill.yaml — 1258 bytes
