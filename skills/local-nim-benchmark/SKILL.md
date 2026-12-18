---
name: local-nim-benchmark
description: Plan and run a benchmark of an estate-served model (Clef, rose, llama-class servers) under an approval-gated plan, reporting results as ranges with uncertainty — never point numbers. Use before any serving performance claim, comparison, or capacity decision.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nim-benchmark` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored for estate serving stacks; NIM itself is not adopted. -->

# Serving benchmark: plan, approve, measure, report ranges

## 1. Plan (written, approved before anything runs)

The plan names: the exact server build/config under test; the workload (request mix, prompt/output length distributions, concurrency ladder); the metrics (TTFT, inter-token latency, throughput, error rate) and how each is computed; warm-up and measurement windows; the hardware and its current state (which card, what else is running — on primo, broker contention is part of the environment and is recorded, not hidden). No benchmark runs before the plan is approved by the task owner.

## 2. Measure

- One configuration per run; a run that changes two things measures neither.
- Repeat each cell enough times to state spread; discard warm-up by the plan's rule, not by eye.
- Record raw traces, not just summaries — summaries cannot be re-cut later.

## 3. Report

Results are ranges (median with a 95% interval or min–max across repeats), never a single best number. Every comparison states both configurations in full and the environment delta between runs. A result without its plan and raw traces attached is an anecdote and is labelled as one.

## Primo notes

Pin and name the card (A6000 vs 4070 Laptop differ by ~6× memory); state the device-order rule in force for the run (torch default vs `CUDA_DEVICE_ORDER=PCI_BUS_ID`) since it decides which physical card a "cuda:0" result describes.
