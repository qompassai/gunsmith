---
name: local-cccl
description: Use before hand-writing a CUDA C++ kernel for reductions, scans, sorting, top-k, histograms, segmented operations, or iterator transforms — check CCCL (Thrust/CUB/libcu++) first, and know the silent-wrong-result traps when you do use it. For candle-kernels and torogao GPU work on primo.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `cccl` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43), licence CC-BY-4.0. Re-authored in estate form; the source skill's instruction to clone the CCCL repo into a temp dir is NOT carried over — read the locally installed CUDA 13 headers instead. -->

# CCCL first

Before writing a kernel, ask whether CCCL already provides the operation: `thrust::reduce` / `inclusive_scan` / `sort` / `unique`, CUB block/warp/device primitives, libcu++ atomics and barriers. A hand-written kernel for a library-covered operation needs a written reason (fusion, layout, determinism) in the change record.

## Primo build facts (bake in, never re-derive)

- Pin architectures explicitly: `-gencode arch=compute_86,code=sm_86 -gencode arch=compute_89,code=sm_89`. Do NOT use `-arch=native` in estate build scripts — it silently binds the binary to whichever card the build host sees first.
- Detached/systemd builds: scrub inherited `NVCC_PREPEND_FLAGS` and `CUDAFLAGS` from the environment first; the primo user-manager env carries values that kill nvcc.
- Target CCCL as shipped with CUDA 13 (CCCL 3.x). APIs removed in 3.x stay removed — do not resurrect 2.x spellings from memory or old code.

## Silent-wrong-result catalogue (check every CCCL call against these)

- Reduction with a non-commutative or non-associative op gives order-dependent results — state the determinism class you need (`run_to_run` vs `gpu_to_gpu`) before choosing the primitive.
- Init-value type truncation: the accumulator type follows the init value's type; a narrow init silently narrows the whole reduction.
- Radix sort key-bits: sorting on fewer bits than the key carries is a correctness bug, not an optimisation, unless the discarded bits are proven constant.
- Segmented operations: offsets arrays are part of the contract — validate them host-side in tests, not by eyeballing output.

## Procedure

1. Name the operation and its determinism requirement in the change record.
2. Find the CCCL primitive; write the call with explicit execution policy and stream.
3. If no primitive fits, write the kernel under `local_tiger_style_cuda` contracts and record why CCCL was rejected.
4. Verify: parity test against a CPU reference on adversarial inputs (empty, single-element, all-equal, segment boundaries), run under compute-sanitizer memcheck once before landing.
