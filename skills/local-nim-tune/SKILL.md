---
name: local-nim-tune
description: Tune an estate serving configuration (Clef, rose, inference servers) as a disciplined campaign — one variable at a time, with proof the change actually engaged, measured against a frozen baseline. Use when a serving knob (batching, cache, precision, scheduling) is being adjusted for performance.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nim-tune` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored for estate serving stacks. -->

# Serving tuning: one variable, proven engagement

## The campaign shape

1. **Freeze the baseline.** Record the full starting configuration and its benchmark (run under `serving-benchmark-plan`: ranges, raw traces). Tuning without a frozen baseline is wandering.
2. **One variable per step.** Name the single knob, the hypothesised mechanism ("larger max batch should raise throughput until the 8 GB card saturates"), and the predicted direction before touching it.
3. **Prove engagement.** After changing the knob, produce evidence it took effect — a log line, a config read-back, a behaviour change in a probe request. A surprising share of tuning failures are changes that never engaged (wrong file, cached config, overridden env). No engagement proof, no measurement.
4. **Measure and decide.** Same workload as baseline. Keep, revert, or branch — recorded with numbers. Two-variable interactions are tested only after both singles are measured.

## Rules

- The campaign record is a table: step, variable, old→new, engagement evidence, result range, decision. It lives in the task record, not in chat.
- Stop conditions are set in advance (budget of steps, target metric, or a regression floor on a guard metric such as error rate or p95 latency). Hitting a stop condition ends the campaign with a report, not with one more idea.
- A tuned configuration is a candidate until it survives the accuracy/quality gate for its workload; speed bought with silent quality loss is a regression.
