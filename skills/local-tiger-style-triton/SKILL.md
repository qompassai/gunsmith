---
name: local-tiger-style-triton
description: >
  Write or review Triton kernels in the Owner's Tiger Style: safety-first Triton
  standard with explicit kernel contracts, bounded autotuning, and a PyTorch
  reference as the spec. Use when writing, regenerating, refactoring,
  reviewing, or debugging Triton (@triton.jit) kernels — especially local AI
  work on primo (RTX 4070 Laptop 8 GB + RTX A6000 eGPU): rose serving support
  kernels and SFT/training utilities. Toolchain pairing: host Python follows
  the Python guide; there is no dedicated LSP or DAP for the Triton DSL
  itself. Covers constexpr block-size contracts, pointer-dtype and masking
  discipline, named grid bounds, frozen production configs (autotune-at-import
  in a serving path is a defect), tl.dot precision flags stated per kernel,
  float-atomic determinism fences, and half-adversarial shape/dtype tests.
  Trigger keywords: Triton, @triton.jit, tl.dot, tl.atomic_add, autotune,
  constexpr, BLOCK, num_warps, fused kernel.
license: Apache-2.0
compatibility: >
  Requires PyTorch with a bundled Triton (on primo: torch 2.15.0 + triton 3.9.0, verified 2026-11-26) and an NVIDIA GPU. Triton and torch versions move together — a torch upgrade is a Triton upgrade and re-runs the parity suite. Host-side editing follows the Python guide's pairing (ruff, ruff-format, debugpy) in the Owner's diver config; kernel code has no LSP/DAP pairing and is gated by tests, not by the editor. Usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: triton
    lsp: ruff (host Python, per Python guide); none catalogued for the Triton DSL
    formatter: ruff-format (host Python, per Python guide)
    dap: debugpy (host Python only); none for device code
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Triton

## Purpose

Apply the Owner's Tiger Style standard to Triton kernels. Priority order, always:
**Safety > Performance > Developer Experience.** Triton code lives inside
Python: the host side inherits the Python guide
([local-tiger-style-python](../local-tiger-style-python/SKILL.md)) in full, and
device behaviour inherits the determinism and ownership discipline of the CUDA
guide ([local-tiger-style-cuda](../local-tiger-style-cuda/SKILL.md)). This skill
governs what Triton itself changes. The full guide lives in
[references/TIGER_STYLE_TRITON.md](references/TIGER_STYLE_TRITON.md); this file
is the operational core. When the two disagree, the full guide wins.

## Estate Ground Truth (verified on primo, 2026-11-26)

- **torch 2.15.0 + triton 3.9.0** import cleanly under Python 3.14.10; torch is
  built against CUDA 13.4 and reports CUDA available. Triton ships *with* the
  torch build — there is no separate Triton pin, and upgrading one without
  re-gating the other is a defect.
- Two GPUs, two binding constraints: **RTX 4070 Laptop GPU, 8 GB, sm_89 (Ada)**
  — always on the bus; **RTX A6000, 46 GB, sm_86 (Ampere)** — an eGPU that
  **can be absent from the bus** after a reboot. Code selects a device by
  name/capability and fails loudly on a missing expected device; it never
  silently falls back.
- **Enumeration order is not stable ground truth:** `nvidia-smi -L` lists the
  4070 as GPU 0 and the A6000 as GPU 1, while torch's capability list returns
  (8, 6) — the A6000 — at index 0. Never write a launcher that assumes an index
  means a card; resolve the device explicitly and record which card a
  measurement ran on.
- **Rose-only serving rule:** Triton serves rose's stack — serving support
  kernels, SFT/training utilities, inference experiments. It never becomes a
  side path around rose (no llama-server-shaped serving experiment with Triton
  kernels bolted on).
- **Primo heavy-compute policy:** one heavy GPU job at a time, good-neighbour
  headroom (≥4/16 CPU threads and 16 GiB RAM left free), A6000 preferred for
  heavy work, 4070 when the eGPU is unavailable. A tuning sweep is a heavy job.

