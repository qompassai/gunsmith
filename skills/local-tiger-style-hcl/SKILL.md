---
name: local-tiger-style-hcl
description: >
  Write or review HCL configuration in the Owner's Tiger Style: safety-first HCL2
  standard with explicit contracts, validation blocks, bounded blast radius,
  and disciplined state ownership. Use when writing, regenerating, reviewing,
  or debugging HCL - especially OpenTofu/Terraform modules, Nomad job specs,
  and Packer templates. Toolchain pairing: nomad-lsp for LSP over
  Nomad-flavoured HCL (terraform-ls is Diver's server for the terraform
  filetype), terraform fmt / tofu fmt for canonical formatting (hclfmt for
  plain .hcl files), tflint catalogued as the Terraform linter; no DAP - a
  configuration language has no debugger. Covers typed variables with
  validation as the contract, count vs for_each discipline, sensitive and
  ephemeral value handling, provider and module version pinning with lock
  files, plan-before-apply as the gate, and half-adversarial test splits.
  Trigger keywords: HCL, Terraform, OpenTofu, tofu, variable validation,
  for_each, state, backend, sensitive, provider lock.
license: Apache-2.0
compatibility: >
  Requires OpenTofu (guide target: 1.13) or Terraform (1.15+) for fmt/validate gates; Diver's LSP pairing depends on the filetype (nomad-lsp for nomad, terraform-ls for terraform). Built for Neovim with the Owner's diver config (lsp/nomad_ls.lua, lsp/terraform_ls.lua; formatters/init.lua maps hcl to hclfmt and terraform to terraform_fmt/tofu_fmt; linters/tflint.lua); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: hcl
    lsp: nomad
    formatter: terraform-fmt
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style HCL

## Purpose

Apply the Owner's Tiger Style standard to HCL configuration. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_HCL.md](references/TIGER_STYLE_HCL.md);
this file is the operational core. When the two disagree, the full guide
wins. HCL's failures are not crashes — they are infrastructure that
exists when it should not, or does not when it should. The standard
treats every module as a contract whose failure mode is a real system.

## Workflow

1. Declare the consumer before writing a block: OpenTofu (target
   1.13), Terraform (1.15+), Nomad, or Packer. They share the syntax
   and differ in schema, functions, and lifecycle; the guide's spine is
   HCL2's, the block vocabulary is the consumer's.
2. Lay the module out in the conventional files: `terraform.tf`
   (settings/version pins), `variables.tf`, `locals.tf`, `main.tf`,
   `outputs.tf`, `versions`-adjacent lock file committed. One idea per
   file; a module is reviewable in one sitting.
3. Assert with `validation` blocks: every input variable is typed,
   described, and validated (range, shape, allowed set) so bad input
   fails at plan time with the author's message, not at apply time in
   a provider.
4. Bound the blast radius with named limits: instance counts, CIDR
   breadth, retry/timeout values, for_each key sets. A bound exceeded
   is a plan-time rejection.
5. Review against the checklist below, then gate: `fmt -check`,
   `validate`, plan reviewed as a diff, apply by a human or a pipeline
   the human configured. Plan output is part of the change.

## Operating Rules

- **Contracts first.** Every variable answers: type, permitted values,
  default (or deliberately none — a required input), sensitivity, and
  what breaks if it changes. Every output answers the same.
- **Types are mandatory.** `type = string` is the floor, not the
  ceiling: object types with named attributes for structured input.
  `any` in a variable type is an unreviewed contract.
- **`count` vs `for_each`:** `for_each` with stable string keys for
  anything with identity (instances, users, buckets); `count` only for
  a homogeneous, order-insensitive fleet — and its index-churn risk is
  stated in a comment. Keys of `for_each` maps are never computed from
  values unknown until apply.
- **Secrets are typed as such:** `sensitive = true` on variables and
  outputs that carry them, ephemeral/write-only mechanisms where the
  consumer supports them, never literals in `.tf` files, never in
  state if the consumer offers a way out — and where state must hold
  them, the backend is encrypted and access-controlled (§18).
- **Pin everything:** `required_version`, `required_providers` with
  version constraints, the lock file (`.terraform.lock.hcl`)
  committed, module sources pinned to a version or commit — never a
  floating branch.
- **Plan is the gate:** `apply` runs a reviewed plan file, not a
  re-plan. `-target` is an emergency tool, named as such when used.
  State is never edited by hand; `state mv`/`import`/`moved` blocks
  are the refactor mechanism, in reviewable code.
- **No provisioner escape hatches** where a provider resource exists;
  `local-exec` with string-interpolated shell is the HCL form of SQL
  injection — commands are argv-shaped templates with validated
  inputs, or they do not ship.
- **Conditionals stay shallow:** `locals` name intermediate values; a
  ternary inside a ternary inside a `dynamic` block is rewritten as
  named locals with validation, or as separate resources.
- **Determinism:** `for_each` keys sorted by construction (maps are
  keyed, sets of strings are sorted by the tool), no `timestamp()` or
  `uuid()` in values that persist to state unless the churn is the
  documented intent.

## Output Contract

HCL you produce for the Owner must: be `fmt`-clean under the consumer's
formatter, type and validate every variable, mark secrets sensitive,
pin tool/provider/module versions with a committed lock file, bound
every count and set size with a named limit, keep state operations in
reviewable blocks, and pass the review checklist.

## Review Checklist

- [ ] Consumer and version floor declared; `required_version` matches it.
- [ ] Every variable typed, described, validated; no `any` without a recorded reason.
- [ ] Defaults deliberate; required inputs are required on purpose.
- [ ] `for_each` keys stable and known at plan; `count` use justified in a comment.
- [ ] Secrets sensitive/ephemeral; no secret literals in source or examples.
- [ ] Providers and modules pinned; lock file committed and current.
- [ ] Counts, sizes, and CIDRs bounded by named limits with validation.
- [ ] `fmt -check` and `validate` green; plan reviewed before any apply.
- [ ] No provisioner/local-exec string interpolation of unvalidated values.
- [ ] Outputs described; sensitive outputs marked; state backend encrypted (§18).
