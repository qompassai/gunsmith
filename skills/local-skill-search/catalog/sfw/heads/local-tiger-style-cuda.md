---
name: local-tiger-style-cuda
description: >
  Write or review CUDA C++ code in the Owner's Tiger Style: safety-first CUDA
  standard with explicit kernel-launch contracts, bounded work, and
  disciplined host/device ownership. Use when writing, regenerating,
  refactoring, reviewing, or debugging CUDA — especially training and
  inference kernels on primo (RTX 4070 Laptop 8 GB + RTX A6000 eGPU), rose
  serving support kernels, and local SFT tooling. Toolchain pairing: nvcc
  (CUDA 13.5, /opt/cuda on primo), compute-sanitizer (racecheck / memcheck /
  synccheck / initcheck), cuda-gdb as the DAP-class debugger, clangd +
  clang-format + clang-tidy on the host side per the C++ guide. Covers launch
  contracts (grid/block bounds, shared-memory budget, stream ownership), error
  checking after every launch, arch targets pinned per build (sm_86 + sm_89),
  determinism rules for atomic reductions, and half-adversarial kernel tests.
  Trigger keywords: CUDA, nvcc, kernel, __global__, __syncthreads, atomics,
  occupancy, compute-sanitizer, sm_86, sm_89.
license: Apache-2.0
compatibility: >
  Requires the CUDA toolkit (nvcc, compute-sanitizer, cuda-gdb) and an NVIDIA GPU. On primo the toolkit lives at /opt/cuda (CUDA 13.5) and is NOT on the PATH of plain non-interactive SSH shells — build lanes set PATH, CUDA_HOME=/opt/cuda, and CUDARC_CUDA_VERSION explicitly. Host-side editing follows the C++ guide's pairing (clangd, clang-format, clang-tidy) in the Owner's diver config. Usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: cuda
    lsp: clangd (host side, per C++ guide)
    formatter: clang-format (host side, per C++ guide)
    linter: compute-sanitizer
    dap: cuda-gdb
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style CUDA

## Purpose

Apply the Owner's Tiger Style standard to CUDA C++. Priority order, always: **Safety > Performance > Developer Experience.** CUDA code also inherits the C++ guide ([local-tiger-style-cpp](../local-tiger-style-cpp/SKILL.md)) for everything host-side; this skill governs what the GPU changes. The full guide lives in [references/TIGER_STYLE_CUDA.md](references/TIGER_STYLE_CUDA.md); this file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-cuda/SKILL.md (~2962 est. tokens)
- references/TIGER_STYLE_CUDA.md — 31687 bytes
- skill.yaml — 719 bytes
