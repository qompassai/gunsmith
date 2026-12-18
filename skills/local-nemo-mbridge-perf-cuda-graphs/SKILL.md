---
name: local-nemo-mbridge-perf-cuda-graphs
description: Adopt CUDA graphs in a PyTorch workload only with evidence — capture discipline (static shapes, static buffers, warm-up, stream rules) and a measured eager-vs-graphed comparison on the real workload, because captured graphs can replay slower than eager. Use when kernel-launch overhead is a measured bottleneck.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nemo-mbridge-perf-cuda-graphs` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored framework-agnostically. -->

# CUDA graphs: measure, never assume

CUDA graphs remove launch overhead. They also freeze shapes and addresses, complicate memory, and — documented in the source material's own measurements — can replay *slower* than eager (42.00 s vs 41.36 s in their case). Adoption is a measurement result, not a default.

## Preconditions (all must hold)

- Static input shapes and static buffer addresses across replays; dynamic-shape work needs padding/bucketing first, which is its own change with its own measurement.
- No host-side data-dependent control flow inside the captured region.
- Warm-up runs on a side stream before capture; capture itself on a non-default stream per the framework rules.
- RNG and in-place updates inside the graph are understood and handled explicitly.

## Procedure

1. Profile first: graphs only pay when launch overhead is a measured share of step time. If the workload is kernel-bound, stop — graphs are not the fix.
2. Capture the smallest useful region; keep the rest eager.
3. Measure eager vs graphed on the real workload over a real step count (≥50 steps), same everything else (the one-variable rule). Record both numbers.
4. Adopt only if graphed wins beyond noise. If it loses, the record says so and the graph code does not land "for later" — dead perf machinery is a maintenance tax.
5. Re-verify on driver/framework upgrades: capture behaviour is version-sensitive, and a silently broken capture is a correctness bug, not a perf bug.

## Primo notes

Measure on the card the workload actually runs on; launch overhead ratios differ between the A6000 and the 4070, and a graph win on one does not transfer by assertion to the other.
