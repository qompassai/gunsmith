---
name: local-tiger-style-terraform
description: >
  Write or review Terraform and OpenTofu configuration in the Owner's Tiger Style: safety-first infrastructure-as-code standard with explicit contracts, bounded blast radius, and deterministic plans. Use when writing, regenerating, reviewing, or debugging Terraform modules, root configurations, variables, or state workflows - especially reusable modules and multi-environment roots. Toolchain pairing: terraform-ls for LSP (diagnostics, hover, references), terraform fmt for formatting, tflint for linting; no DAP is catalogued - infrastructure has no step debugger, plans are the execution trace. Covers version pinning with lock files, variable validation and lifecycle preconditions as the assertion system, for_each over count, stable keys and explicit dependencies, state and secret boundaries, and half-adversarial test splits with terraform test. Trigger keywords: HCL, .tf, for_each, state, backend, required_providers, tftest, plan, drift. See references/TIGER_STYLE_TERRAFORM.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Terraform 1.15+ (verified against Terraform 1.15.9 and OpenTofu 1.13.1 on the reference machine) with terraform fmt and tflint 0.64+. terraform-ls is catalogued in the Owner's diver config (lsp/terraform_ls.lua) but its binary was not installed on the reference machine at verification time (2026-10-17), so LSP support is declared, not assumed present. Built for Neovim with the Owner's diver config (lsp/terraform_ls, formatters/terraform_fmt, linters/tflint); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: terraform
    lsp: terraform-ls
    formatter: terraform-fmt
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Terraform

## Purpose

Apply the Owner's Tiger Style standard to Terraform and OpenTofu configuration.
Priority order, always: **Safety > Performance > Developer Experience.**
The full guide lives in
[references/TIGER_STYLE_TERRAFORM.md](references/TIGER_STYLE_TERRAFORM.md);
this file is the operational core. When the two disagree, the full guide
wins. Terraform declares desired state for real infrastructure, so the
language rules are adapted to plans, state, and blast radius rather than
copied from a general-purpose language template.

## Workflow

1. Declare the lane before editing: reusable module, environment root, or
   one-off experiment. Modules are libraries with a public interface;
   roots are programs that call them. State the Terraform/OpenTofu floor
   (`required_version`) and provider set the configuration targets.
2. Lay out the module: `versions.tf` (version contract), `variables.tf`
   (inputs), `main.tf` (resources and locals), `outputs.tf` (interface),
   `README.md` (generated interface docs). Roots add `backend.tf` and
   one `terraform.tfvars` per environment, never committed secrets.
3. Assert with the language's assertion systems: variable `validation`
   blocks at the boundary, `check` blocks for warning-grade cross-variable invariants,
   lifecycle `precondition`/`postcondition` on resources that consume
   validated values. A configuration that cannot fail `terraform validate`
   and `terraform plan` on bad input has comments, not contracts.
4. Bound the blast radius with named limits: instance counts, CIDR sizes,
   retention days, name lengths. Every `for_each` iterates a finite,
   input-validated collection with stable string keys.
5. Review against the checklist below before calling the change done.
   The plan is the deliverable: read it like a diff to production.

## Operating Rules

- **Contracts first.** Every module answers: which inputs exist, what
  each may be, which resources it may create or destroy, what the
  outputs promise, and what a bad input does (fail at validation, fail
  at plan, or silently mis-provision — the third is forbidden).
- **Version pinning is part of the contract.** `required_version` with an
  explicit lower bound and tested upper bound; every provider pinned in
  `required_providers` with source and a version constraint; the
  dependency lock file (`.terraform.lock.hcl`) is committed and reviewed.
  Never float on `>=` alone for providers.
- **Validation is the assertion system.** Every variable carries a
  `description` and an explicit `type`; constrained inputs (ranges,
  patterns, membership) carry `validation` blocks with an actionable
  `error_message`. `nullable = false` where the module has no meaningful
  behaviour for null; defaults are real values, never sentinels.
- **Iterate with `for_each`, not `count`,** for anything with identity:
  keys are stable identifiers from the input, so inserting an element
  never renumbers the rest. `count` is reserved for zero-or-one toggles
  over a boolean. Sort map keys where output order is observable.
- **Dependencies are explicit.** Prefer references over string names so
  the graph is inferred; use `depends_on` only where a real ordering
  exists that references cannot express, and comment why. No hidden
  ordering through naming or file order — Terraform ignores both.
- **State is a trust boundary.** Remote backend with locking and
  encryption; state files are never edited by hand, never committed,
  and never read with `local_file` tricks into other roots. Outputs
  that cross roots go through the backend's remote-state data source
  with an explicit, minimal interface.
- **Secrets never enter configuration or state in cleartext where the
  platform offers an alternative:** pass them via environment variables
  or a secret store data source, mark variables and outputs
  `sensitive = true`, and remember `sensitive` hides display, not
  storage — plan files are secret-bearing artifacts with the same
  handling as state.
- **Names carry the contract.** Resources are named for the thing, not
  the type (`aws_s3_bucket.archive`, never `aws_s3_bucket.bucket1`);
  the `name` argument follows the platform's charset with a length
  budget checked in validation. Tags/labels are computed in one `locals`
  block and merged, never re-typed per resource.
- **Determinism:** a plan with unchanged inputs is byte-stable in its
  resource set; no `timestamp()`, `uuid()`, or external data source in
  values that feed resource arguments unless the churn is the point and
  is documented. Pin AMI/image lookups to explicit IDs in reviewed
  variables, not `most_recent` queries, in the storage lane.
- **Formatting:** `terraform fmt` is the only formatter — two-space
  indent, aligned consecutive `=` signs, one blank line between blocks.
  Run it in check mode in every gate (`terraform fmt -check -diff`).
- **Tests are half adversarial.** `terraform test` (`.tftest.hcl`) runs
  cover every validation rule twice: once accepting the boundary value,
  once expecting failure just past it (`expect_failures`). Mock providers
  (`mock_provider`, Terraform 1.7+) keep apply-level tests offline.
- **Comments explain why**: a `moved` block cites the refactor, a
  `lifecycle` exception cites the platform behaviour that forces it, a
  `depends_on` cites the ordering the graph cannot see.

## Output Contract

Terraform you produce for the Owner must: declare `required_version` and
pinned `required_providers` with a committed lock file, type and
describe every variable, validate every constrained input with a
failing `validation` block, iterate identity-bearing collections with
`for_each` over stable keys, keep secrets out of committed files and
treat plans as secret-bearing, pass `terraform fmt -check`,
`terraform validate`, and `tflint` clean, and pass the review
checklist.

## Review Checklist

- [ ] Lane declared; module interface (variables/outputs) is the whole surface.
- [ ] `required_version` and provider versions pinned; lock file committed.
- [ ] Every variable typed, described, and validated where constrained.
- [ ] `for_each` with stable keys for identity; `count` only as a toggle.
- [ ] Bounds named (counts, sizes, retention) and enforced in validation.
- [ ] No secrets in `.tf`/`.tfvars`; sensitive flags set; plan handling stated.
- [ ] Backend remote with locking; state never hand-edited or committed.
- [ ] Dependencies inferred from references; `depends_on` rare and justified.
- [ ] `terraform fmt -check`, `validate`, `tflint`, and adversarial
      `terraform test` runs all pass.
