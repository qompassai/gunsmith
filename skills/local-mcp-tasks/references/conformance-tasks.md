# Tasks conformance mapping — the ten scenarios

Acceptance detail behind §5 of the body. Source: the
primary-source review of `modelcontextprotocol/conformance` and
`modelcontextprotocol/ext-tasks` recorded in the Apps skill's
`references/primary-sources.md` §§3 and 6.

## Status of the scenarios

All ten scenarios are dedicated Tasks scenarios in the
conformance repo's server tree. In the frozen 2026-07-28
requirement set they are `not_scored`/extension (SEP-1730:
protocol extensions are not required for any tier), pending
against the reference fixture. Per the family discipline,
`not_scored` changes *who scores the proof*, not *whether proof
exists*: the estate two-shape protocol proof (§5 item 2 of the
body) substitutes, and each scenario below names the part of
that proof — or of a future harness run — that covers it. A
lane's record states the disposition per scenario and never
claims an official suite run that did not happen (the suite's
harness speaks HTTP to a URL endpoint; estate servers are stdio
and era-guarded, so a suite run is a separate harness act).

## The ten, one by one

1. **`tasks-lifecycle`** — a task is created, walks its states,
   and reaches a terminal status with its result retrievable.
   Estate proof: the negotiated session's lifecycle walk.
2. **`tasks-capability-negotiation`** — task-shape appears only
   where the client declared the extension on the request.
   Estate proof: negotiated vs unnegotiated session split, plus
   the §3 byte-identical comparison.
3. **`tasks-wire-fields`** — the wire shapes (`CreateTaskResult`,
   `resultType: "task"`, `ttlMs`, `pollIntervalMs`) match the
   350-line schema. Estate proof: fixture assertions on the
   created task's fields; a schema-validation pass where the
   lane has one.
4. **`tasks-request-state-removal`** — per-request state is
   removed when its lifecycle ends; nothing leaks past the
   task's own retention. Estate proof: post-terminal and
   post-TTL probes in the adversarial half.
5. **`tasks-mrtr-input`** — a task pausing in `input_required`
   accepts further input and resumes. Estate proof: the
   `tasks/update` round-trip in the negotiated session.
6. **`tasks-request-headers`** — HTTP routing headers on task
   requests. Estate disposition: **not applicable to stdio
   servers**; binds the first HTTP-serving lane, which names it
   then. Recorded as N/A-with-reason, never silently skipped.
7. **`tasks-dispatch-and-envelope`** — task methods dispatch
   through the normal request envelope (and, in the estate, the
   era guard forwards them — §4 of the body). Estate proof:
   the scripted client drives the real binary, guard included.
8. **`tasks-status-notifications`** — transitions emit status
   notifications. Estate proof: the negotiated session records
   notifications received alongside its polls.
9. **`tasks-required-task-error`** — a request that requires
   the client capability, made without it, draws `-32021`.
   Estate proof: the adversarial half's missing-capability case.
10. **`tasks-mrtr-composition`** — MRTR input composes across
    multiple rounds without losing task identity or state.
    Estate proof: a two-round `input_required` fixture in the
    negotiated session (one round proves scenario 5; two prove
    composition).

## What substitutes, stated once

Until an estate server is task-shaped and an HTTP harness run
is commissioned as its own act, the estate proof above IS the
Tasks acceptance evidence, in the same posture as the Apps
two-session proof standing in for Apps' (nonexistent) scored
scenarios. The mapping is claimed as a mapping, not as a suite
run.
