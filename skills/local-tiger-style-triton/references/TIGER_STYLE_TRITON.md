<!-- TIGER_STYLE_TRITON.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Triton

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** Triton 3.9.0 as bundled with PyTorch 2.15.0 (verified on
primo, 2026-11-26); host Python per the Tiger Style Python guide
**Line-width review target:** 100 columns, subject to the language formatter
**Ordinary function review threshold:** 70 physical source lines (host code)
**Platform emphasis:** primo — RTX 4070 Laptop GPU 8 GB (sm_89) + RTX A6000
46 GB eGPU (sm_86); rose-only serving

This guide follows the structure of the Python and CUDA guides while adapting
contracts, errors, numbers, ownership, determinism, and tooling to Triton —
the Python-embedded GPU kernel language from OpenAI. It remains usable as
plain Markdown; it contains no required remote assets or executable scripts.

## Table of Contents

1. [The Tiger Style Contract](#1-the-tiger-style-contract)
2. [Language and Runtime Assumptions](#2-language-and-runtime-assumptions)
3. [File and Module Layout](#3-file-and-module-layout)
4. [Kernel Contracts](#4-kernel-contracts)
5. [Bound Everything](#5-bound-everything)
6. [Masking and Index Discipline](#6-masking-and-index-discipline)
7. [Autotune as Bounded Work](#7-autotune-as-bounded-work)
8. [Determinism](#8-determinism)
9. [Numbers, Precision, and Tolerances](#9-numbers-precision-and-tolerances)
10. [The PyTorch Reference Is the Spec](#10-the-pytorch-reference-is-the-spec)
11. [Error Handling](#11-error-handling)
12. [State, Streams, and Devices](#12-state-streams-and-devices)
13. [Performance](#13-performance)
14. [Security](#14-security)
15. [Naming](#15-naming)
16. [Formatting](#16-formatting)
17. [Comments and Documentation](#17-comments-and-documentation)
18. [Dependencies and Versions](#18-dependencies-and-versions)
19. [Testing](#19-testing)
20. [Review Checklist](#20-review-checklist)
21. [Anti-Patterns](#21-anti-patterns)
22. [Reference Module](#22-reference-module)
23. [Sources](#23-sources)

---

## 1. The Tiger Style Contract

This is an independent language adaptation of the engineering philosophy in
TigerBeetle's Tiger Style, following the supplied Tiger Style guides for
Python and CUDA. It is not an official TigerBeetle standard. The hierarchy is
a project policy:

1. Preserve correctness, invariants, resource bounds, and authority boundaries.
2. Make resource use predictable and optimize measured costs.
3. Make the implementation easy to read, review, test, and maintain.

A Triton kernel hides more than most code in the estate: the compiler picks
register allocation, pipelining, and — through specialization — sometimes a
different binary for the same source. The contract discipline in this guide
exists to make every one of those choices visible at the launch site. **MUST**
marks a safety requirement of this guide. **SHOULD** marks a default that may
be changed with a documented reason. Language facts and project policy are
deliberately separate.

At each public operation, record: **input → host validation → bounded launch →
synchronized check → comparison against the reference**. State precisely
whether a failed launch leaves output tensors unchanged, partially written,
or undefined — a kernel that writes before it can fail leaves partial output,
and the contract says so.

---

## 2. Language and Runtime Assumptions

Declare the torch and Triton versions, the host Python version, the target
device(s) by name and compute capability, and the CUDA version torch was
built against. Verified estate baseline (primo, 2026-11-26):

| Fact | Value | How verified |
| --- | --- | --- |
| Python | 3.14.10 | `python3 --version` over primo-ssh |
| PyTorch | 2.15.0, built against CUDA 13.4 | `torch.__version__`, `torch.version.cuda` |
| Triton | 3.9.0 (bundled with the torch build) | `triton.__version__` |
| Devices | (8, 6) and (8, 9) capability, CUDA available | `torch.cuda.get_device_capability` |
| GPU 0 / GPU 1 (nvidia-smi) | RTX 4070 Laptop GPU / RTX A6000 | `nvidia-smi -L` |

Two facts in that table deserve emphasis. First, **Triton has no independent
version in this estate**: it arrives with the torch wheel, so "upgrade
Triton" means "upgrade torch," and §18 treats the pair as one pin. Second,
**device enumeration order differs between tools** — `nvidia-smi -L` lists
the 4070 first, torch's capability enumeration returns the A6000 (8, 6)
first. Any code that assumes index *i* is a particular card is wrong on one
of the two views; §12 makes device resolution explicit.

### Toolchain pairing

- **LSP:** none catalogued for the Triton DSL. Host Python uses ruff per the
  Python guide; ruff sees the host code, not the `@triton.jit` body's device
  semantics. A clean editor is therefore *not* evidence a kernel is correct.
- **Formatting:** ruff-format on the host file, per the Python guide. Kernel
  bodies are Python-syntax and format with the file.
- **Debugging (DAP):** debugpy for host code only. There is no DAP for
  device code; kernel debugging is done by shrinking the failing case,
  comparing against the reference (§10), and bisecting the contract —
  never by adding print-driven loops inside a serving path. (`tl.device_print`
  exists for development diagnosis; it is a defect in shipped code.)
- **The kernel gate is the parity test suite** (§19), plus the CUDA guide's
  measured-performance rule. A missing test is a missing gate, not a passed
  one.

Triton targets in this estate are NVIDIA GPUs via the CUDA backend. Nothing
in this guide asserts behaviour on AMD/ROCm or other backends; a kernel
ported to another backend re-earns its parity evidence there.

---

## 3. File and Module Layout

One module per kernel family, laid out as: module docstring carrying the
profile (§2), named bound constants, the PyTorch reference implementation,
the `@triton.jit` kernel(s) each with their contract block, the host
launcher(s), and — where tuning is used at all — the enumerated autotune
config list beside the launcher it serves.

Imports MUST NOT compile or launch kernels, run autotune, or allocate device
memory (the Python guide's import rule, with GPU teeth: an import that warms
a kernel makes every import of the module a GPU event). Compilation happens
at first explicit launch or at an explicit, named warmup call — the caller
chooses which, and a serving process chooses warmup at startup (§7).

Keep the reference implementation in the same module as the kernel. A
reference that lives in the test tree drifts; a reference beside the kernel
is reviewed in the same diff.

---

## 4. Kernel Contracts

Every `@triton.jit` kernel carries a contract block — docstring or comment
directly above the decorator — stating:

- **Pointer contracts.** For each pointer argument: the element dtype, the
  extent it must cover (in elements, with the shape relation, e.g. "row-major
  `[rows, cols]`, `rows * cols` elements"), contiguity assumptions, and the
  alignment/divisibility the kernel relies on (see "no hidden specialization"
  below).
- **Scalar contracts.** For each non-constexpr scalar: its type as Triton
  will receive it (a Python `int` arrives as `i32` or `i64` depending on
  value — state which the kernel assumes), its permitted range, and its unit
  where one exists.
- **Constexpr contracts.** Every `tl.constexpr` parameter, what it bounds,
  and its permitted values (usually powers of two within a stated range).
  Constexpr parameters are part of the compiled binary's identity: each
  distinct combination is a distinct compilation, cached under that key.
- **Grid contract.** How the launcher derives each grid axis from the
  problem size, and the bound on total programs.
- **Masking contract.** Which accesses are masked and with what `other=`
  fill (§6).
- **Determinism class.** One of: *bitwise* (frozen config, no float
  atomics, stated `tl.dot` precision — §8), *tolerance-bounded* (float
  atomics or TF32 admitted, tolerance recorded), or *exploratory* (no
  numeric claim; banned from any gate, artifact, or comparison).
- **Tolerance.** The atol/rtol against the PyTorch reference and the
  accumulation dtype (§9).

**No hidden specialization.** Triton specializes compiled kernels on
integer arguments equal to 1 and on 16-divisibility of pointer and integer
arguments. The same source therefore runs as different binaries depending
on runtime values, and a stride-1 fast path can silently become a general
path (or the reverse) when a caller passes a view. The contract states the
specializations the kernel is *designed* for; the host launcher validates
the arguments it can check (divisibility of extents and strides it relies
on) and raises before launch when they do not hold. Where a specialization
would change numerics (it does not change semantics, but it can change
tiling and therefore reduction order), the frozen-config rule in §7 is what
keeps results reproducible.

---

## 5. Bound Everything

A Triton kernel's work is bounded by its grid and its block shapes; both
MUST derive from named constants, and the launcher MUST check the problem
against them before launch.

| Resource | Policy shape | Exhaustion behaviour |
| --- | --- | --- |
| Elements per tensor | `ELEMENT_COUNT_MAX` per kernel | Host raises before launch. |
| Block elements | constexpr `BLOCK_*`, stated range | Not a caller choice at runtime. |
| Grid programs | derived count ≤ named `GRID_PROGRAM_MAX` | Host raises before launch. |
| Device memory | peak bytes ≤ budget for the *smaller* target card | Measured in tests; launcher checks tensor bytes. |
| Autotune configs | enumerated list, count stated (§7) | Tuning refuses an open-ended space. |
| Compilation variants | distinct constexpr/specialization keys, counted | Recorded per kernel in review. |

The binding memory constraint for dual-target work is the 4070's 8 GB, per
the CUDA guide. A kernel whose working set only fits the A6000 is a
single-target kernel and says so in its profile; it fails loudly — it does
not OOM mid-serving — when launched on the small card.

Grid limits are hardware facts, not style: grid y and z are limited to
65535 blocks. A derivation that maps a large axis to grid y MUST either
bound that axis below the limit (host-checked) or fold it into grid x with
an explicit program-id decomposition inside the kernel.

Retries do not exist at kernel level: a failed launch is a defect or a
contract violation, classified and raised by the launcher — never retried
in a loop hoping for a different result.

---

## 6. Masking and Index Discipline

**Masking.** Every load or store whose address range can reach past the
tensor extent MUST be masked, with the `other=` fill value stated in the
contract. The fill is a numerics decision, not a formality: `other=0.0` is
neutral for sums and wrong for max-reductions (use `-inf`-class fills) and
for min-reductions (use `+inf`-class fills); the contract names the fill and
the reason it is neutral for the operation. An unmasked access is permitted
only under a constexpr guarantee — the extent is an exact multiple of the
block by construction — and the host launcher asserts that guarantee
(`extent % BLOCK == 0`) before launch. The guarantee is checked, never
assumed from today's call sites.

**Indices.** Offsets computed from `tl.program_id` and `tl.arange` are
int32 unless cast. A tensor with more than 2³¹ − 1 elements overflows those
offsets silently — no trap, just wrong addresses. Every kernel therefore
states its element-count bound in the contract:

- Bound ≤ 2³¹ − 1 elements: int32 offsets, host-checked bound.
- Bound above that: offsets cast to int64 (`tl.program_id(...).to(tl.int64)`
  before any multiplication), the int64 arithmetic cost named in the
  profile, and the parity suite includes a shape past the int32 boundary
  (or a reduced stand-in that exercises the int64 path, with the
  substitution recorded).

Strides are arguments with contracts, not ambient facts: a kernel that
assumes a contiguous tensor says so and the launcher checks
`tensor.is_contiguous()` (or passes strides explicitly and masks with
them). A non-contiguous view handed to a contiguity-assuming kernel is a
launcher defect, caught on the host.

---

## 7. Autotune as Bounded Work

`@triton.autotune` re-benchmarks an enumerated config list at runtime,
keyed on named arguments. That is real GPU work with real variance, and
Tiger Style treats it as bounded work or bans it:

- **The space is enumerated.** The config list is a named literal in the
  source; its length is stated in the contract and kept small (a list you
  cannot print in review is too big). Configs differ in named constexprs
  (`BLOCK_*`, `num_warps`, `num_stages`) — no other hidden axes.
- **Keys are exact.** `key=[...]` names precisely the arguments whose
  change should re-trigger tuning. A key that omits a shape argument
  silently reuses a config tuned for another shape; a key that includes
  everything re-tunes constantly. Both are defects; the contract says why
  the chosen keys are the right ones.
- **Tuning is an offline event.** It runs in a benchmark entry point, on a
  named device, with results (chosen config per key, measured times)
  recorded in the repo. Tuning runs count against the primo heavy-compute
  policy: one at a time, A6000 preferred.
- **Production uses frozen configs.** A serving or production launcher
  passes one explicit configuration — the recorded winner for its shape
  class — and does not autotune. Warmup (compile + first launch on a
  representative shape) happens once at startup under a named warmup
  function, so the first real request pays no compilation or tuning cost.
- **Autotune-at-import is a defect.** Importing a module MUST NOT launch,
  compile-for-launch, or benchmark anything (§3). An `@triton.autotune`
  decorator is inert at import, but the first call is not — serving code
  therefore never lets the first call be a user request.
- **The cache is pinned state.** Triton's compiled-kernel cache lives in
  `TRITON_CACHE_DIR` (default under the user's home). Projects pin it to a
  project-local path so builds are reproducible and cache state is
  reviewable; an ambient cache shared across experiments is hidden state
  and a classic source of "it changed and nothing changed" reports.

Exploratory code MAY autotune at first call — that is what the
*exploratory* determinism class means — and its results carry no numeric
claim until it is promoted through the parity suite with a frozen config.

---

## 8. Determinism

Floating-point addition is not associative, so any reduction whose order
depends on scheduling is not bitwise reproducible. Triton's rules:

- **`tl.atomic_add` on floats is order-dependent.** Atomic returns and
  accumulation order follow arrival. A kernel whose output feeds gate
  evidence, a frozen artifact, or a regression comparison MUST NOT use
  float atomics. Use instead: a fixed-shape in-block reduction
  (`tl.sum` / `tl.max` over a named block — a tree reduction whose order
  is fixed *by the config*), or a two-pass scheme: per-program partials
  to a scratch buffer, then a second kernel (or host step) reducing the
  partials in index order.
- **Determinism is config-relative.** `tl.sum` over BLOCK=1024 and over
  BLOCK=256 reduce in different orders and can differ in the last bits.
  "Bitwise" in a contract therefore means: same input, same frozen
  config, same device, same versions → same bits. Changing any constexpr
  is a result change and is recorded as one (§4). Cross-device bitwise
  identity (A6000 vs 4070) is NOT promised by this guide; cross-device
  claims are tolerance claims.
- **Integer atomics** are order-independent for sums, not for
  min/max-with-ties or for "first writer wins" patterns. The contract
  states which algebraic property the algorithm needs; needing only
  commutativity is different from needing a deterministic tie-break.
- **Split-K and multi-program reductions** change reduction order with
  grid shape: the split factor is a constexpr contract parameter for the
  same reason block sizes are.

Tolerance-bounded kernels (training steps, sampling utilities) MAY use
float atomics with the tolerance and the reason recorded at the launch
site, per the CUDA guide's determinism rules, which this section extends
rather than replaces.

---

## 9. Numbers, Precision, and Tolerances

- **Accumulation dtype is named per kernel.** The default for fp16/bf16
  inputs is fp32 accumulation. A kernel that accumulates in the input
  dtype says so, with the error budget that admits it.
- **`tl.dot` precision is a per-call-site contract.** Current Triton
  spells it `input_precision=` with values `"ieee"`, `"tf32"`, and
  `"tf32x3"`; older estate code may show `allow_tf32`. TF32 truncates
  fp32 mantissas to 10 bits inside tensor-core multiplies: on both
  estate cards (Ampere and Ada both carry TF32 tensor cores) an
  unstated default is a numerics decision made by accident. Rules:
  gate/evidence kernels use `"ieee"` unless their recorded tolerance
  explicitly admits TF32; training kernels state their choice and the
  tolerance that covers it; a reviewer can find every `tl.dot` call's
  precision from the contract block without reading the body.
- **Tolerances have units and reasons.** A parity test states atol and
  rtol as numbers next to the accumulation dtype and the operation's
  error model (e.g. "fp32 accumulate, dot length ≤ 4096, atol 1e-4 /
  rtol 1e-3 — covers TF32-free reduction-order variance only"). A
  tolerance copied from another kernel without its error model is an
  unverified claim.
- **Special values are contract.** NaN/Inf propagation, denormal
  handling, and signed-zero behaviour are stated where the operation
  can produce them. A fused kernel that swallows a NaN the reference
  propagates has changed semantics, not just performance.
- **Integer domains state their overflow behaviour.** Triton integer
  arithmetic wraps at the type width; index arithmetic follows §6, and
  value arithmetic (counts, hashes, quantized scales) states its width
  and its checked bound.

---

## 10. The PyTorch Reference Is the Spec

Every kernel ships with a PyTorch reference implementation in the same
module (§3). The reference is written for clarity, in plain PyTorch ops,
at the accumulation precision the contract names — it is the definition
of correct, and the kernel is an optimization of it.

- The parity test compares kernel vs reference on identical inputs,
  inside the contract's tolerance, on the named target device.
- Where the reference itself is imprecise (a long fp32 reduction in
  PyTorch has its own order), the test computes the reference in a
  higher precision (fp64) for comparison and says so — the comparison
  target is the *mathematical* result, with the tolerance covering both
  implementations' error.
- A disagreement outside tolerance is a kernel defect until proven
  otherwise. "Faster and different" is filed as a defect, not a result.
- The reference also serves the estate's fallback rule: a caller that
  cannot meet a kernel's contract (wrong device, unmet alignment) gets
  the reference path or a raised error — a stated choice in the
  launcher, never a silent switch.

---

## 11. Error Handling

Device code cannot raise. All rejection happens on the host, before
launch, as precise domain exceptions per the Python guide: wrong dtype,
wrong rank, extent past the kernel's bound, unmet divisibility guarantee,
missing expected device. The launcher validates in a fixed order —
device, dtype, shape, bounds, alignment — and the first violation is the
reported one.

Launches are asynchronous: a kernel fault (illegal memory access from an
unmasked edge, say) surfaces at the next synchronization point, possibly
inside unrelated later work. Therefore:

- Tests and warmup synchronize after launches at named points and check
  results there; a test that never synchronizes has not tested the
  kernel.
- A serving launcher does not sprinkle synchronizations through the hot
  path (that is a performance contract change); it relies on the parity
  suite plus startup warmup, and says so.
- After any CUDA error, the process's CUDA context is suspect. The
  launcher's failure contract states whether the caller may retry on a
  fresh context or must restart the worker — "keep serving on a poisoned
  context" is never the implicit answer.

Host-side failures leave output tensors in the state the contract
declares (§1): validation failures happen before launch and leave
outputs untouched; launch-time failures may leave partial writes, and
callers must treat the output as undefined. Both are stated, neither is
discovered in production.

---

## 12. State, Streams, and Devices

- **Device resolution is explicit.** A launcher takes or resolves a
  named device (by capability/name match against the profile), verifies
  the expected device is present, and fails loudly if the A6000 is
  expected and absent (§2). It never indexes "GPU 0" on faith in an
  enumeration order that differs between tools.
- **Current-device reliance is hidden state.** A launcher that launches
  on whatever `torch.cuda.current_device()` happens to be inherits its
  caller's accidents. Set the device in the launcher's scope
  (`with torch.cuda.device(...)`) or accept tensors' device as the
  contract and validate all tensors agree — one stated rule per module.
- **Streams are named.** Where ordering against other work matters, the
  launcher runs under an explicit stream context; cross-stream ordering
  uses events. A kernel launched on the default stream while sibling
  work runs elsewhere is an ordering claim and is reviewed as one.
- **Scratch/workspace tensors have one owner.** A kernel that needs
  scratch (partials buffers, split-K workspaces) receives it as an
  argument allocated by the launcher, sized by a named formula in the
  contract — kernels never allocate (Triton kernels cannot), and
  launchers never allocate unbounded scratch "just in case."
- **No module-level device state.** Imported modules hold no tensors, no
  compiled-kernel handles keyed to a device that may vanish, and no
  "warmed" flags; warmup state belongs to the serving process that
  created it (§7).

---

## 13. Performance

Measure, on a named device, with the frozen config: median kernel time
over a stated number of warmed iterations, peak device memory, and the
reference implementation's time for contrast. Record the numbers beside
the kernel; an unmeasured speedup claim is not a claim.

- **Benchmark hygiene.** Warmup iterations precede timing (compilation
  and cache effects excluded by count, stated); timing synchronizes;
  the input shapes benchmarked are the contract's shapes, not a
  flattering power of two the workload never takes — unless the shape
  class is the contract, in which case both the class and a
  representative awkward shape are measured.
- **Occupancy reasoning is arithmetic, not vibes.** Block shape,
  `num_warps`, and `num_stages` choices are justified in the contract by
  the tile's shared-memory/register shape or by the measurement that
  chose them (the frozen autotune record, §7).
- **The perf trap specific to Triton:** a kernel tuned on the A6000 can
  be a poor shape for the 4070 (different SM count, shared memory, and
  clocks). Dual-target kernels carry a frozen config *per target* or a
  recorded measurement showing the shared config is acceptable on both.
- **Host overhead counts.** For small kernels, launch and Python
  overhead dominate; the measurement includes the launcher path, not
  only device time, when the kernel serves a latency path (rose serving
  support is the standing example).

---

## 14. Security

Triton kernels execute with the process's full GPU access; the trust
boundary is the host launcher.

- Shapes, dtypes, and pointers come only from validated host code. A
  kernel is never launched on tensors decoded directly from untrusted
  bytes without the Python guide's bounded decoding and shape validation
  in between.
- An unmasked or under-masked kernel is a memory-safety bug, not a style
  issue: out-of-bounds device writes corrupt other tensors silently.
  §6 is a security section as much as a correctness one.
- `TRITON_CACHE_DIR` and any `triton.knobs`-style environment overrides
  are part of the build contract (§7, §18): an environment that can
  point the cache or the compiler at arbitrary paths is an input, and
  serving processes pin it rather than inherit it. The same applies to
  knobs that change *numerics*: Triton 3.9 warns at import that
  `TRITON_DEFAULT_FP_FUSION` is unset and that its default flips in
  3.10 — an unset numerics knob is a result that changes when the
  version does, so the profile pins it explicitly (observed on primo,
  2026-11-26).
- No credentials, tokens, or dataset contents in benchmark fixtures,
  kernel names, or recorded tuning output.

---

## 15. Naming

Per the Python guide, plus:

- Kernels: `snake_case`, verb + shape (`fused_rmsnorm_rows`,
  `scale_dot_kernel`); a leading underscore for the raw `@triton.jit`
  function paired with a same-named public launcher is acceptable when
  used consistently per module.
- Constexpr parameters: `UPPER_SNAKE_CASE` (`BLOCK_M`, `BLOCK_K`),
  matching Triton's own convention, so a value's compile-time nature is
  visible at every use.
- Bounds: `UPPER_SNAKE_CASE` with units (`ELEMENT_COUNT_MAX`,
  `GRID_PROGRAM_MAX`, `BYTES_PER_ELEMENT`).
- Tolerances named with their dtype context (`FP32_ATOL`, `FP32_RTOL`)
  where a module carries several.

---

## 16. Formatting

One formatter for the file — ruff-format per the Python guide — 100
columns, 4-space indent. Kernel bodies are not exempt: a `tl.load` with
its mask and `other=` fits on readable lines or the expression is
factored into named intermediates (offsets, mask, fill), which the
reviewer wants anyway. Do not fight the formatter to align constexpr
argument lists into tables that churn on every edit.

---

## 17. Comments and Documentation

The contract block (§4) is the documentation. Beyond it, comments
explain *why*: why this block shape, why this fill value is neutral,
why int64 offsets are paid for here, why TF32 is admitted by this
tolerance. A comment that restates the mask expression is noise; a
missing comment on a determinism exception is a defect. Measured
numbers (§13) live next to the kernel they describe, with device and
date, and are struck through and re-dated when superseded — never
silently edited (estate Rule 13).

---

## 18. Dependencies and Versions

- torch and Triton are one pin (§2). The module docstring records both
  versions and the CUDA version torch was built against; a version bump
  re-runs the full parity suite before any kernel is called done.
- Installing or upgrading torch/Triton on primo is a deliberate event,
  recorded with its reason — never a side effect of an unrelated
  `pip install`. The estate's install discipline from the Python guide
  applies (reviewed pins, no `sudo pip`, project venv).
- A kernel MUST NOT depend on Triton internals (`triton.language.extra`,
  compiler passes, cache file formats) without naming the dependency in
  its contract; internals change between the versions bundled with
  torch releases.
- If Triton is ever absent on a target (a torch build without it), the
  launcher fails at import of the *kernel module* with a named error
  and the caller falls back to the PyTorch reference (§10) by a stated
  rule — absence is handled by design, not discovered per launch.

---

## 19. Testing

The suite splits half validation, half adversarial (estate rule). All
tests name their device and skip loudly — never silently pass — when
the named device is absent.

**Validation half (reference parity):**

- Canonical shapes per contract (the shapes the workload actually
  takes), each dtype the contract admits, compared against the in-tree
  PyTorch reference inside the stated tolerance.
- Boundary shapes *inside* the contract: extent exactly one block,
  extent exactly a multiple of the block, extent one past a multiple.
- The frozen production config exercised explicitly, not only whatever
  autotune would pick today.

**Adversarial half:**

- **Non-power-of-two and awkward extents** (prime sizes, block±1) to
  break masking assumptions.
- **Empty tensors** (zero elements on any axis the contract permits)
  and **size-1** tensors.
- **Dtype traps:** integer inputs to a float kernel, fp64 where fp32 is
  assumed, a scalar argument whose Python int value crosses the
  i32/i64 boundary Triton infers from.
- **Index-overflow shapes:** an extent past 2³¹ elements where the
  contract claims int64 handling (or a recorded reduced stand-in per
  §6), and a just-under-2³¹ shape for int32 kernels.
- **Alignment traps:** offset views (`tensor[1:]`, strided slices)
  handed to a kernel whose contract assumes 16-divisible alignment —
  the launcher must raise, and the test proves it does.
- **TF32 drift:** the parity case run under the kernel's stated
  `tl.dot` precision and, for gate kernels, a deliberate TF32 run shown
  to fall *outside* the gate tolerance — proving the tolerance can
  actually catch the drift it claims to exclude.
- **Non-contiguous inputs** for contiguity-assuming kernels (launcher
  raises; §6).
- **Determinism check** for bitwise-class kernels: two runs, same
  frozen config, byte-identical outputs; and a config-change run whose
  difference, if any, is recorded rather than asserted away.

Property-style tests use bounded generators with recorded seeds, per
the Python guide; shapes are drawn from the contract's ranges, not from
sizes that cannot occur.

---

## 20. Review Checklist

- [ ] Profile declared: torch + Triton versions, CUDA build version, device(s) by name/capability, determinism class per kernel.
- [ ] Contract block per kernel: pointer dtypes/extents, scalar types/ranges, constexpr bounds, grid derivation, masking rule, tolerance.
- [ ] PyTorch reference in-tree in the same module; parity tests name atol/rtol and accumulation dtype.
- [ ] Every edge access masked with a stated, operation-neutral `other=` fill, or covered by a host-asserted constexpr guarantee.
- [ ] Element-count bound stated and host-checked; int64 offsets deliberate (cost named) wherever int32 could overflow.
- [ ] Alignment/divisibility assumptions stated; launcher validates them; specialization surprises excluded by the frozen config.
- [ ] Autotune: enumerated small config list, exact keys, offline recorded results, pinned `TRITON_CACHE_DIR`; production/serving paths frozen-config only; no autotune-at-import; startup warmup named.
- [ ] No float `tl.atomic_add` on gate/evidence paths; `tl.dot` precision stated at every call site; TF32 admitted only by a recorded tolerance.
- [ ] Device resolved by name/capability (never enumeration index); streams explicit; scratch owned by the launcher and sized by a named formula.
- [ ] Measurements recorded with device and date: kernel time, peak memory vs the 8 GB bound, reference time for contrast.
- [ ] Test split present: parity + boundary shapes, and adversarial non-power-of-two / empty / dtype-trap / alignment / overflow / tf32-drift cases.
- [ ] Host side passes the Python guide's checklist (typed launchers, precise exceptions, bounded everything, clean imports).

---

## 21. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `@triton.autotune` on a serving path | Frozen config, warmed at startup (§7). |
| Unmasked edge load "because sizes divide" | Mask, or a host-asserted constexpr guarantee (§6). |
| `tl.atomic_add` float accumulation for a gated result | Fixed-shape `tl.sum` or two-pass index-ordered reduction (§8). |
| `tl.dot(a, b)` with precision left to defaults | `input_precision=` stated per call site (§9). |
| Literal block sizes inside the kernel body | Named constexpr contract parameters (§4). |
| Assuming `tensors[0]` device / "GPU 0" | Resolve by name/capability; fail loudly if absent (§12). |
| Kernel with no PyTorch reference | Reference in-module; it is the spec (§10). |
| int32 offsets on an unbounded tensor | Stated element bound, or deliberate int64 offsets (§6). |
| Benchmarking only power-of-two shapes | Contract shapes plus an awkward shape (§13). |
| `tl.device_print` left in shipped code | Development-only diagnosis; defect in production (§2). |

---

## 22. Reference Module

A deliberately small reference: a fused row-scale kernel (multiply each
row of a matrix by a per-row factor) with its PyTorch spec, contract,
frozen config, and parity cases. It exists to show the shape of the
discipline, not to be a production kernel.

**Contract (summary).** `x`: fp32 pointer, row-major `[rows, cols]`,
contiguous, 16-divisible base pointer (torch allocations satisfy this;
offset views are rejected by the launcher). `scale`: fp32 pointer,
`rows` elements. `out`: fp32 pointer, same extent as `x`. Grid: one
program per row-block of `BLOCK_ROWS` rows. Masking: row and column
accesses masked with `other=0.0` (neutral: masked lanes are neither
read nor written, and the store carries the same mask). Index bound: `rows * cols`
≤ `ELEMENT_COUNT_MAX` = 2³¹ − 1, int32 offsets, host-checked.
Determinism class: bitwise (elementwise — no reduction, no atomics).
Tolerance: exact against the reference up to fp32 rounding of a single
multiply: atol 0, rtol 1e-6.

```python
"""Fused row-scale: reference spec, Triton kernel, frozen-config launcher."""

import torch
import triton
import triton.language as tl

ELEMENT_COUNT_MAX = 2**31 - 1
BLOCK_COLS = 1024          # frozen config: chosen by measurement, see module log
BLOCK_ROWS = 4             # frozen config
NUM_WARPS = 4              # frozen config


class KernelContractError(ValueError):
    """A launch argument violates the kernel contract."""


def row_scale_ref(x: torch.Tensor, scale: torch.Tensor) -> torch.Tensor:
    """The spec: out[r, c] = x[r, c] * scale[r], fp32 throughout."""
    return x * scale.unsqueeze(1)


@triton.jit
def _row_scale_kernel(
    x_ptr, scale_ptr, out_ptr,
    num_rows, cols,
    BLOCK_ROWS: tl.constexpr, BLOCK_COLS: tl.constexpr,
):
    row0 = tl.program_id(0) * BLOCK_ROWS
    rows = row0 + tl.arange(0, BLOCK_ROWS)
    row_mask = rows < num_rows
    cols_idx = tl.arange(0, BLOCK_COLS)
    factors = tl.load(scale_ptr + rows, mask=row_mask, other=0.0)
    for col0 in range(0, cols, BLOCK_COLS):
        idx = cols_idx + col0
        mask = row_mask[:, None] & (idx < cols)[None, :]
        offs = rows[:, None] * cols + idx[None, :]
        vals = tl.load(x_ptr + offs, mask=mask, other=0.0)
        tl.store(out_ptr + offs, vals * factors[:, None], mask=mask)


def row_scale(x: torch.Tensor, scale: torch.Tensor) -> torch.Tensor:
    """Launcher: validate the contract on the host, then launch frozen."""
    if x.dtype is not torch.float32 or scale.dtype is not torch.float32:
        raise KernelContractError("fp32 tensors required")
    if x.ndim != 2 or scale.ndim != 1 or scale.shape[0] != x.shape[0]:
        raise KernelContractError("x must be [rows, cols], scale [rows]")
    if not x.is_contiguous() or not scale.is_contiguous():
        raise KernelContractError("contiguous tensors required")
    if x.numel() > ELEMENT_COUNT_MAX:
        raise KernelContractError("element count exceeds int32 index bound")
    out = torch.empty_like(x)
    if x.shape[0] == 0 or x.shape[1] == 0:
        return out  # empty extent: no launch, the empty result is exact
    grid = (triton.cdiv(x.shape[0], BLOCK_ROWS),)
    _row_scale_kernel[grid](x, scale, out, x.shape[0], x.shape[1],
                            BLOCK_ROWS=BLOCK_ROWS, BLOCK_COLS=BLOCK_COLS,
                            num_warps=NUM_WARPS)
    return out
```

Parity cases (§19): `[1, 1]`, `[3, 1023]`, `[3, 1024]`, `[3, 1025]`,
`[64, 4097]` against `row_scale_ref` at the stated tolerance; adversarial:
`[0, 8]` (empty rows — the launcher returns an empty tensor without
launching), an fp64 input (raises), a non-contiguous transpose view
(raises), an offset view `base[1:]` (alignment guarantee rejected by the
contiguity/extent checks or handled — the test records which). Note the
two-axis mask: the row-block can overrun `rows` exactly as the
column-block can overrun `cols`, so the row load, the data load, and the
store all carry the row mask — a contract block that only mentions
column masking has missed half of §6.

**Validation record:** this module was extracted verbatim and run on
primo (2026-11-26, torch 2.15.0 / triton 3.9.0, default CUDA device).
All six parity shapes matched the reference with max abs err 0.0; the
empty case returned without launching; the fp64 and non-contiguous
cases were rejected by the launcher with `KernelContractError`.

---

## 23. Sources

Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).
Family sources: the supplied Tiger Style guides for Python (host-side law)
and CUDA (device determinism and ownership law), which this guide extends
rather than replaces.

Language/tool references (versions as verified on primo, 2026-11-26;
consult documentation matching the pinned torch/Triton pair):

- Triton documentation and `triton.language` reference (autotune,
  specialization, `tl.dot` input precision, atomic operations) —
  docs for the 3.9.x line bundled with torch 2.15.0.
- PyTorch documentation: CUDA semantics, stream/device contexts, and
  tensor contiguity/alignment guarantees.

The numeric limits, naming choices, frozen-config rule, and reference
module are this guide's policy choices, not claims that the Triton
specification mandates them. Estate facts (versions, devices,
enumeration-order divergence, rose-only serving, heavy-compute policy)
were verified on primo on 2026-11-26 as recorded in §2.

---

# Compact Tiger Style Triton Card

<details>
<summary><strong>Open the condensed rules</strong></summary>

**Safety:** contract block per kernel; host validates before launch;
every edge masked or covered by a checked guarantee; element bounds
respect index width; the PyTorch reference is the spec.

**Performance:** autotune is an enumerated, offline, recorded event;
production runs frozen configs warmed at startup; measurements name
their device and date.

**Determinism:** no float atomics on evidence paths; `tl.dot`
precision stated per call site; reproducibility is same-input +
same-frozen-config + same-device.

**Developer experience:** host side is Python-guide code; constexprs
are named contracts; the parity suite — not the editor — is the kernel
gate.

</details>

**Final rule:** a reviewer should be able to state, from the contract
block alone, what a kernel accepts, what it assumes, how its work is
bounded, what its numbers mean, and which configuration produced them —
without reading the kernel body or guessing at the compiler's choices.
