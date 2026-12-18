# skill-card: local-tiger-style-cuda

Write or review CUDA C++ code in the Owner's Tiger Style: safety-first CUDA standard with explicit kernel-launch contracts, bounded work, and disciplined host/device ownership. Use when writing, regenerating, refactoring, reviewing, or debugging CUDA — especially training and inference kernels on primo (RTX 4070 Laptop 8 GB + RTX A6000 eGPU), rose serving support kernels, and local SFT tooling. Toolchain pairing: nvcc (CUDA 13.5, /opt/cuda on primo), compute-sanitizer (racecheck / memcheck / synccheck / initcheck), cuda-gdb as the DAP-class debugger, clangd + clang-format + clang-tidy on the host side per the C++ guide. Covers launch contracts (grid/block bounds, shared-memory budget, stream ownership), error checking after every launch, arch targets pinned per build (sm_86 + sm_89), determinism rules for atomic reductions, and half-adversarial kernel tests. Trigger keywords: CUDA, nvcc, kernel, __global__, __syncthreads, atomics, occupancy, compute-sanitizer, sm_86, sm_89.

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
    "skill_md_sha256": "9700e4b76cacce39026a4d5f77bb695c8338003dba98c3213798d6b95b5e9983"
  },
  "files": [
    {
      "digest": "sha256:9700e4b76cacce39026a4d5f77bb695c8338003dba98c3213798d6b95b5e9983",
      "size": 11877,
      "uri": "skill://local-tiger-style-cuda/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-cuda/flake.lock"
    },
    {
      "digest": "sha256:dd513c2cd5ad6b3ab163957713e37b2832e857b1dea095d87a12ef2e260e6538",
      "size": 1281,
      "uri": "skill://local-tiger-style-cuda/flake.nix"
    },
    {
      "digest": "sha256:50f2f5d7e6d4eeceae239a20700cdfd5920efeac2d496472b41769e2bbb44558",
      "size": 31687,
      "uri": "skill://local-tiger-style-cuda/references/TIGER_STYLE_CUDA.md"
    },
    {
      "digest": "sha256:f10f8a0ca7ea5d8273fe8d730cb008534ceac3aed69993be6d2cd3ded9e32213",
      "size": 719,
      "uri": "skill://local-tiger-style-cuda/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review CUDA C++ code in the Owner's Tiger Style: safety-first CUDA standard with explicit kernel-launch contracts, bounded work, and disciplined host/device ownership. Use when writing, regenerating, refactoring, reviewing, or debugging CUDA — especially training and inference kernels on primo (RTX 4070 Laptop 8 GB + RTX A6000 eGPU), rose serving support kernels, and local SFT tooling. Toolchain pairing: nvcc (CUDA 13.5, /opt/cuda on primo), compute-sanitizer (racecheck / memcheck / synccheck / initcheck), cuda-gdb as the DAP-class debugger, clangd + clang-format + clang-tidy on the host side per the C++ guide. Covers launch contracts (grid/block bounds, shared-memory budget, stream ownership), error checking after every launch, arch targets pinned per build (sm_86 + sm_89), determinism rules for atomic reductions, and half-adversarial kernel tests. Trigger keywords: CUDA, nvcc, kernel, __global__, __syncthreads, atomics, occupancy, compute-sanitizer, sm_86, sm_89.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-cuda"
  },
  "uri": "skill://local-tiger-style-cuda/SKILL.md"
}
```