## Workflow

1. Declare the profile up front: torch + Triton versions, target device(s) by
   name and compute capability, the element-count and memory bounds (checked
   against the 4070's 8 GB for dual-target work), and each kernel's
   determinism class (see Operating Rules).
2. Write or update the **PyTorch reference implementation first**. The
   reference is the spec: it lives in-tree beside the kernel, in plain PyTorch,
   and the kernel is correct exactly when it matches the reference inside the
   stated tolerance.
3. Write the kernel contract (below) before the kernel body, then the host
   launcher that validates shapes, dtypes, and bounds *before* launch — device
   code cannot reject bad input, so the host does.
4. Run the test split: half reference-parity validation, half adversarial
   (non-power-of-two sizes, empty tensors, dtype traps, index-overflow shapes,
   tf32 drift cases). A kernel is not done until both halves pass on the named
   target device.
5. Freeze the production configuration (see Autotune) and record the measured
   time and peak memory next to the kernel, with the device named. An
   unmeasured performance claim is not a claim.

## Operating Rules

- **Contracts first.** Every `@triton.jit` kernel carries a contract block (docstring or comment
  directly above it) stating: each pointer's dtype and the shape/extent it must cover; every
  `constexpr` parameter and what it bounds; the grid derivation; the masking rule at every edge;
  the determinism class; and the tolerance against the PyTorch reference, with units (atol/rtol
  and the accumulation dtype).
- **Constexpr means contract.** Block sizes (`BLOCK_M`,
  `BLOCK_N`, `BLOCK_K`, …), `num_warps`, and `num_stages` are named `UPPER_SNAKE_CASE` constexpr
  parameters, never literals buried in a kernel body and never values a caller picks casually.
  Changing one changes tile shape, reduction order, and therefore result bits — it is a contract
  change and re-runs the parity suite.
- **No hidden specialization.** Triton silently
  specializes a kernel on integer arguments that equal 1 and on pointer/argument divisibility by
  16, producing a different binary for the same source. The contract states the alignment and
  divisibility the kernel assumes; the host launcher checks them and raises before launch rather
  than letting a silently different specialization handle an unaligned view.
- **Masking
  discipline.** Every load or store that can touch an edge is masked, with the `other=` fill
  value stated. An unmasked edge access is permitted only when a constexpr contract guarantees
  the extent is an exact multiple of the block — and the host launcher asserts that guarantee.
  "The size happens to divide today" is not a guarantee.
- **Grid bounds are named.** Grid
  dimensions derive from named constants via ceiling division shown in the launcher; the total
  program count is bounded and stated. Remember the hardware grid limits (y/z ≤ 65535) when a
  derivation maps an axis to grid y/z.
- **Index width is a contract.** Offsets built from
  `tl.program_id` and `tl.arange` are int32 by default: a tensor past 2³¹ elements overflows
  silently. Every kernel states its element-count bound; kernels that may exceed int32 range
  cast offsets to int64 deliberately and name the performance cost. The bound is checked on the
  host before launch.
- **Autotune is bounded work, or it does not ship.** The config space is
  an enumerated, named list in the source — its size is stated and small. Tuning keys
  (`key=[...]`) name exactly the arguments that trigger re-tuning. Tuning runs are offline
  events with their results recorded; the Triton cache directory is pinned per project
  (`TRITON_CACHE_DIR`), never ambient home-directory state. **Production and serving paths use a
  frozen config**: the chosen configuration is passed explicitly, warmed once at startup, and
  never re-tuned per request. Autotune-at-import in a serving path is a defect — import must not
  launch kernels (the Python guide's import rule), and a serving process must not discover its
  kernel configuration under load.
- **Determinism.** `tl.atomic_add` on floats sums in arrival
  order and is **not bitwise reproducible**. Kernels whose output feeds gate evidence, a frozen
  artifact, or a regression comparison are banned from float atomics outright — use a
  fixed-shape block reduction (`tl.sum` over a named block is deterministic *for a frozen
  config*) or a two-pass partial-sums scheme reduced in index order. Reproducibility is
  config-relative: same input + same frozen config + same device = same bits; a config change is
  a result change and is recorded as one. Tolerance-bounded training kernels may use float
  atomics only with the tolerance and reason recorded at the launch site.
- **Precision flags
  are per-kernel contract.** `tl.dot`'s precision behaviour (`input_precision` in current Triton
  — `"ieee"`, `"tf32"`, `"tf32x3"`; the older `allow_tf32` spelling in legacy code) is stated
  for every `tl.dot` call site. Gate and evidence paths use `"ieee"` unless the recorded
  tolerance explicitly admits TF32; TF32 on fp32 inputs is a numerics change, never a default by
  accident of hardware generation (the A6000 and 4070 both have TF32 tensor cores, so the
  accident is available on every estate card). Accumulation dtype is named per kernel (fp32
  accumulation for fp16/bf16 inputs is the default; deviations recorded).
- **The reference is
  the spec.** No kernel ships without its PyTorch reference in-tree and a parity test naming the
  tolerance. When kernel and reference disagree outside tolerance, the kernel is wrong until
  proven otherwise — "the kernel is faster *and* different" is a defect report, not a result. -
  **Host side is Python-guide code.** Launchers are typed, bounded, and raise precise domain
  exceptions on contract violations before any launch. Kernel launches are asynchronous: an
  error surfaces at the next synchronization, so tests synchronize and check at named points
  instead of assuming a quiet launch means success.
- **Streams and devices are explicit.** A
  launcher states its device and runs under a named torch stream context where ordering matters;
  it does not rely on "the current device" set by an unrelated caller. Cross-stream ordering
  goes through events or stream contexts, never timing.
- **Names:** kernels are `snake_case`
  verbs naming the operation and shape (`fused_rmsnorm_rows`), launchers share the name without
  the kernel's leading underscore convention kept consistent per module; constexpr parameters
  and bounds are `UPPER_SNAKE_CASE` with units where a unit exists (`ELEMENT_COUNT_MAX`,
  `BLOCK_N`).

## Output Contract

Triton you produce for the Owner must: carry a contract block per kernel
(constexpr bounds, pointer dtypes, masking rule, determinism class,
tolerance with units), validate every launch on the host before it
happens, mask every edge access not covered by a checked constexpr
guarantee, state an element-count bound that respects the index-width
contract, ship with its PyTorch reference and a passing half-validation
/ half-adversarial parity suite on the named device, use frozen
configs in any production or serving path, keep gate paths free of
float atomics and unstated TF32, and follow the Python guide on the
host side throughout.

## Review Checklist

- [ ] Profile declared: torch + Triton versions, device(s) by name/capability, memory bound vs the 8 GB card, determinism class per kernel.
- [ ] PyTorch reference in-tree beside the kernel; parity test names tolerance (atol/rtol + accumulation dtype).
- [ ] Contract block per kernel: pointer dtypes/extents, constexpr parameters, grid derivation, masking rule, `other=` fills.
- [ ] No unmasked edge access without a host-asserted constexpr guarantee; alignment/divisibility assumptions stated and checked.
- [ ] Element-count bound stated; int64 offsets used deliberately (cost named) wherever int32 could overflow.
- [ ] Autotune config list enumerated and small, keys named, cache dir pinned; production/serving paths use a frozen, explicitly passed config; no autotune-at-import.
- [ ] No float `tl.atomic_add` on gate/evidence paths; `tl.dot` precision flag stated at every call site; TF32 admitted only by a recorded tolerance.
- [ ] Host launcher validates shapes/dtypes/bounds and raises before launch; tests synchronize at named points.
- [ ] Device resolved by name/capability, never by assumed enumeration index; measurements record the card they ran on.
- [ ] Test split present: parity cases + adversarial cases (non-power-of-two, empty, size-1, dtype traps, overflow shapes, tf32 drift).
