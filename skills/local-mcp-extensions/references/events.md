# Events — poll-mode only (estate posture)

This reference records an estate posture, not an adopted
extension: **event-shaped information in this estate is pulled,
not pushed.** No estate server operates a pushed event channel
as a mechanism beside its request/response surface, and none is
adopted by this skill.

## The posture

- Where a client needs to learn that something changed — task
  state, queue state, census drift — it polls the owning
  method on its own cadence (the Tasks discipline's
  `pollIntervalMs` is the family's worked example: the server
  states the cadence, the client polls no faster).
- Push-style notifications that already exist inside an adopted
  extension's spec (Tasks status notifications) remain what
  they are there: an enhancement over polling, never the only
  channel — the polled method must be able to reconstruct full
  state at any moment (the family's structural rule, stated for
  the Apps bridge and the Tasks lifecycle alike).

## Why poll-mode is the default

A pushed channel is a second state machine: subscription
lifecycle, delivery guarantees, reconnect semantics, and a
failure mode (silent non-delivery) that polling does not have.
Under the family's standing rule (body §4), replacing a poll
loop with a pushed channel is a **conversion**: it requires the
recorded trial-and-compare on the same workload first —
correctness, latency/round-trips (where push usually argues its
case), client-visible behaviour, and failure modes (where the
disconnect case is the one push must answer for). No such
comparison exists in the estate today, so poll-mode stands.

## Conformance

Nothing is adopted, so there is nothing to conformance-test,
and no scored scenarios exist for an estate events mechanism
(SEP-1730 covers protocol extensions; this posture is not one).
The record states this plainly rather than implying a proof.
If a future lane proposes an events mechanism, its record
carries the §4 comparison as the substitute evidence.
