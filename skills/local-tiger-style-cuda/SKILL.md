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
metadata:
    language: cuda
    lsp: clangd (host side, per C++ guide)
    formatter: clang-format (host side, per C++ guide)
    linter: compute-sanitizer
    dap: cuda-gdb
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style CUDA

## Purpose

Apply the Owner's Tiger Style standard to CUDA C++. Priority order, always: **Safety > Performance > Developer Experience.** CUDA code also inherits the C++ guide ([local-tiger-style-cpp](../local-tiger-style-cpp/SKILL.md)) for everything host-side; this skill governs what the GPU changes. The full guide lives in [references/TIGER_STYLE_CUDA.md](references/TIGER_STYLE_CUDA.md); this file is the operational core. When the two disagree, the full guide wins.

## Estate Ground Truth (verified on primo, 2026-11-26)

- Two GPU generations, two different binding constraints: **RTX 4070 Laptop GPU, 8,188 MiB, sm_89 (Ada)** — always on the bus; **NVIDIA RTX A6000, 46,068 MiB, sm_86 (Ampere)** — an eGPU that **can be absent from the bus** (it has vanished after reboots before). Code enumerates devices and fails loudly on a missing expected device; it never silently falls back to the other card.
- Toolkit: **CUDA 13.5 (nvcc V13.5.37)** at `/opt/cuda`, driver
  620.73.04. `compute-sanitizer` and `cuda-gdb` ship in `/opt/cuda/bin`.
- Plain non-interactive SSH shells on primo read **no** rc files: `/opt/cuda/bin` is not on their PATH (verified — `which nvcc` fails). Every build lane exports `PATH=/opt/cuda/bin:$PATH`, `CUDA_HOME=/opt/cuda`, `CUDACXX=/opt/cuda/bin/nvcc`, and `CUDARC_CUDA_VERSION=13040`-class pins explicitly. Interactive shells get these from `conf.d/cuda.sh`; never assume them.
- **Rose-only serving rule:** anything that would use a llama-server uses rose instead. CUDA work serves inference through rose; do not stand up a competing GPU inference server.
- **Primo heavy-compute policy:** one heavy GPU job at a time, good-neighbour headroom (≥4/16 CPU threads and 16 GiB RAM left free), A6000 preferred for heavy work, 4070 when the eGPU is unavailable.

## Workflow

1. Declare the profile up front: toolkit version, target architectures
   (gencode list), host compiler, device(s) by name and compute
   capability, the memory budget per device, and the determinism class
   of every kernel (bitwise-deterministic / tolerance-bounded /
   evidence-banned-from-atomics — see Operating Rules).
2. Write the launch contract before the kernel: grid/block bounds and
   how they derive from the problem size, shared-memory budget in
   bytes, stream ownership, and the error-check site after the launch.
3. Write host code per the C++ guide: RAII owners for every device
   allocation, `std::expected`-style typed errors at subsystem
   boundaries, named `constexpr` budgets.
4. Build with warnings visible, run the kernel test split (half
   validation, half adversarial), then run the adversarial half under
   compute-sanitizer (memcheck + racecheck + synccheck) before calling
   the code done.
5. Record measured occupancy and peak device memory next to the kernel;
   an unmeasured performance claim is not a claim.

## Operating Rules

- **Contracts first.** Every kernel launch states, in code or in the
  comment block directly above it: permitted input ranges, grid and
  block dimensions with their derivation, shared-memory bytes, which
  stream owns the launch, who owns each device buffer, and what state
  a failed launch leaves behind.
- **Error checking is not optional.** Check the return of every CUDA
  runtime call. After every kernel launch, check `cudaGetLastError()`
  (and `cudaStreamSynchronize` / `cudaDeviceSynchronize` at the points
  where an asynchronous error must surface). An unchecked launch error
  is a review-blocking defect: kernel failures are asynchronous and a
  silent one corrupts every downstream result.
- **Arch targets are pinned, never ambient.** Name the gencode flags
  in the build: `-gencode arch=compute_86,code=sm_86` and
  `-gencode arch=compute_89,code=sm_89` for the primo pair. Never rely
  on nvcc's default arch and never use "native" detection as the only
  record of what a shipped binary targets — the build machine's GPU is
  not the deployment contract. A binary that must run on both cards
  carries both gencodes or fails at startup with a named error.
- **Bounded work.** Every kernel has a stated work bound (elements,
  iterations, tile count) derived from named constants, and a stated
  memory bound checked against the *smaller* target device: the
  4070's 8 GB is the binding constraint for anything that must run on
  both cards. Occupancy is a measured number (achieved vs theoretical,
  from the occupancy API or profiler output recorded in the commit),
  never a hope. Grid-stride loops state their stride bound and their
  termination argument.
