---
name: local-live-measurement-gate
description: "Measure a risky change against the live system before it ships, then re-measure after. Use when shipping a config flip, a gate or threshold change, a rule or verdict-logic change, a filter, a migration, or a new default — any change whose failure mode is probabilistic rather than binary, where tests can pass while the change is wrong on real data. Assemble 10 to 20 real cases from the live surface, run the change in shadow or dry mode, record occurrence rates per failure class, ship only with the measured rates in the report, and re-measure on the same case set within a day of shipping. The live-measurement half of D-713."
metadata:
  content_label: sfw
---

# Live Measurement Gate

**Adopted 2026-11-10** (Owner ruling D-1158; folded from
davidondrej's `risky-changes` skill — see Credit. Not imported
whole: the estate-shaped mechanism lives here, the source's
research-first and SaaS material does not.)

## Purpose

One job: stop changes that pass every test and are still wrong on
the live system.

Tests check code correctness. They do not check whether the new
behaviour *occurs at the right rate* on real data. The source
skill's founding case is a filter that passed every test and
silently disabled ~99% of the feature on live data. The estate's
own case is worker-watch v2: its verdict logic was internally
consistent, and on the night of 2026-11-09 it still cried wolf
four times — two live drivers declared DEAD, two waiting drivers
declared STALLED — because nothing had measured its verdicts
against the live fleet it watches.

D-713 (provenance-first number checking) governs how numbers are
*reported*: every number cites its run artifact, and an
unverifiable number routes to REVIEW. This skill is the half
D-713 lacks — how the numbers are *produced before a ship*: a
risky change earns its rates by measurement against the live
surface, in dry mode, before anyone is asked to accept it.

## When this applies

Apply the gate when the change's failure mode is probabilistic —
it can be wrong by degree, by rate, or only on data shapes the
tests never saw:

- A rule, verdict, or classifier change (watch rules, lint gates,
  routing, eligibility, S2c-style fail-closed checks).
- A threshold, cap, quota, or default flip (timeouts, stall
  windows, context budgets, feature defaults).
- A filter, transform, or reordering of live data (census rules,
  dedupe, ranking, response shaping).
- A migration or backfill whose correctness depends on the real
  shape of existing data.
- Anything consuming an external provider's data or behaviour
  whose real-world distribution is unverified.

Do NOT apply it when the failure mode is binary and a
deterministic gate already decides it: compile errors, failing
test suites, schema validation, hash equality. Those ship on
their own gates. If unsure whether a change qualifies, apply the
gate — the cheap failure is a measurement nobody needed; the
expensive one is a fleet-wide wrong rate discovered by the Owner.

## Workflow

1. **Name the change and its failure classes.** One sentence each:
   what changes, and the ways it can be wrong on live data (false
   positive class, false negative class, wrong-rate class, …).
   Rates are recorded per class, never as one blended number.
2. **List the assumptions.** Every assumption the change depends
   on, marked *evidenced* (with the artifact) or *unverified*. A
   material unverified assumption is what the measurement exists
   to settle; if the measurement cannot settle it, it stays
   unverified and routes to REVIEW under D-713 — the change does
   not ship on it.
3. **Assemble the case set — 10 to 20 real cases.** Drawn from
   the live surface: logged runs, real records, observed states,
   production traffic read read-only. Invented fixtures may
   *supplement* the set (adversarial corners the live surface has
   not produced yet) but never substitute for it — a set that is
   mostly fixtures measures the fixtures. Record the set's
   provenance in the gate record: where each case came from, the
   date, and how it was sampled. Then freeze the set (the list
   itself is the artifact) — step 7 re-measures against exactly
   this set.
4. **Measure in shadow / dry mode.** Run the changed logic
   against the case set without letting it act: no production
   writes, no sends, no deploys, no state changes on the live
   system. Read-only production analysis counts as measurement.
   Where the old and new logic can both run, run both on the same
   cases and record the before/after rates side by side.
