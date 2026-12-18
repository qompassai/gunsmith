---
name: local-nemo-rl-auto-research
description: Run an autonomous research loop (hypothesis, experiment, measure, keep-or-revert) under hard bounds — fixed budget, frozen evaluation, one change per iteration, and a complete iteration ledger. Use for self-directed tuning or architecture exploration in estate training/eval work.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nemo-rl-auto-research` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Loop discipline re-authored with estate bounds. -->

# Bounded auto-research

An autonomous loop without bounds is a budget fire with good PR. The bounds are the skill:

## Fixed before the loop starts

- **Budget**: iterations, wall-clock, and GPU-hours — whichever hits first stops the loop.
- **Frozen evaluation**: the metric and eval set the loop optimises, hashed and unchangeable by the loop. A loop that can edit its own eval will, eventually, edit its own eval.
- **Search space**: the named variables and their ranges. Anything outside is a new commission, not an iteration.
- **Keep rule**: the statistical bar a change must clear to be kept (e.g. the two-standard-error rule in `accuracy-gate-two-sigma`), stated before iteration 1.

## Iteration discipline

One change per iteration, hypothesised in the ledger before it runs ("raising X should improve Y because Z"). Measure, apply the keep rule mechanically, revert if it fails. The ledger is append-only: hypothesis, change, result, decision, for every iteration including the embarrassing ones — a ledger that only shows wins is marketing.

## Stop and report

At budget end or when the keep rule rejects N consecutive iterations (N fixed in advance): stop, and report the best configuration, its measured margin over the starting point with uncertainty, the full ledger path, and the failure classes encountered. The loop never extends its own budget, widens its own search space, or promotes its result past the normal gates — landing still goes through human review and the estate's per-push discipline.
