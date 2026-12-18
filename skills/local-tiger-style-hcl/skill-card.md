# skill-card: local-tiger-style-hcl

Write or review HCL configuration in the Owner's Tiger Style: safety-first HCL2 standard with explicit contracts, validation blocks, bounded blast radius, and disciplined state ownership. Use when writing, regenerating, reviewing, or debugging HCL - especially OpenTofu/Terraform modules, Nomad job specs, and Packer templates. Toolchain pairing: nomad-lsp for LSP over Nomad-flavoured HCL (terraform-ls is Diver's server for the terraform filetype), terraform fmt / tofu fmt for canonical formatting (hclfmt for plain .hcl files), tflint catalogued as the Terraform linter; no DAP - a configuration language has no debugger. Covers typed variables with validation as the contract, count vs for_each discipline, sensitive and ephemeral value handling, provider and module version pinning with lock files, plan-before-apply as the gate, and half-adversarial test splits. Trigger keywords: HCL, Terraform, OpenTofu, tofu, variable validation, for_each, state, backend, sensitive, provider lock.

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "2773bf50e3d3c6c1558a5982b82b256bf75372e897ee4dab795493ed86ad65ea"
  },
  "files": [
    {
      "digest": "sha256:2773bf50e3d3c6c1558a5982b82b256bf75372e897ee4dab795493ed86ad65ea",
      "size": 6701,
      "uri": "skill://local-tiger-style-hcl/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-hcl/flake.lock"
    },
    {
      "digest": "sha256:3a9ff83f390772f116f509b239a27092e6985320ebc2411b4de9b8b28bcf363a",
      "size": 1420,
      "uri": "skill://local-tiger-style-hcl/flake.nix"
    },
    {
      "digest": "sha256:93ca1dcfa9847d15a8c5701204f0b18ffe913a55d7e29dfdb854304365c181c2",
      "size": 20072,
      "uri": "skill://local-tiger-style-hcl/references/TIGER_STYLE_HCL.md"
    },
    {
      "digest": "sha256:0a617916a897ef5460cab3351229e6de8b7925ac6a8fda616bb45074782428d4",
      "size": 4532,
      "uri": "skill://local-tiger-style-hcl/references/reference-module.md"
    },
    {
      "digest": "sha256:c11a3430fcbfd382d34fab210cb2b6eae924d2e686cecbed2e3e6c5750106733",
      "size": 9351,
      "uri": "skill://local-tiger-style-hcl/references/state-and-operations.md"
    },
    {
      "digest": "sha256:4de8cd5829f618967aa83188874d705ee4fb46d3407e11cc8f54ae0d4aea140d",
      "size": 6247,
      "uri": "skill://local-tiger-style-hcl/references/toolchain-and-sources.md"
    },
    {
      "digest": "sha256:45aa1d337ded5629feba2c77a55172320a31ce3d9530d33050521fa4736a6e8a",
      "size": 1261,
      "uri": "skill://local-tiger-style-hcl/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review HCL configuration in the Owner's Tiger Style: safety-first HCL2 standard with explicit contracts, validation blocks, bounded blast radius, and disciplined state ownership. Use when writing, regenerating, reviewing, or debugging HCL - especially OpenTofu/Terraform modules, Nomad job specs, and Packer templates. Toolchain pairing: nomad-lsp for LSP over Nomad-flavoured HCL (terraform-ls is Diver's server for the terraform filetype), terraform fmt / tofu fmt for canonical formatting (hclfmt for plain .hcl files), tflint catalogued as the Terraform linter; no DAP - a configuration language has no debugger. Covers typed variables with validation as the contract, count vs for_each discipline, sensitive and ephemeral value handling, provider and module version pinning with lock files, plan-before-apply as the gate, and half-adversarial test splits. Trigger keywords: HCL, Terraform, OpenTofu, tofu, variable validation, for_each, state, backend, sensitive, provider lock.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-hcl"
  },
  "uri": "skill://local-tiger-style-hcl/SKILL.md"
}
```