5. **Record occurrence rates per failure class.** For each class
   from step 1: cases exhibiting it / cases in the set, as a
   count and a rate, citing the measurement run artifact (D-713).
   Subjective classes are judged blind against written criteria,
   never by the change author's impression. Use the record
   template in `references/gate-record-template.md`; file it in
   the task's report directory.
6. **Ship decision — explicit, against the rates.** The ship
   report carries the rate table. There is NO universal threshold
   in this skill: what rate is acceptable is a property of the
   change, stated by the lane and accepted explicitly by whoever
   owns the ship (the Owner for Owner-visible behaviour, the
   gating agent for internal tooling) — acceptance names the
   rates it accepts. A change whose material failure class could
   not be measured does not ship; it routes to REVIEW.
7. **Re-measure within a day of shipping.** Same frozen case set,
   now against the shipped change on the live system, inside 24
   hours of the ship. Report the observed rates beside the
   accepted ones. Drift beyond the accepted rates re-opens the
   change: it is reported immediately, in the same thread as the
   ship report, and the change is treated as unshipped until the
   drift is explained or the change is reverted.

## Output Contract

- Every gated change has a gate record: change + failure classes,
  assumption list with evidence marks, case set with provenance
  and date, per-class occurrence rates with run artifacts, the
  ship decision naming who accepted which rates, and — within a
  day of shipping — the re-measure rates and drift verdict.
- No rate appears in a ship or status report without its
  measurement artifact behind it (D-713). A class with no
  measurement is written as REVIEW, never as zero.
- The re-measure is part of the ship, not a follow-up favour: a
  ship report that lacks its scheduled re-measure is incomplete,
  and the lane that shipped owns the re-measure.

## Operating Rules

1. **Dry mode is absolute during measurement.** If the only way
   to run the change is to let it act on the live system, that is
   not measurement — it is shipping without a gate. Build the
   shadow path (fixture replay of live cases, a dry-run flag, a
   read-only probe) or route the change to REVIEW.
2. **Real cases outrank realistic cases.** A hand-written case
   that "looks like" production is a fixture. When live cases are
   scarce, say so in the record and widen the window (older logs,
   neighbouring surfaces) before inventing any.
3. **The case set freezes at measurement time.** Re-measuring
   against a refreshed or cherry-picked set proves nothing about
   drift. New cases join the *next* change's set.
4. **Rates, not anecdotes.** One vivid failure in the set is a
   count of one; it is reported as its class rate, and the class
   rate is what the ship decision accepts or rejects.
5. **Measurement never authorizes the ship by itself.** The gate
   produces evidence; the acceptance in step 6 is a decision by
   the named owner of the ship, taken with the rates in front of
   them. Existing approval counts only if it covers the behaviour
   actually being shipped.
6. **This gate extends D-713; it never replaces a deterministic
   gate.** A change that also has compiler, test-suite, or
   schema gates must pass those too. The live measurement is
   additional evidence, not a substitute verdict.
7. **Record the outcome.** On finishing a task that used this
   skill, record the outcome via the skill-trust log
   (`~/workspace/bin/skill-trust.py record`, per
   `local-skill-trust`) — a measured ship that passed its
   re-measure is the evidence this skill's maturity stands on.

## References

- `references/gate-record-template.md` — the fill-in record:
  provenance block, rate table, ship-decision block, re-measure
  block.
- `references/worked-example-worker-watch-v3.md` — a worked
  miniature: the worker-watch v2 → v3 rule change run through
  this gate retrospectively, every number traced to the watch
  log or the D-1153 fix record.

## Credit

Folded 2026-11-10 under Owner ruling D-1158 from the
`risky-changes` skill in davidondrej/skills (evaluated in
`~/workspace/davidondrej-eval-20261110/REPORT.md`). Kept: the
live-measurement mechanism (10–20 real cases, before/after rates,
eval record, re-measure within a day) and the owner-approval step.
Rebuilt for the estate: D-713 interlock, frozen case sets,
per-class rates with an explicit no-universal-threshold rule, and
the dry-mode discipline stated as an absolute.
