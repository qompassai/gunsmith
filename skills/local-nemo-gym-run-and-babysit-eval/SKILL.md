---
name: local-nemo-gym-run-and-babysit-eval
description: Run a long evaluation as a babysat job — launched under a record, watched on a cadence with explicit health checks, and harvested into a complete results record — rather than fired and forgotten. Use for estate evals expected to run longer than ~15 minutes.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `nemo-gym-run-and-babysit-eval` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored for local estate execution. Deliberately NOT carried over from the source: its Slurm submission machinery, its `curl … | sh` uv bootstrap, and its credential forwarding via environment passthrough — credentials on primo live in the pass store and are never forwarded into job environments by default. -->

# Babysat eval runs

## Launch (under the launch gate)

The run starts only with a record (see `launch-gate-record-first`): eval set frozen and hashed, model/config pinned, expected duration and first-progress deadline stated, log and results paths fixed.

## Babysit cadence

Check on a stated cadence (not continuously, not never): process alive; progress counter advancing (tasks completed vs total); error rate within the expected band; resource use sane (GPU memory, disk for traces). Each check is one line in the record: time, progress, verdict (healthy / degraded / dead). Two consecutive degraded checks or one dead check triggers the failure classification (infra vs program) before any restart decision.

## Harvest

At completion — success or failure — harvest everything into the results record: full per-task outputs, the babysit log, environment state, and the analysis (see `eval-results-analysis`). A run whose outputs live only in a temp directory that a later cleanup removes is a run that didn't happen. Partial results from a failed run are harvested too and labelled partial; they are evidence, not waste.

## Rules

- Never resubmit a failed eval unchanged and call it a retry strategy; the record states what changed and why.
- Cancellation uses the runner's exact-handle cancel (`local-venv-job-runner`), never pattern kills.
