# skill-card: local-tiger-style-triton

Write or review Triton kernels in the Owner's Tiger Style: safety-first Triton standard with explicit kernel contracts, bounded autotuning, and a PyTorch reference as the spec. Use when writing, regenerating, refactoring, reviewing, or debugging Triton (@triton.jit) kernels — especially local AI work on primo (RTX 4070 Laptop 8 GB + RTX A6000 eGPU): rose serving support kernels and SFT/training utilities. Toolchain pairing: host Python follows the Python guide; there is no dedicated LSP or DAP for the Triton DSL itself. Covers constexpr block-size contracts, pointer-dtype and masking discipline, named grid bounds, frozen production configs (autotune-at-import in a serving path is a defect), tl.dot precision flags stated per kernel, float-atomic determinism fences, and half-adversarial shape/dtype tests. Trigger keywords: Triton, @triton.jit, tl.dot, tl.atomic_add, autotune, constexpr, BLOCK, num_warps, fused kernel.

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
    "skill_md_sha256": "9eaec4a04198160fd87bd040475d66525ec5c824815b4ea18c542e560a074d03"
  },
  "files": [
    {
      "digest": "sha256:9eaec4a04198160fd87bd040475d66525ec5c824815b4ea18c542e560a074d03",
      "size": 12768,
      "uri": "skill://local-tiger-style-triton/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-triton/flake.lock"
    },
    {
      "digest": "sha256:b4bdd0b24a48880640441f9fce57dd069c6ed1c3cbf5d8e3af77e23e8c113b08",
      "size": 1200,
      "uri": "skill://local-tiger-style-triton/flake.nix"
    },
    {
      "digest": "sha256:67fb527da7daa92c4abdac2e30ff0782e1feb5c18b6a8cbd27d130dbf62c9156",
      "size": 39192,
      "uri": "skill://local-tiger-style-triton/references/TIGER_STYLE_TRITON.md"
    },
    {
      "digest": "sha256:51aba59b310304a752c4e04cd92dff3e9f0439b2df6c36df729ab270d2d86a99",
      "size": 1390,
      "uri": "skill://local-tiger-style-triton/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Triton kernels in the Owner's Tiger Style: safety-first Triton standard with explicit kernel contracts, bounded autotuning, and a PyTorch reference as the spec. Use when writing, regenerating, refactoring, reviewing, or debugging Triton (@triton.jit) kernels — especially local AI work on primo (RTX 4070 Laptop 8 GB + RTX A6000 eGPU): rose serving support kernels and SFT/training utilities. Toolchain pairing: host Python follows the Python guide; there is no dedicated LSP or DAP for the Triton DSL itself. Covers constexpr block-size contracts, pointer-dtype and masking discipline, named grid bounds, frozen production configs (autotune-at-import in a serving path is a defect), tl.dot precision flags stated per kernel, float-atomic determinism fences, and half-adversarial shape/dtype tests. Trigger keywords: Triton, @triton.jit, tl.dot, tl.atomic_add, autotune, constexpr, BLOCK, num_warps, fused kernel.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-triton"
  },
  "uri": "skill://local-tiger-style-triton/SKILL.md"
}
```