- **Ownership.** One owner per device allocation, freed on every path
  including error paths — RAII wrappers (`unique_ptr` with a
  `cudaFree` deleter, or a small named guard type), never raw
  `cudaMalloc`/`cudaFree` pairs scattered across functions. Host and
  device pointers are distinct types in review even when the compiler
  can't tell them apart: name them (`d_` prefix or a wrapper type) so
  a host dereference of a device pointer is visible at a glance.
- **Indices are contracts.** No unchecked indices: a thread's global
  index is bounds-checked against the stated extent before any load or
  store, in release builds too — device-side `assert` compiles out and
  is not a bounds policy. Prefer extent-carrying spans/structs over
  bare pointer + separate length arguments that can disagree.
- **Synchronization discipline.** `__syncthreads()` is reached by
  every thread in the block or by none: never place it under a
  thread-divergent condition unless the divergence is provably
  block-uniform. Warp-synchronous tricks name their warp-size
  assumption (32) and use `__syncwarp()` with an explicit mask where
  the algorithm depends on warp convergence. synccheck findings are
  defects, not warnings.
- **Determinism.** Floating-point atomic reductions
  (`atomicAdd` on `float`/`double`) sum in arrival order and are
  **not bitwise reproducible** run-to-run. Rules: (a) a kernel whose
  output feeds gate evidence, a frozen artifact, or a regression
  comparison is **banned from order-dependent atomics outright** —
  use a fixed-order tree reduction, a two-pass partial-sums buffer
  reduced in index order, or integer/fixed-point accumulation;
  (b) a tolerance-bounded kernel (training steps, sampling) may use
  atomics only with the tolerance and the reason recorded at the
  launch site; (c) integer atomics are order-independent for sums but
  not for min/max-with-ties or histogram-adjacent writes — say which
  property the algorithm actually needs.
- **Unified memory is a caveat, not a convenience.** On the A6000
  eGPU, managed-memory page migration crosses the eGPU link and can
  dominate runtime invisibly; `cudaMemAdvise` / prefetch hints are
  part of the contract when managed memory is used at all. Default to
  explicit `cudaMalloc` + `cudaMemcpyAsync` on named streams; reach
  for unified memory only with a written reason.
- **Streams are owned.** Every stream has one owning scope that
  creates and destroys it; the default stream is used only where
  legacy semantics are actually intended and stated. Cross-stream
  dependencies go through events, never through "it probably finished"
  timing. No hidden synchronization: a `cudaDeviceSynchronize()` in
  library-shaped code is a contract change and is documented as one.
- **Numbers and precision.** State the precision contract per kernel
  (FP32 accumulation for FP16/BF16 inputs is the default, deviations
  named). Fast-math flags (`-use_fast_math`) change results and are
  never enabled silently — they are a per-target, recorded decision.
  Denormals, TF32, and tensor-core paths are named in the profile
  when the kernel's numbers depend on them.
- **Names:** follow the C++ guide (`snake_case`, units last:
  `block_count`, `shared_bytes`, `bytes_per_element`). Kernel names
  state the operation and the data shape, not the implementation
  accident. Device code is visibly device code: `__global__` /
  `__device__` functions are not called from host paths by mistake
  because the naming and file layout keep them separate.
- **Formatting:** clang-format with the C++ guide's pinned style on
  `.cu`/`.cuh` files. Ordinary host functions stay near or below 70
  lines; kernels split at meaningful tile/stage contracts rather than
  growing a single monolith launch.

## Output Contract

CUDA you produce for the Owner must: build under the pinned toolkit with
both named gencodes, check every runtime call and every launch, state
a launch contract (bounds, shared bytes, stream, owner) for every
kernel, bound all work and memory against the smaller target device,
carry one RAII owner per device allocation, keep gate-evidence paths
free of order-dependent atomics, and pass the review checklist
including a clean compute-sanitizer run on the adversarial tests.

## Review Checklist

- [ ] Profile declared: toolkit, gencodes (sm_86 + sm_89 named), devices, memory budget, determinism class per kernel.
- [ ] Every CUDA runtime call's return checked; `cudaGetLastError()` after every launch; sync points named.
- [ ] Grid/block derivation shown from problem size; shared-memory bytes stated; stream ownership stated.
- [ ] All thread indices bounds-checked in release builds; no reliance on device `assert` for bounds.
- [ ] `__syncthreads()` block-uniform or absent; warp assumptions named; synccheck clean.
- [ ] One RAII owner per device allocation; frees correct on error paths; host/device pointers distinguishable.
- [ ] Determinism class honoured: no order-dependent atomics on evidence paths; tolerances recorded where atomics remain.
- [ ] Peak device memory measured and within the 8 GB bound for dual-target kernels; occupancy measured, not asserted.
- [ ] Build lane set CUDA env explicitly (PATH / CUDA_HOME / CUDACXX); no reliance on interactive-shell rc files.
- [ ] Test split present: known-answer validation cases + adversarial cases (out-of-bounds, races, divergence) run under compute-sanitizer.
