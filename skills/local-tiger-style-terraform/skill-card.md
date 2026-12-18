# skill-card: local-tiger-style-terraform

Write or review Terraform and OpenTofu configuration in the Owner's Tiger Style: safety-first infrastructure-as-code standard with explicit contracts, bounded blast radius, and deterministic plans. Use when writing, regenerating, reviewing, or debugging Terraform modules, root configurations, variables, or state workflows - especially reusable modules and multi-environment roots. Toolchain pairing: terraform-ls for LSP (diagnostics, hover, references), terraform fmt for formatting, tflint for linting; no DAP is catalogued - infrastructure has no step debugger, plans are the execution trace. Covers version pinning with lock files, variable validation and lifecycle preconditions as the assertion system, for_each over count, stable keys and explicit dependencies, state and secret boundaries, and half-adversarial test splits with terraform test. Trigger keywords: HCL, .tf, for_each, state, backend, required_providers, tftest, plan, drift. See references/TIGER_STYLE_TERRAFORM.md for the full guide.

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
    "skill_md_sha256": "e5741b2dac193276bcea8f371cb27180b316a75b8247e887159918b77051d778"
  },
  "files": [
    {
      "digest": "sha256:e5741b2dac193276bcea8f371cb27180b316a75b8247e887159918b77051d778",
      "size": 8473,
      "uri": "skill://local-tiger-style-terraform/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-terraform/flake.lock"
    },
    {
      "digest": "sha256:a24b471995b5ac9f8fd7ab153629c71c20a01fc5d360e3d700d904c1e9244af3",
      "size": 1176,
      "uri": "skill://local-tiger-style-terraform/flake.nix"
    },
    {
      "digest": "sha256:b26f1bea98c05bb673589c54c52b3b28161999ba10fbd79a5b98c7dbc1bd418a",
      "size": 10448,
      "uri": "skill://local-tiger-style-terraform/references/ENGINEERING_DETAIL.md"
    },
    {
      "digest": "sha256:7cc5e5d9f7ba1ac5b0e63edd109e804bd9fe2b577194d63694a17ba641f318f0",
      "size": 12346,
      "uri": "skill://local-tiger-style-terraform/references/OPERATIONS_DETAIL.md"
    },
    {
      "digest": "sha256:292a45597d05d6b9545a9f7e0d803c4d91dbb3e219a3e4d508eb8ecec9e5d3b0",
      "size": 5638,
      "uri": "skill://local-tiger-style-terraform/references/REFERENCE_MODULE.md"
    },
    {
      "digest": "sha256:d23a090d1d390a9e0a68accdefc6ccb0f3dba3001ab81f21dd8ad5163e333ffe",
      "size": 20073,
      "uri": "skill://local-tiger-style-terraform/references/TIGER_STYLE_TERRAFORM.md"
    },
    {
      "digest": "sha256:d935a7081b96dc3399a6bd7bb677620febffab66a8cb904b2a6fd1a394abad09",
      "size": 5532,
      "uri": "skill://local-tiger-style-terraform/references/TOOLCHAIN_LAYOUT_SOURCES.md"
    },
    {
      "digest": "sha256:e25b02fca5673fb05268cdaad6ef2b6478984114b70c75f9e1c53b33b4a11e7c",
      "size": 1234,
      "uri": "skill://local-tiger-style-terraform/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Terraform and OpenTofu configuration in the Owner's Tiger Style: safety-first infrastructure-as-code standard with explicit contracts, bounded blast radius, and deterministic plans. Use when writing, regenerating, reviewing, or debugging Terraform modules, root configurations, variables, or state workflows - especially reusable modules and multi-environment roots. Toolchain pairing: terraform-ls for LSP (diagnostics, hover, references), terraform fmt for formatting, tflint for linting; no DAP is catalogued - infrastructure has no step debugger, plans are the execution trace. Covers version pinning with lock files, variable validation and lifecycle preconditions as the assertion system, for_each over count, stable keys and explicit dependencies, state and secret boundaries, and half-adversarial test splits with terraform test. Trigger keywords: HCL, .tf, for_each, state, backend, required_providers, tftest, plan, drift. See references/TIGER_STYLE_TERRAFORM.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-terraform"
  },
  "uri": "skill://local-tiger-style-terraform/SKILL.md"
}
```
