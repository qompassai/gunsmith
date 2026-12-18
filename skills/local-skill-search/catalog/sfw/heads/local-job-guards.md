---
name: local-job-guards
description: >-
  Job guards for local-model work: the guard contract for any local-model
  job or queue dispatch, local-model staffing, and overnight runs on
  primo — heartbeat cadence into worker-watch, per-unit step and
  wall-clock budgets, the no-progress breaker (progress token unchanged
  across 3 checks), restart cap 2 from checkpoint, per-job timeboxes and
  queue hard stops, workdir disk caps, the endpoint circuit breaker
  (3 failed health checks), fail-closed trips with STATUS reasons, and
  checkpoint + idempotent resume. Codified from the proven
  night-20261116 queue (D-1667/D-1668/D-1669) with per-guard evidence
  verdicts; untested trip paths are labelled UNTESTED, never proven.
  Use whenever dispatching, staffing, briefing, or supervising a job
  that runs on local models (rose/phlow/gauntlet-style runners), a
  sequential overnight queue, or any long unattended local job.
license: Apache-2.0
content_label: sfw
---


# Job Guards — the guard layer for local-model jobs and queues

One job: every local-model job runs inside guards that bound its time,
its disk, its retries, and its failure blast radius — and prove their
state in a STATUS.md that worker-watch can read. A job without guards
is not dispatched; a guard trip is a normal, recorded outcome, never a
surprise and never a retry loop.

Origin: the five-job local-model overnight queue of 2026-11-16
(D-1667/D-1668), staffed in `~/workspace/night-20261116/STAFFING.md`,
run on primo under `guard.sh` + `run-queue.sh`, harvested and codified
under D-1669. Per-guard evidence verdicts — what tripped and worked,
what held untested, what misfired — are in
`references/EVIDENCE-20261116.md`. Read it before changing any number
below: numbers marked UNTESTED are design values, not proven ones.

## Sibling relationship

`local-primo-dispatch` is the dispatch skill: preflight, single-focus,
phase signalling, pickup confirmation for primo worker lanes. **This
skill is its guard layer** — the liveness, budget, breaker, and
checkpoint contract a dispatched job runs under, written for
local-model jobs and queues where `local-primo-dispatch`'s
cloud-worker assumptions do not hold (no lane to nudge, no pickup to
confirm; the STATUS file and the guards are the whole supervision
surface). Dispatch with `local-primo-dispatch`; guard with this skill.
(The primo-dispatch skill does not point back here yet — that edit is
the Owner's to make; this direction is stated here only.)

Not this skill: `local-agent-guardrails` (deterministic
catastrophic-command denylist — command safety, not job liveness) and
phlow's in-runtime budgets (iteration caps and decide() gates inside
the runtime — see the follow-on at the end).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-job-guards/SKILL.md (~3194 est. tokens)
- references/EVIDENCE-20261116.md — 9613 bytes
- references/guard.sh — 5273 bytes
- references/job-wrapper-template.sh — 2056 bytes
- references/run-queue.sh — 3992 bytes
