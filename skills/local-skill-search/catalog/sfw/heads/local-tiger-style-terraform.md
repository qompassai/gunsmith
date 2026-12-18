---
name: local-tiger-style-terraform
description: >
  Write or review Terraform and OpenTofu configuration in the Owner's Tiger Style: safety-first infrastructure-as-code standard with explicit contracts, bounded blast radius, and deterministic plans. Use when writing, regenerating, reviewing, or debugging Terraform modules, root configurations, variables, or state workflows - especially reusable modules and multi-environment roots. Toolchain pairing: terraform-ls for LSP (diagnostics, hover, references), terraform fmt for formatting, tflint for linting; no DAP is catalogued - infrastructure has no step debugger, plans are the execution trace. Covers version pinning with lock files, variable validation and lifecycle preconditions as the assertion system, for_each over count, stable keys and explicit dependencies, state and secret boundaries, and half-adversarial test splits with terraform test. Trigger keywords: HCL, .tf, for_each, state, backend, required_providers, tftest, plan, drift. See references/TIGER_STYLE_TERRAFORM.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires Terraform 1.15+ (verified against Terraform 1.15.9 and OpenTofu 1.13.1 on the reference machine) with terraform fmt and tflint 0.64+. terraform-ls is catalogued in the Owner's diver config (lsp/terraform_ls.lua) but its binary was not installed on the reference machine at verification time (2026-10-17), so LSP support is declared, not assumed present. Built for Neovim with the Owner's diver config (lsp/terraform_ls, formatters/terraform_fmt, linters/tflint); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: terraform
    lsp: terraform-ls
    formatter: terraform-fmt
    dap: not-configured
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-terraform/SKILL.md (~2116 est. tokens)
- references/TIGER_STYLE_TERRAFORM.md — 52679 bytes
- skill.yaml — 1234 bytes
