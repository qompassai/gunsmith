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
metadata:
    language: rego
    lsp: regal
    formatter: opa
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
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

## Workflow

1. Declare the dialect: Rego v1 as OPA 1.x parses it — `if` before rule
   bodies, `contains` for partial definitions, `every` for universal
   checks. No `import rego.v1` shims and no v0 syntax in new policies;
   a v0 policy being migrated is labelled at the package comment.
2. Lay the file out: package clause, imports (sorted, minimal), the
   `default` rule for the entry point, the entry-point rules, helper
   rules, then functions. Tests live in `<name>_test.rego` beside it.
3. Write the decision contract first: what `input` must look like
   (shape, required fields, maxima), what `data` the policy may read,
   and the exact output shape (`allow`, a `deny` set of messages, a
   partial object). State it in the package comment and, where the
   platform supports it, a `# METADATA` schema block.
4. Bound the evaluation: cap input size at the caller, keep rule bodies
   off unbounded scans of `data`, and name the iteration budget the
   policy is reviewed against.
5. Review against the checklist below, then run the gates: `opa check`,
   `opa fmt` as a check, `opa test`, and `regal lint` where installed.

## Operating Rules

- **Contracts first.** Every policy answers: what input is accepted,
  what data it reads, what it returns for well-formed input, what it
  returns for malformed input (deny, never allow), and the maximum work
  one evaluation may do.
- **Deny by default.** Entry points carry an explicit `default` rule
  (`default allow := false`). Absence of a matching rule is undefined,
  and undefined must resolve to refusal at the entry point — a policy
  that "allows by not denying" is inverted.
- **Undefined is not false.** A rule whose body never succeeds is
  undefined, not `false`. Write conditions that distinguish "checked
  and failed" from "never checked"; test both (§31 of the guide).
- **Negation is failure, not falsity.** `not rule` succeeds when `rule`
  is undefined. Safety properties use `not` only over rules that are
  total over the contract's input, or the contract narrows the input
  first.
- **Names:** packages lower snake dotted by owner and domain
  (`qompass.deploy`), rules and functions `snake_case`, test rules
  prefixed `test_`. Constants are rules with literal bodies, named for
  the bound they carry (`max_replicas`).
- **Rules over cleverness:** prefer several small partial rules
  (`deny contains msg if …`) over one giant body; each denial reason is
  independently testable. Comprehensions stay shallow and bounded.
- **Determinism:** rule results are sets and objects; anywhere a caller
  consumes an ordered list, the policy or the caller sorts explicitly.
  Policies never read clocks, randomness, or the network — `http.send`
  and `time.now_ns` make a decision unrepeatable and are banned in
  decision paths (§17, §18 of the guide).
- **Formatting:** `opa fmt` is the only formatter; its output is the
  definition of formatted (tabs, its own spacing). Run it as a check
  (`opa fmt -d` / `--fail`), never hand-tuned against it.
- **Security:** input documents are untrusted — validate shape before
  logic, keep secrets out of `data` committed to repos, and treat a
  policy bundle as code: signed or pinned where the platform supports
  it, reviewed where it does not.
- **Comments explain why**: the threat or invariant a rule encodes, the
  bound it enforces, and the incident that taught it — not a restatement
  of the rule in English.

## Output Contract

Rego you produce for the Owner must: parse as Rego v1 under OPA 1.x, carry an
explicit default-deny entry point, validate input shape before logic,
keep evaluation bounded over declared maxima, ship with `test_` rules
covering allow, each deny reason, and malformed input, be `opa fmt`
clean, pass `opa check` and `opa test`, and pass the review checklist.

## Review Checklist

- [ ] Package comment states the input/data/output contract and bounds.
- [ ] Entry point has `default … := false` (or a documented deny value).
- [ ] Malformed input resolves to deny; tests prove it.
- [ ] Every `deny` reason is produced by exactly one small rule.
- [ ] No clock, random, or network built-ins in decision paths.
- [ ] Iteration is over bounded collections; no unbounded `data` scans.
- [ ] `not` is used only over total rules or narrowed input.
- [ ] Tests cover allow, each deny reason, boundary counts, bad shapes.
- [ ] `opa check` clean; `opa fmt` check clean; `opa test` green;
      `regal lint` green where installed.
