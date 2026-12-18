---
name: local-edge-llm-benchmark-accuracy
description: Gate a model or serving change on accuracy with a statistical no-regression rule — a change passes only if the measured drop is within two standard errors of the baseline on a frozen eval set. Use when quantising, swapping, or re-serving a model whose quality must not silently regress.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `edge-llm-benchmark-accuracy` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored for estate eval sets. -->

# Accuracy gating: the two-standard-error rule

## Setup

- Freeze the eval set before the change exists: fixed prompts/inputs, fixed scoring, held out from any tuning. Changing the eval set mid-comparison voids the comparison.
- Run the baseline on the frozen set and record per-item scores, not just the mean — the per-item record is what makes the statistics below possible.

## The rule

For the candidate: compute the mean score and the standard error of the baseline-vs-candidate difference (paired per item where the set allows pairing — it usually does, and pairing is far more sensitive than two independent means).

- **Pass**: the candidate's mean drop is smaller than two standard errors of the difference (i.e. indistinguishable from noise at roughly the 95% level), AND no pre-named guard slice (a task family, a language, a difficulty band) regresses beyond its own threshold.
- **Fail**: a drop at or beyond two standard errors, or a guard-slice breach. Near-threshold results get a rerun with more items before a decision — never a quieter threshold.
- Report effect size with the verdict: "−0.4 pp ± 0.9 pp (SE), pass" is a result; "about the same" is not.

## Estate notes

- This gate complements, never replaces, the Owner's eye/ear verdicts where the output is perceptual: a statistically clean audio or image change can still fail the Owner, and that failure governs.
- Pairs naturally with the quantisation trials (e.g. W4A8 vs FP8): the frozen set and the paired-difference rule are what turn "looks fine" into a number a ruling can rest on.
