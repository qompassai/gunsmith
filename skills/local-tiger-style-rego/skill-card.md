# skill-card: local-tiger-style-rego

Write or review Rego policies in the Owner's Tiger Style: safety-first standard treating policies as pure, total decision functions with deny-by-default posture, bounded evaluation over untrusted input, and tests as part of the policy. Use when writing, regenerating, reviewing, or debugging Rego for Open Policy Agent (OPA), conftest, or admission control. Toolchain pairing: regal for LSP (Diver's LANG_TODO tracker names regal and rego; Regal ships the language server), opa fmt for formatting (Diver: formatters/opa_fmt), regal lint and opa check for linting (Diver also catalogues the conftest-based opa_checks Terraform-plan linter); no DAP is catalogued for Rego. Covers Rego v1 syntax (OPA 1.x), undefined versus false, partial rules and comprehensions, negation as failure, input/data contracts with JSON Schema, bundle discipline, and half-adversarial test splits. Trigger keywords: OPA, deny contains, undefined, partial rule, opa test, regal lint, bundle, admission control.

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
    "skill_md_sha256": "f9f70ba55864ee18f374967e1c5203d85c5a1f9243e49e524610b7dff4d7c94d"
  },
  "files": [
    {
      "digest": "sha256:f9f70ba55864ee18f374967e1c5203d85c5a1f9243e49e524610b7dff4d7c94d",
      "size": 6729,
      "uri": "skill://local-tiger-style-rego/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-rego/flake.lock"
    },
    {
      "digest": "sha256:bb1baec1c6550b5233f3b99dae7e178e302492764995b49fab85728071e7e055",
      "size": 1070,
      "uri": "skill://local-tiger-style-rego/flake.nix"
    },
    {
      "digest": "sha256:2970da25f0fffe1dfb30adb648c6974f34554d8805f09353e56ce831c353ef51",
      "size": 19980,
      "uri": "skill://local-tiger-style-rego/references/TIGER_STYLE_REGO.md"
    },
    {
      "digest": "sha256:106e2e82d52e2bfa7dbd537e2de8f2e2939dd8dba1854002f388d4dc6af75b78",
      "size": 4477,
      "uri": "skill://local-tiger-style-rego/references/reference-module-and-layout.md"
    },
    {
      "digest": "sha256:35830375bcca1aead96cac68965ec5c1afe69a27f1f59f13735b16f53cf8f35b",
      "size": 7128,
      "uri": "skill://local-tiger-style-rego/references/toolchain-bundles-and-operations.md"
    },
    {
      "digest": "sha256:fb691cc69ede632103481cf4a960fbd88aa3581de0f3dba467460a543cb7f669",
      "size": 2034,
      "uri": "skill://local-tiger-style-rego/references/undefined-negation-and-with.md"
    },
    {
      "digest": "sha256:2d1f74a5e2bd7032b0f54a2749c03b9b8ddf5c0c8fc193506f68ecd2ee516442",
      "size": 1258,
      "uri": "skill://local-tiger-style-rego/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Rego policies in the Owner's Tiger Style: safety-first standard treating policies as pure, total decision functions with deny-by-default posture, bounded evaluation over untrusted input, and tests as part of the policy. Use when writing, regenerating, reviewing, or debugging Rego for Open Policy Agent (OPA), conftest, or admission control. Toolchain pairing: regal for LSP (Diver's LANG_TODO tracker names regal and rego; Regal ships the language server), opa fmt for formatting (Diver: formatters/opa_fmt), regal lint and opa check for linting (Diver also catalogues the conftest-based opa_checks Terraform-plan linter); no DAP is catalogued for Rego. Covers Rego v1 syntax (OPA 1.x), undefined versus false, partial rules and comprehensions, negation as failure, input/data contracts with JSON Schema, bundle discipline, and half-adversarial test splits. Trigger keywords: OPA, deny contains, undefined, partial rule, opa test, regal lint, bundle, admission control.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-rego"
  },
  "uri": "skill://local-tiger-style-rego/SKILL.md"
}
```
