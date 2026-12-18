---
name: local-nemo-mbridge-perf-memory-tuning
description: Diagnose and cure PyTorch GPU memory problems in order — allocator fragmentation first, then the real consumers — with each fix measured. Use for OOMs, creeping memory, and fit problems in estate training/inference on primo.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nemo-mbridge-perf-memory-tuning` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored framework-agnostically. -->

# PyTorch memory tuning

## First move (free, do it before anything else)

`PYTORCH_CUDA_ALLOC_CONF=expandable_segments:True` — a large share of OOMs are allocator fragmentation (reserved ≫ allocated), and this cures them at zero cost. Check the fragmentation signature first: if `memory_reserved` greatly exceeds `memory_allocated` at OOM, it was never a capacity problem.

## Then account, in order of size

1. Parameters (+ their dtype copies — a master-weights copy in mixed precision is a second model).
2. Optimizer state (Adam keeps two moments: 2× parameters in fp32 is the usual surprise).
3. Gradients.
4. Activations (batch × sequence × layers — the term that scales with the knobs people actually turn).
5. Workspace/fragmentation (cuBLAS workspaces, caching-allocator retention).

Use the profiler's memory timeline or `torch.cuda.memory_summary()` on the real job; do not tune against arithmetic alone — the arithmetic is how you check the measurement, not replace it.

## Cures, cheapest first

Allocator config → dtype discipline → activation checkpointing (trades compute) → batch/sequence reshape → CPU offloading (see `pytorch-cpu-offloading`) → parallelism/layout change. One cure at a time, measured (the tuning skeleton: freeze contract, one variable, ≥50-step validation), with freed GB and step-time cost both recorded.

## Primo notes

State the card for every number (A6000 vs 8 GB 4070). Watch for the other tenant: on shared primo, "memory grew" is sometimes another lane's job — check `nvidia-smi` attribution before tuning your own job for someone else's footprint.
