---
name: local-nemo-gym-analyzing-results
description: Analyse a completed model/agent evaluation run into decisions — per-task and per-slice breakdowns, failure clustering, and comparisons against the baseline run — instead of reporting a single aggregate score. Use after any estate eval (phlow workflows, Clef, trial bars) produces results.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nemo-gym-analyzing-results` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored tool-agnostically. -->

# Eval results analysis

An aggregate score is where understanding goes to die. Analyse in this order:

1. **Per-task table.** Every task's score, both arms (candidate vs baseline) where a comparison exists. Sort by delta, worst first — the regressions are the news.
2. **Slice by structure.** Group by the axes the work itself has (task family, difficulty, input length, tool use). A flat average hides a broken slice behind ten healthy ones.
3. **Cluster the failures.** Read the actual failing transcripts/outputs and name the failure classes (the estate names failure classes in advance for new work; for analysis, cluster first, then check the clusters against the pre-named classes and report both). Count per class; the largest class is the next fix.
4. **Check the harness before the model.** Score anomalies that correlate with infrastructure (timeouts, truncation, environment errors) are harness results, not model results — separate them before concluding anything (see the infra-vs-program classification in `launch-gate-record-first`).
5. **Write the decision-shaped summary.** What improved, what regressed, what is noise (with the spread that makes it noise), and the single next action the evidence supports. Raw result files are cited, not pasted.
