---
name: local-tao-validate-recipe-transfer
description: Validate that a training recipe, config, or tuned setup transferred from one model, dataset, or machine still means what it meant at the source — reproduce the source checkpoint's behaviour first, check split leakage by perceptual hash, and report the domain gap before training anything. Use whenever a recipe is ported across models, datasets, or hardware in estate training work.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `tao-validate-recipe-transfer` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored; no TAO code or containers. -->

# Recipe transfer validation

A transferred recipe fails silently in three places: the checkpoint doesn't behave as it did at the source, the data splits leak, and the new domain differs from the old in ways the recipe assumed away. Gate all three, in this order, before any training run.

## Phase A — reproduction gate

Run the *source* recipe against the *source* checkpoint on a fixed probe set in the new environment. Compare against the source environment's recorded outputs (metrics or raw predictions). Divergence here is an environment/porting defect, not a training result — stop and fix it before proceeding. No Phase A pass, no transfer claim.

## Leakage check

Perceptual-hash the train and eval splits (and any fine-tune set) and intersect the hash sets, including near-duplicate thresholds stated in advance. Exact-hash-only checks miss resized/recompressed copies, which are the usual leak. Any intersection is reported with counts and examples; "we split randomly" is not a leakage check.

## Domain-gap report

Diff source vs target on the axes the recipe depends on: input statistics, label distribution, sequence/image geometry, class balance. Bucket every recipe field into: carried unchanged (and why that's safe), adapted (old → new, with reason), or dropped. The report is a file in the task record.

## Verification ladder

Reproduction (Phase A) → small-budget run on target data → full run. Each rung's evidence is recorded before the next is authorised; skipping rungs is a decision the record names, not a default.
