<!-- TIGER_STYLE_CUDA.md — Independent language adaptation; no active scripts. -->
# Tiger Style for CUDA

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0  
**Primary target:** CUDA C++ with nvcc 13.5 (`/opt/cuda` on primo); host side per the C++ guide (C++23 reference profile)  
**Line-width review target:** 100 columns, subject to clang-format  
**Ordinary function review threshold:** 70 physical source lines  
**Platform emphasis:** primo — RTX 4070 Laptop GPU (sm_89, 8 GB) + RTX A6000 eGPU (sm_86, 46 GB)

This guide follows the structure of the C++ guide while adapting contracts,
errors, bounds, ownership, and testing to device code. Host-side rules not
repeated here are inherited from **Tiger Style for C++** in full. It remains
usable as plain Markdown; the rich-documentation sections are optional and
contain no required remote assets or executable scripts.

## Table of Contents

1. [The Tiger Style Contract](#1-the-tiger-style-contract)
2. [Environment and Runtime Assumptions](#2-environment-and-runtime-assumptions)
3. [File and Module Layout](#3-file-and-module-layout)
4. [Kernel Launch Contracts](#4-kernel-launch-contracts)
5. [Error Handling](#5-error-handling)
6. [Bound Everything](#6-bound-everything)
7. [Indices and Memory Access](#7-indices-and-memory-access)
8. [Memory and Ownership](#8-memory-and-ownership)
9. [Synchronization and Divergence](#9-synchronization-and-divergence)
10. [Determinism](#10-determinism)
11. [Streams, Events, and Concurrency](#11-streams-events-and-concurrency)
12. [Numbers and Precision](#12-numbers-and-precision)
13. [Unified Memory](#13-unified-memory)
14. [Performance and Occupancy](#14-performance-and-occupancy)
15. [Naming](#15-naming)
16. [Formatting](#16-formatting)
17. [Comments and Documentation](#17-comments-and-documentation)
18. [Dependencies and Build](#18-dependencies-and-build)
19. [Toolchain Pairing](#19-toolchain-pairing)
20. [Testing](#20-testing)
21. [Review Checklist](#21-review-checklist)
22. [Anti-Patterns](#22-anti-patterns)
23. [Reference Kernel](#23-reference-kernel)
24. [Sources](#24-sources)

---

## 1. The Tiger Style Contract

This is an independent language adaptation of the engineering philosophy in
TigerBeetle's Tiger Style, applied to CUDA C++. It is not an official
TigerBeetle standard. The hierarchy is a project policy:

1. Preserve correctness, invariants, resource bounds, and authority boundaries.
2. Make resource use predictable and optimize measured costs.
3. Make the implementation easy to read, review, test, and maintain.

CUDA adds one fact the host-only guides never face: **device errors are
asynchronous and device memory is a separate address space.** A kernel can
fail after the launch call has returned success; a pointer can be valid in
one address space and meaningless in the other. Most of this guide exists to
make those two facts visible in the code instead of discoverable in a
corrupted result three stages later.

**MUST** marks a safety requirement of this guide. **SHOULD** marks a
default that may be changed with a documented reason. Language/toolchain
facts and project policy are deliberately separate. The 70-line function
threshold and 100-column target are review aids; never damage idiomatic
formatter output to satisfy a metric.

At each public operation, record: **input → validation → bounded launch →
error check → validated change → cleanup**. State precisely whether failure
leaves device state unchanged, partially updated, or requiring recovery.

---

## 2. Environment and Runtime Assumptions

Declare the environment in the project profile before writing kernels:

| Fact | Primo value (verified 2026-11-26) |
| --- | --- |
| Toolkit | CUDA 13.5, nvcc V13.5.37, at `/opt/cuda` |
| Driver | 620.73.04 (KMD), CUDA UMD 13.5 |
| GPU 0 | NVIDIA GeForce RTX 4070 Laptop GPU, 8,188 MiB, compute capability 8.9 (sm_89) |
| GPU 1 | NVIDIA RTX A6000, 46,068 MiB, compute capability 8.6 (sm_86), eGPU |
| Sanitizer/debugger | `compute-sanitizer`, `cuda-gdb` in `/opt/cuda/bin` |

Two environment rules follow from the hardware, not from taste:

- **The A6000 can be absent.** It is an eGPU; it has disappeared from the
  bus after reboots before. Device selection MUST enumerate devices,
  match the expected name/compute capability, and fail with a named error
  when the expected device is missing. Silently running a 46 GB job on the
  8 GB card (or vice versa, a latency job on the eGPU link) is a defect.
- **The 8 GB card is the binding constraint** for any artifact that must
  run on both GPUs. Memory budgets are stated against 8,188 MiB unless
  the profile explicitly declares the kernel A6000-only.

**Shell environment.** Interactive shells on primo get CUDA on PATH from
`~/.config/bash/conf.d/cuda.sh` (`/opt/cuda/bin`, `CUDA_HOME=/opt/cuda`,
`CUDACXX`). Plain non-interactive SSH shells read **no** rc files at all —
verified 2026-11-26: in such a shell `which nvcc` fails even though the
toolkit is installed. Every build lane, CI-shaped script, and dispatched
worker MUST therefore set the environment explicitly:

```sh
export PATH=/opt/cuda/bin:$PATH
export CUDA_HOME=/opt/cuda
export CUDACXX=/opt/cuda/bin/nvcc
export CUDARC_CUDA_VERSION=13040   # when a Rust CUDA binding reads it
```

A build that works interactively and fails in a lane has an environment
bug, not a lane bug; fix the lane script, never "fix" it by logging in
interactively.

**Serving rule.** GPU inference in the estate serves through **rose**
(the rose-only serving rule: anything that would use a llama-server uses
rose instead). CUDA kernels written for inference plug into that serving
path; do not stand up a separate ad-hoc GPU server to test them — test
through the same route production uses.

**Heavy-compute policy.** Primo runs one heavy GPU job at a time under
good-neighbour rules: leave ≥4/16 CPU threads and 16 GiB RAM free, prefer
the A6000 for heavy work, and make long jobs bounded/checkpointable so
they can yield. A kernel benchmark that starves the desktop is a policy
violation even when its numbers are good.

---

## 3. File and Module Layout

Keep host and device code visibly separate:

- `.cuh` headers declare `__global__` / `__device__` functions and their
  launch contracts; `.cu` files define them; host `.cpp` / `.hpp` files
  follow the C++ guide and never contain device code.
- One kernel family per file, named for the operation (`reduce_sum.cu`,
  not `kernels2.cu`).
- Launch wrappers live next to their kernels: host code calls a named
  wrapper (`launch_reduce_sum(...)`) that owns the launch contract, never
  a raw `<<< >>>` at a distant call site. The wrapper is where grid
  derivation, shared-memory sizing, stream selection, and the post-launch
  error check live — one place to review.

---

## 4. Kernel Launch Contracts

Every launch MUST state, in the wrapper or the comment block directly
above it:

- **Inputs:** permitted ranges and extents (element counts, not just
  pointer names).
- **Grid/block derivation:** the arithmetic from problem size to
  `dim3 grid, block`, including the tail-block behaviour when the extent
  is not a multiple of the block size.
- **Shared-memory budget:** static bytes and dynamic bytes, with the
  per-device limit it was checked against.
- **Stream:** which stream owns the launch and who owns that stream.
- **Ownership:** who owns each device buffer read or written.
- **Failure state:** what a failed launch leaves behind and who cleans up.

Block sizes are named constants with units and a reason
(`constexpr int reduce_block_threads = 256; // one partial per thread,
two-stage tree`). Magic `<<<n, 256>>>` launches are review findings.

---

## 5. Error Handling

Kernel launches do not return errors; they *schedule* them. The discipline:

1. Check the return value of **every** CUDA runtime API call
   (`cudaMalloc`, `cudaMemcpyAsync`, `cudaEventRecord`, …). Use one
   checked-call helper per project that converts `cudaError_t` into the
   subsystem's typed error (host side: `std::expected`-style, per the
   C++ guide) and includes the call site.
2. After **every** kernel launch, call `cudaGetLastError()` and check it.
   This catches launch-configuration errors (bad grid, too much shared
   memory) at the launch, where the cause is.
3. At every point where a result is consumed on the host, synchronize
   (stream/device) and check again — execution errors (illegal access,
   misaligned access) surface at the next API call, and the code that
   consumes the result is where they must be reported, with the kernel
   named.
4. In tests and gates, `CUDA_LAUNCH_BLOCKING=1` is a legitimate
   diagnostic to localize an asynchronous failure. It is not a fix and
   never ships in a profile.

An unchecked launch is the CUDA equivalent of ignoring a `Result`: a
review-blocking defect. "It worked in the test" is not evidence — an
illegal access can corrupt memory silently and surface in an unrelated
kernel minutes later, which is exactly what compute-sanitizer memcheck
exists to catch (§19, §20).

---

## 6. Bound Everything

A count bound alone is not a resource budget. Bound, with named constants:

| Resource | Policy |
| --- | --- |
| Elements per launch | Derived from a named `element_count_max`; grid derived, never hand-waved. |
| Device memory | Sum of live allocations ≤ stated budget, checked against the smaller target device (8,188 MiB) for dual-target code. |
| Shared memory | Static + dynamic bytes ≤ the per-block limit of the *older* target arch (sm_86) when dual-targeting. |
| Kernel run time | Long kernels are split or checkpointable; a single launch is not an unbounded job. |
| Grid-stride loops | Stride and termination stated; the loop bound is the extent, not the grid size. |
| Retries | Host-side retry of a failed launch follows the C++ guide: idempotent op, shared deadline, bounded attempts. |
| Occupancy | Measured achieved occupancy recorded per kernel (§14); a kernel below its occupancy target names the limiter (registers, shared memory, block size). |

Derive the numbers from the workload and the device budget; the table is a
shape, not a set of defaults.

---

## 7. Indices and Memory Access

- A thread's global index is computed once, named (`element_index`), and
  **bounds-checked against the stated extent before any load or store —
  in release builds too.** Device-side `assert` compiles out under
  `NDEBUG`-equivalent settings and is never the bounds policy.
- Prefer extent-carrying parameters: pass a small struct
  (`struct F32View { const float* data; int64_t count; }`) over a bare
  pointer plus a separate length that can disagree with it.
- Pointer arithmetic overflow is as real on device as on host: compute
  offsets in 64-bit when extents can exceed 2³¹ elements, and check
  before narrowing.
- Coalescing is a correctness-adjacent performance contract: state the
  intended access pattern (consecutive threads → consecutive addresses)
  in the launch contract when the kernel is memory-bound, and treat a
  stride change as a contract change.
- Alignment assumptions are stated where vectorized loads (`float4`)
  are used: base alignment and extent divisibility are preconditions,
  asserted host-side before launch.

---

## 8. Memory and Ownership

- **One owner per device allocation.** Wrap `cudaMalloc` in RAII on the
  host (a `unique_ptr<T, CudaFreeDeleter>` or a small named guard), so
  every path — success, early return, error — frees exactly once.
  Scattered raw `cudaMalloc` / `cudaFree` pairs are review findings.
- Host and device pointers are indistinguishable to the type system in
  classic CUDA code. Make them distinguishable to the reader: `d_` name
  prefix or a wrapper view type, applied consistently. A host dereference
  of a device pointer is undefined behaviour that often "works" until
  unified addressing changes; the naming is the cheap defence.
- Pinned (page-locked) host memory is a bounded resource with an
  allocation cost; name its budget and owner like device memory. Never
  pin unbounded input.
- Copies state direction, size in bytes with units in the name
  (`bytes_to_copy`), stream, and whether they are synchronous — and a
  synchronous copy in a hot path is a stated decision, not an accident.
- Zero-initialization assumptions are explicit: `cudaMalloc` does not
  zero; a kernel that reads before writing needs `cudaMemsetAsync` or a
  stated producer.

---

## 9. Synchronization and Divergence

- `__syncthreads()` MUST be block-uniform: reached by every thread in
  the block or by none. Placing it inside a conditional requires a proof
  the condition is uniform across the block, stated in a comment.
  Divergent `__syncthreads()` is undefined behaviour that synccheck
  detects; a synccheck finding is a defect, not a warning.
- Early-return in a kernel is a synchronization decision: a thread that
  returns before a `__syncthreads()` the others reach deadlocks or
  corrupts. Structure kernels so bounds handling happens *after* the
  last block synchronization, or guard participation explicitly.
- Warp-level code names its assumption: warp size 32 on both primo
  targets. Use `__syncwarp(mask)` with an explicit participation mask
  wherever the algorithm depends on warp convergence; do not rely on
  implicit Volta+ convergence — sm_86 and sm_89 are both post-Volta
  independent-thread-scheduling architectures, so lockstep assumptions
  are bugs waiting for a schedule.
- `__threadfence()` / atomics-based cross-block coordination is a last
  resort with a written memory-model argument; prefer a second kernel
  launch (the launch itself is the fence) or cooperative groups with
  their launch constraints stated.

---

## 10. Determinism

Floating-point addition is not associative, and atomic accumulation sums
in **arrival order** — which the hardware scheduler chooses, run by run.
Consequences, as policy:

- **Evidence paths ban order-dependent atomics outright.** A kernel
  whose output feeds a gate verdict, a frozen artifact, a hashed scene
  spec, or a regression comparison MUST NOT use `atomicAdd` on
  `float`/`double`, atomic histograms with order-visible results, or
  any reduction whose result depends on scheduling. Use a fixed-order
  tree reduction, per-block partial sums reduced on a second pass in
  index order, or integer/fixed-point accumulation with a stated scale.
- **Tolerance-bounded paths may use atomics with the tolerance
  recorded.** Training kernels and samplers may accept run-to-run
  variation inside a stated numerical tolerance; the launch contract
  records the tolerance, the reason atomics are safe *for this use*,
  and the seed discipline for any randomness.
- Integer atomic sums are order-independent; integer atomic min/max are
  order-independent except for tie-adjacent payloads (e.g. argmin via
  packed atomics) — state which property the algorithm needs rather
  than assuming "integer atomics are deterministic."
- Bitwise reproducibility also depends on the profile: `-use_fast_math`,
  TF32 tensor-core paths, and contraction (FMA) settings change results.
  A determinism claim names the flags and the arch it was measured on;
  sm_86 and sm_89 results are compared under the same tolerance policy
  as any other pair of runs.

This section is the CUDA face of the estate's determinism doctrine
(shipped artifacts are frozen and hashed; gate numbers cite run
artifacts). A nondeterministic kernel upstream of a gate makes the gate
unverifiable, which is worse than a slow kernel.

---

## 11. Streams, Events, and Concurrency

- Every stream has one owning scope that creates and destroys it.
  Non-default streams are the default choice for real work; the legacy
  default stream is used only where its implicit synchronization is
  intended and stated.
- Ordering between streams goes through events (`cudaEventRecord` /
  `cudaStreamWaitEvent`), never through assumed timing. An event has an
  owner and a stated meaning ("input_ready"), not a bare sync point.
- A `cudaDeviceSynchronize()` inside library-shaped code is a contract
  change — it serializes the whole device — and is documented as one,
  with the reason.
- Multi-GPU work states its device per stream and never assumes the
  current device; `cudaSetDevice` is called by the owning scope, and
  peer access across the eGPU link is enabled explicitly or not at all
  (and its bandwidth cost named when it is).

---

## 12. Numbers and Precision

- State the precision contract per kernel: input precision, accumulation
  precision, output precision. The default for reduced-precision inputs
  (FP16/BF16) is FP32 accumulation; deviations are named decisions.
- `-use_fast_math` (and its components: `-prec-div=false`,
  `-ftz=true`, …) changes numerical results. It is never enabled
  globally or silently; it is a per-target decision recorded in the
  build, and determinism/validation runs state whether it was on.
- TF32 and tensor-core paths are named in the profile when a kernel's
  numbers depend on them; a validation tolerance measured with TF32 on
  does not transfer to TF32 off.
- Integer overflow on device follows host C++ rules (signed overflow is
  UB); index and offset arithmetic is checked per §7.

---

## 13. Unified Memory

Unified (managed) memory is permitted, with caveats stated in the
launch contract:

- Page migration is implicit work with real cost. On the A6000 eGPU,
  migration crosses the eGPU link; a managed allocation that ping-pongs
  between host and device can dominate runtime *invisibly* — no launch
  looks wrong. Profiles that use managed memory state the expected
  migration pattern and use `cudaMemPrefetchAsync` / `cudaMemAdvise`
  to make it explicit.
- Default remains explicit allocation + `cudaMemcpyAsync` on named
  streams. Unified memory is chosen for a written reason (sparse access,
  oversubscription on the 46 GB card, prototyping), never by default
  because it is less typing.
- Oversubscription (allocating more than device memory) is A6000-only
  territory in practice and is stated as such; the same code on the
  8 GB card is a different performance contract.

---

## 14. Performance and Occupancy

- Measure, then claim. Every performance-relevant kernel records:
  achieved occupancy vs theoretical occupancy (occupancy API or
  profiler), peak device memory, and elapsed time on a named device
  with a named input size. "Fast" without those three numbers is not a
  claim this guide recognizes.
- Occupancy is a means, not a target: a memory-bound kernel at 50%
  occupancy saturating bandwidth beats a latency-bound rewrite at 100%.
  The recorded limiter (registers per thread, shared bytes, block size)
  is what the next optimization acts on.
- Register pressure is a budget: state `-maxrregcount` or launch-bound
  choices when they are made, and re-measure occupancy after — a spill
  to local memory is a measured regression, not a surprise.
- Benchmarks follow the primo heavy-compute policy (§2): one heavy job
  at a time, good-neighbour headroom, and the device named — a number
  from the A6000 does not describe the 4070.

---

## 15. Naming

Follow the C++ guide (`snake_case` functions/variables, `PascalCase`
types, units last), plus CUDA-specifics:

- Device buffers carry `d_` (or a view type); host buffers `h_` where
  both exist in one scope.
- Sizes carry units: `shared_bytes`, `element_count`, `bytes_to_copy`,
  `block_threads`.
- Kernels are named for operation + shape: `reduce_sum_f32`,
  `gemm_tile_bf16`. Wrappers are named `launch_<kernel>`.
- Streams and events are named for their meaning (`upload_stream`,
  `input_ready`), not their creation order (`stream2`).

---

## 16. Formatting

clang-format with the C++ guide's pinned style applies to `.cu` and
`.cuh` files (`BasedOnStyle: LLVM`, `IndentWidth: 4`, `ColumnLimit: 100`,
`UseTab: Never`). Launch syntax `<<<grid, block, shared, stream>>>` is
kept on one logical line where it fits so the launch contract reads as
one statement. Run semantic rewrites separately from formatting.

---

## 17. Comments and Documentation

Document, per kernel: the launch contract (§4), the determinism class
(§10), the precision contract (§12), and any synchronization proof
obligation (§9). Comments explain *why* — why this block size, why this
reduction order, why managed memory here — not what the code visibly
does. A `__syncthreads()` under a condition without its uniformity
argument in a comment is an incomplete change.

---

## 18. Dependencies and Build

- The gencode list is part of the build contract and is written out in
  the build file, never left to nvcc defaults:

  ```sh
  nvcc -std=c++17 -O2 \
    -gencode arch=compute_86,code=sm_86 \
    -gencode arch=compute_89,code=sm_89 \
    -Wall -Wextra -Xcompiler -Wall,-Wextra \
    reduce_sum.cu -o reduce_sum
  ```

  (Host standard follows the project's C++ profile; the example pins
  the gencode discipline, which is the non-negotiable part.) A "native"
  arch detection may *add* a local target during development but never
  replaces the named list for a shipped artifact — the build machine's
  GPU is not the deployment contract, and on primo the build machine
  has *two* GPUs of different generations, so "native" is ambiguous
  even locally.
- Warning flags are on for device code too (`-Xcompiler` forwards host
  warnings; nvcc's own diagnostics are not silenced).
- Builds record: toolkit version, gencode list, fast-math state, and
  the device the validation ran on. Reproducible-build claims follow
  the estate's frozen-artifact discipline.
- Vendored CUDA libraries (cuBLAS/cuDNN/Thrust/CUB) are dependencies
  with versions pinned and recorded like any other; a library call's
  internal atomics inherit §10 — check the library's determinism
  documentation before using it on an evidence path.

---

## 19. Toolchain Pairing

Verified present on primo (2026-11-26) in `/opt/cuda/bin`:

| Role | Tool | Notes |
| --- | --- | --- |
| Compiler | `nvcc` 13.5 (V13.5.37) | Gencode list per §18. |
| Linter-class gate | `compute-sanitizer` | memcheck, racecheck, synccheck, initcheck — the gate the adversarial tests run under (§20). |
| DAP-class debugger | `cuda-gdb` | Present; use for device-side breakpoints/watchpoints when a sanitizer report needs a live repro. |
| LSP (host side) | clangd | Per the C++ guide; device code gets host-side diagnostics only — clangd does not type-check kernel bodies the way nvcc does, so the compile + sanitizer gates are the authority. |
| Formatter | clang-format | Per §16 / the C++ guide. |
| Static analysis (host side) | clang-tidy | Host translation units, per the C++ guide's pinned check set. |

Honest limits: there is no CUDA equivalent of the host LSP story that
makes editor diagnostics authoritative for device code, and this guide
does not pretend otherwise — the gates are `nvcc` + compute-sanitizer.
Exact `cuda-gdb` version string was not captured at verification time
(its `--version` delegates to a bundled TUI helper); presence is
verified, version is **unverified**.

---

## 20. Testing

Kernel tests split **half validation, half adversarial**, like every
Tiger Style guide:

**Validation half** — known-answer tests:

- Small inputs with hand-computable outputs (identity, single element,
  all-zeros, extent exactly one block, extent one past a block
  multiple).
- A naive host reference implementation compared against the kernel
  under the kernel's stated tolerance (bitwise for deterministic
  kernels, tolerance for §10 class (b)).
- Both target archs exercised where the artifact ships both gencodes;
  a test run names its device.

**Adversarial half** — cases designed to break the contract, run under
compute-sanitizer:

- Out-of-bounds pressure: extents at block boundaries ±1, deliberately
  hostile index patterns in a test-only kernel variant — memcheck must
  stay silent on the real kernel and the harness must prove the checks
  in §7 are what saves it.
- Race cases: kernels with shared-memory reuse across stages —
  racecheck clean.
- Divergence cases: data-dependent early exits near `__syncthreads()`
  — synccheck clean.
- Uninitialized reads: initcheck clean; a kernel fed poisoned
  (NaN-patterned) input memory must not leak the poison into outputs
  outside the stated contract.
- Resource exhaustion: allocation at the stated budget boundary fails
  with the typed error, not with a later illegal access.

A kernel is done when: known answers match, sanitizer is clean on the
adversarial half, and occupancy + peak memory are recorded (§14).
Sanitizers supplement launch-contract review; they do not replace it.

---

## 21. Review Checklist

- [ ] Profile declared: toolkit, gencode list naming sm_86 + sm_89, devices by name/capability, memory budget, determinism class per kernel.
- [ ] Build environment set explicitly (PATH / CUDA_HOME / CUDACXX); no reliance on interactive-shell rc files.
- [ ] Every runtime call checked; `cudaGetLastError()` after every launch; consumption points synchronize and check.
- [ ] Launch contracts complete: extents, grid/block derivation, shared bytes, stream, buffer owners, failure state.
- [ ] Indices bounds-checked in release builds; offsets in 64-bit where extents demand it.
- [ ] `__syncthreads()` block-uniform with the argument recorded; warp size named where warp code exists; sanitizer synccheck/racecheck clean.
- [ ] One RAII owner per allocation (device, pinned, streams, events); cleanup correct on error paths.
- [ ] Determinism: no order-dependent atomics on evidence paths; tolerances and flags recorded where variation is accepted.
- [ ] Peak device memory measured against the 8 GB bound for dual-target code; occupancy measured with its limiter named.
- [ ] Unified memory, if used, has its written reason and migration contract.
- [ ] Test split present (half validation / half adversarial) with device named; sanitizer run recorded.
- [ ] Exceptions to this guide name an owner, reason, evidence, and review date.

---

## 22. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| Launch, then check the error three kernels later (or never) | `cudaGetLastError()` at the launch; checked sync at consumption. |
| nvcc default arch / "native" as the only target record | Named gencode list (sm_86 + sm_89) in the build file. |
| `atomicAdd` float reduction feeding a gate or artifact | Fixed-order tree reduction or two-pass partial sums in index order. |
| `__syncthreads()` inside a data-dependent branch | Block-uniform sync with the uniformity argument in a comment. |
| Raw `cudaMalloc`/`cudaFree` pairs across functions | One RAII owner per allocation. |
| Unified memory by default | Explicit alloc + async copy; managed memory with a written reason and prefetch contract. |
| Benchmark on whichever GPU was free, device unnamed | Named device, named input, occupancy + peak memory recorded. |
| Silent fallback when the A6000 is missing | Enumerate, match expected device, fail with a named error. |
| `-use_fast_math` in a global flag string | Per-target, recorded precision decision. |

---

## 23. Reference Kernel

A deterministic block-reduction skeleton showing the launch contract,
checked calls, fixed-order reduction (no atomics), and bounds discipline.
Illustrative, not a shipped artifact:

```cuda
// reduce_sum.cu — sums f32 elements in fixed index order.
// Determinism class: bitwise-deterministic (no atomics; tree order fixed
// by block geometry, partials reduced in block-index order on pass 2).

#include <cuda_runtime.h>
#include <cstdint>

constexpr int reduce_block_threads = 256;      // threads per block
constexpr int64_t element_count_max = 1 << 26; // stated work bound

// Launch contract:
//   inputs : d_input[0..count), 0 <= count <= element_count_max
//   grid   : ceil(count / reduce_block_threads) blocks, one partial each
//   block  : reduce_block_threads threads; shared = block * sizeof(float)
//   stream : caller's stream (owned by caller); no internal sync
//   writes : d_partials[blockIdx.x]; failure leaves d_partials unwritten
//   bounds : every global index checked against count before access
__global__ void reduce_sum_f32(const float* __restrict__ d_input,
                               int64_t count,
                               float* __restrict__ d_partials) {
    __shared__ float tile[reduce_block_threads];
    const int64_t element_index =
        static_cast<int64_t>(blockIdx.x) * blockDim.x + threadIdx.x;
    tile[threadIdx.x] = (element_index < count) ? d_input[element_index]
                                                : 0.0f;
    __syncthreads();  // block-uniform: reached by every thread above

    for (int stride = reduce_block_threads / 2; stride > 0; stride >>= 1) {
        if (threadIdx.x < stride) {
            tile[threadIdx.x] += tile[threadIdx.x + stride];
        }
        __syncthreads();  // condition above guards work, not the sync
    }
    if (threadIdx.x == 0) {
        d_partials[blockIdx.x] = tile[0];
    }
}
```

The host wrapper (not shown in full) owns: extent validation against
`element_count_max`, grid derivation, the launch, `cudaGetLastError()`,
and the pass-2 reduction of partials in block-index order.

---

## 24. Sources

- TigerBeetle Tiger Style (conceptual source, as for the whole family):
  https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md
- Estate guides adapted alongside: **Tiger Style for C++** (host-side
  rules inherited in full), Tiger Style for Lua (document structure).
- NVIDIA CUDA C++ Programming Guide and Best Practices Guide —
  documentation matching the pinned toolkit (13.5) governs API facts;
  where this guide and NVIDIA's docs disagree on a *fact*, the docs
  win; where they disagree on a *policy*, this guide wins.
- compute-sanitizer documentation (memcheck / racecheck / synccheck /
  initcheck) for the gate definitions in §19–§20.

The numeric limits, naming choices, function-size review threshold, and
determinism classes are this guide's policy choices, not claims that the
CUDA specification mandates them. Primo environment facts in §2 were
verified live on 2026-11-26 (`nvidia-smi`, `nvcc --version`,
`nvidia-smi --query-gpu` compute-capability query); the cuda-gdb exact
version string is the one unverified item, recorded in §19.

---

# Compact Tiger Style CUDA Card

<details>
<summary><strong>Open the condensed rules</strong></summary>

**Safety:** launch contracts on every kernel; every call and launch
checked; indices bounds-checked in release; one RAII owner per
allocation; `__syncthreads()` block-uniform; missing expected GPU is a
named error, never a silent fallback.

**Performance:** budgets against the 8 GB card for dual-target code;
occupancy and peak memory measured and recorded with the device named;
coalescing and register limits treated as contracts.

**Determinism:** order-dependent atomics banned on evidence paths;
fixed-order reductions for anything gated or hashed; tolerances and
fast-math/TF32 state recorded where variation is accepted.

**Developer experience:** named gencode list (sm_86 + sm_89); explicit
CUDA environment in every lane; host side follows the C++ guide;
compute-sanitizer clean on the adversarial test half before "done".

</details>

**Final rule:** a reviewer should be able to identify every kernel's
bounds, owners, stream, determinism class, and failure behaviour without
reverse-engineering hidden conventions — and reproduce its numbers on
either primo GPU within the stated tolerance.
