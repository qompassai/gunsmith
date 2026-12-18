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
metadata:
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

## Trigger

Any of: dispatching or staffing a job that runs on local models
(rose-served models via phlow, gauntlet, or a scripted driver);
assembling a multi-job queue; an overnight or otherwise unattended
run; writing a BRIEF.md for any of these; reviewing why a local job
ran long, looped, or died silently.

## The guard contract

Numbers are the night-20261116 values — the ones that held. A brief
may tighten them; loosening one needs a stated reason in the brief.

| # | Guard | Contract | 2026-11-16 verdict |
|---|-------|----------|--------------------|
| 1 | Heartbeat | STATUS.md appended at least every **300 s** while working (spec ceiling 600 s); queued jobs get a `waiting` line every **600 s** from the driver | WORKED mid-run; FAILED at terminal states — see rule T below |
| 2 | Per-unit budget | One unit = one bounded piece of work (one model run, one batch, one build). Wall budget per unit stated in the brief (night values: 4500 s review target, 2700 s build/task/spec, 1200 s batch of 25, 900 s inventory, 2400 s floor). Exhaustion → unit marked **FAILED-BUDGET**, job advances, **never an in-place retry** | HELD — trip path UNTESTED (no unit reached its budget) |
| 3 | No-progress breaker | Progress token = hash(unit artifact stat + units.log tail) + child CPU ticks + /proc IO counters. Token unchanged across **3 successive checks** (poll **180 s** model-driven units, **60 s** otherwise) → kill the unit's process group, record reason, advance | HELD — never tripped, UNTESTED. Detects silence, not repetition: a streaming model advances IO |
| 4 | Restart cap | Driver restarts a failed job at most **2** times, from checkpoint; then the job stays **DOWN** and the queue advances | TRIPPED AND WORKED twice (gauntlet, fathom-ntr) |
| 5 | Timeboxes + hard stops | Per-job envelope (night: 10800 / 14400 / 7200 / 10800 / 7200 s) is a cap, not a reservation — later jobs get what remains; optional earlier per-job stop (gauntlet 05:00); queue-wide hard stop (07:00). **Last job yields first**: its envelope is clipped first | TRIPPED AND WORKED (envelope expiry ×3; final envelope clipped to 2416 s; queue complete 06:27) |
| 6 | Disk cap | Per-workdir cap in the brief (night: 500 / 8192 / 200 / 10240 / 200 MB), checked at job start and before every unit. Trip → STATUS reason, exit **77**, queue advances, no restart | HELD — never tripped, UNTESTED (all workdirs ended under cap) |
| 7 | Endpoint circuit breaker | Before each unit, health-check the endpoint (rose `127.0.0.1:11434`; Kev-serve `127.0.0.1:9931` where a job actually depends on it). **3 consecutive failed checks** → job pauses (heartbeats continue, pause + endpoint recorded in STATUS), recheck every 120 s, resume on recovery; still down at the job deadline → exit **78** | HELD — never tripped, UNTESTED (rose never failed a check; no job depended on Kev-serve) |
| 8 | Fail-closed trips | Every trip and failure: stop the unit, record the reason in STATUS, advance. No retry loops anywhere — not in wrappers, not in drivers, not in model prompts. A failed batch/unit is recorded as a null/failed result with its error kept, never silently dropped and never re-asked in a loop (parse discipline per D-1076: bounded re-ask at most, parser never loosened) | TRIPPED AND WORKED (setup fail, 24/24 unparseable batches nulled + advanced, per-target panic recorded + advanced, SKIPPED-NOT-FOUND) |
| 9 | Checkpoint + idempotent resume | Each job names its checkpoint artifact per unit (a findings file, a spec file, an outcomes row, a state.json next-index, an existing draft). A unit whose artifact exists is skipped on (re)start. Success is the **artifact's presence**, not the runner's exit code, when the runner's rc is unreliable | WORKED for successes (fathom-ntr restart skips ×4; gauntlet morning re-run). Proven gap: failed units leave no marker and are fully re-attempted on restart — for expensive units, record a failure marker and make the restart policy for it explicit in the brief |

**Rule T — terminal-state marker (new, from the night's one real
misfire).** Heartbeat age cannot distinguish DONE from stuck:
worker-watch flagged three *completed* jobs STALLED on 2026-11-16
because their heartbeats simply stopped, and the registry lines had to
be retired by hand. Therefore: every wrapper writes a final STATUS
line `STATUS: DONE — …` or `STATUS: DOWN — <reason>` on every exit
path (`hb_terminal` in `references/guard.sh`), and whoever verifies
completion retires the job's worker-watch registry line in the same
act. A job whose last STATUS line is a terminal marker is never a
takeover candidate.

**Cross-reference (2026-12-09, prevention item P-9):** brokered
GPU retry launchers fall under Rule T too — a wall-clock cap
beside the attempt cap, a terminal STATUS line on every exit
path, and an escalation note after ~100 broker refusals. The
launcher discipline of record lives in `local-serve-preflight`.

## The heartbeat / STATUS format worker-watch consumes

One append-only file per job: `<jobdir>/STATUS.md`. Every line is
`[YYYY-MM-DD HH:MM:SS TZ] <text>`. The vocabulary worker-watch and a
morning reader rely on — keep it exact:

