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
content_label: sfw
metadata:
    language: hcl
    lsp: nomad
    formatter: terraform-fmt
    dap: not-applicable
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-hcl/SKILL.md (~1671 est. tokens)
- references/TIGER_STYLE_HCL.md — 50504 bytes
- skill.yaml — 1261 bytes