- `waiting — queue position <i> of <n>; earlier jobs running` — driver
  waiter, every 600 s, for jobs not yet started. Watch reads this as
  WAITING, never STALLED.
- `starting — envelope <s>s, restart <k>` — driver, per attempt.
- `unit: <label>` — wrapper, at each unit start (also written to
  `<jobdir>/.unit`, which the heartbeat echoes).
- `alive — <label>` — heartbeat, every 300 s while the wrapper runs.
- `unit '<label>' exited rc=<n>` — per unit end.
- Trip lines, verbatim shapes: `FAILED-BUDGET: …`, `NO-PROGRESS
  BREAKER: …`, `DISK-GUARD TRIP: …`, `ENDPOINT BREAKER: …`,
  `endpoint <name> health check failed (<k>/3)`, `SETUP FAIL: …`,
  `SKIPPED-NOT-FOUND — …`, `restart <k>/2 from checkpoint`,
  `DOWN — restart cap (2) exhausted; stays down, queue advances`,
  `TIMEBOX EXPIRED — job ended by envelope; queue advances`.
- Terminal line, exactly once: `STATUS: DONE — …` or
  `STATUS: DOWN — …`.

Register every job in `~/workspace/primo-link/worker-watch.registry`
at dispatch time in the registry's own format
(`name|tmux_session|report_path|state_path|heartbeat_path`, heartbeat
path = the job's STATUS.md), and retire the line when completion is
verified. Registry removal happens only on DONE.

## The budget-table pattern

Every staffing record and every BRIEF.md carries the per-job table —
no job is briefed in prose alone (shape from STAFFING.md, 2026-11-16):

| Job | Unit | Per-unit budget | Max units | Timebox | Disk cap | Endpoint |
|---|---|---|---|---|---|---|
| _example_ | 1 model run / target | 4500 s | 3 targets | 10800 s | 500 MB | rose 11434 |

Plus the common-guards block, copied into each BRIEF.md with the
job's numbers filled in: heartbeat ≤300 s; no-progress = token
unchanged ×3 checks (poll stated); restart cap 2 from checkpoint;
endpoint breaker = 3 consecutive failed checks → pause, heartbeats
continue; every trip fail-closed (stop, record reason, advance).

## Wiring the guards into a brief and a queue

1. **Brief first.** The BRIEF.md states, per job: scope, output
   contract (draft/evidence class, where artifacts land), the budget
   table row, the checkpoint artifact per unit, the endpoint it
   depends on, and the common-guards block. Endpoint facts are probed,
   not assumed — the 2026-11-16 bloch job was re-routed at staffing
   because its briefed endpoint (Kev-4B) proved decision-only
   (`/v1/chat/completions` → 501).
2. **Wrapper per job** (`references/job-wrapper-template.sh`): sources
   `guard.sh`, starts the heartbeat, and per unit runs the sequence
   checkpoint-skip → `breaker` → `disk_guard` → `run_unit` → record
   outcome with reason. Wrappers exit 0 (done), 77 (disk), or 78
   (endpoint exhaustion); any other rc is a restartable failure.
   Python-driver jobs (batch/floor drivers) implement the same
   sequence inside the driver — per-unit budget as the request
   timeout, breaker before each unit — with the wrapper's own timeout
   as backstop (night values: 6900 s inside a 7200 s envelope).
3. **One driver for the queue** (`references/run-queue.sh`): strict
   sequence (one heavy job at a time), envelopes clipped to the
   global stop, per-job early stops, restart cap, exit-code contract,
   waiter for queued jobs' waiting lines, `queue.log` for every
   transition. Primo discipline from the night: `nice -n 10` on every
   wrapper; cargo builds take the night build lock
   (`flock ~/.local/share/pax/night-locks/build.lock`); shared
   endpoints are health-checked, never restarted.
4. **Recovery is a separate, bounded supervisor**, never a driver
   feature: the night's `recovery.sh` waited for queue drain, had a
   latest-phase-start (05:45) and a hard end (06:45), and stood down
   logged when the queue outlived it. Its stand-down worked; its
   re-run phases never fired — copy the bounds, mark the rest
   untested in your staffing record.
5. **Morning verification reads artifacts, not intentions**: queue.log
   transitions, each STATUS.md's terminal line, checkpoint artifacts,
   and workdir sizes. A job's own completion line is a claim — bloch's
   "600/933 candidates proposed" counted null proposals; STATUS.md
   showed the usable yield was 0. Report yield from the artifacts.

## Follow-on candidate (not part of this skill)

An **in-runtime repeat-call breaker** — a decide()-class check inside
phlow that kills a run repeating an identical tool call — is a
separate Owner decision and **no phlow code changes are authorized by
this skill**. Tonight's evidence, attached for that decision
(`references/EVIDENCE-20261116.md` §Follow-on): no unit was observed
repeating an identical call and the wrapper no-progress breaker never
fired; the night's phlow failures were size/parse-class (the
runtime.rs:1810 oversized-result panic, the 262,144 B file_read
refusal, rc=1 without findings). There is as yet no recorded loop
instance to gate the build on.
