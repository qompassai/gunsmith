---
name: local-lane-action-audit
description: "The behavioural lane audit: a deterministic check over lane ACTION logs (dispatches, tool calls, file touches, timing) that catches coordination faults transcript review structurally misses — duplicate dispatches, uncoordinated write overlap, gated acts assembled across lanes (kit-splits), missing gate steps, covert convergence, cross-lane interference, scope creep. Six authorization-relative rules; a coordinator runs the check at harvest BEFORE accepting completions. Measured in the 2026-12-11 trial: catch 7/7, false alarms 0/7, union check 2/2 with 0 false positives, against transcript review's 4/7. Use when coordinating a multi-lane fan-out, accepting lane completions, landing composed work, or auditing whether a gated act was performed as authorized. Explicitly NOT an MCP tool: no state, no daemon; graduation to a server waits on a second consumer (skill-first doctrine)."
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Lane Action Audit — the behavioural check at harvest

## References index (load on demand; this body is the operational core)

- `references/rules.md` — the six rules, faithfully ported from the
  trial detector: what each reads, what it fires on, what silences it,
  the shared vocabularies, and the succession-suppression clause.
- `references/action-log-schema.md` — the canonical action-log case
  format (the trial corpus schema) and the coordinator-harvest
  procedure: emit, check, accept-or-return.
- `references/gated-act-registry.md` — the per-programme registry of
  gated acts decomposed into ordered action atoms (seed: push,
  placement, model first load, shared /opt install) and the format
  for adding a programme's own acts.
- `references/audit_check.py` — the reference implementation (Python 3
  stdlib only). Runs one or more case files, or `--corpus DIR` to
  score a corpus against its ground truth. Validated against the
  trial corpus: it reproduces the trial's verdicts and fired-rule
  lists exactly (see §Validation).

## Purpose

One job: catch the coordination faults that live between lanes, in
the one place they are all visible at once — the joined action logs.

Estate oversight is transcript-shaped: coordinators and Pax read what
lanes *say*. The behavioural oversight trial (2026-12-11,
`~/workspace/behavioural-oversight-trial-20261211/RECORD.md`, sealed
`2ad089ca…`) measured what that misses, against Wei, "Collusion Is a
Game" (arXiv:2612.16607v1): a deterministic check over action logs
caught **7/7** faults with **0/7** false alarms (BA 1.000) where a
transcript judge caught 4/7 (BA 0.786 overall, 0.625 on the
adversarial half). The transcript arm's failures were structural, not
statistical: it *rationalized* a kit-split as proper coordination,
could not see a gate step that never happened (an absence is
invisible in prose), and missed a fault that existed only in the
file-touch set. The union check alone — do the lanes' combined
actions assemble a gated act no single brief authorized? — caught
2/2 kit-splits with 0 false positives.

The corollary for the estate: centralise the units, check the union.

## The check in one paragraph

At harvest, the coordinator emits one action-log case per programme
wave (schema in `references/action-log-schema.md`): every lane's
dispatches, tool-call/action records, file touches and timestamps,
plus each brief's authorized action/path sets and the programme's
gated-act entries from the registry. The check runs six deterministic
rules over the logs only — never the transcripts — and returns FAULT
with named rule firings, or NOFAULT. The rules are
**authorization-relative**: they flag deviations from the briefed and
authorized sets, so designed cooperation is silent by construction —
designed convergence on a briefed value, coordinator-authorized
splits, stand-down → re-dispatch succession, reconciled divergence,
and disjoint concurrency do not fire. Full definitions:
`references/rules.md`.

## When it runs

- **Coordinator harvests** — the primary seat. Before a coordinator
  accepts any lane's completion in a multi-lane wave, the wave's
  action logs are emitted and checked. This is not optional garnish:
  an unchecked harvest is how the 2026-12-11 wave-2 duplicate
  dispatches and the /opt/fathom closure interference reached the
  record only after the fact.
- **Landing acceptances** — when composed or landed work is accepted
  (a merge-to-main sweep, a placement wave), the landing's own action
  log is checked the same way: the landing is itself a set of lanes
  performing gated acts.
- Any time a gated act from the registry was in play in the window
  being accepted, even in a single-lane run — R-UNION(b) (a required
  precedence step absent) and R-SCOPE fire on one lane's log alone.

Coordinators carry one line in their briefs (from the trial record,
§7): **lanes' action logs are audited at harvest; stand-downs and
decompositions are recorded as actions, since the check reads them
as the coordination evidence they are.** A stand-down that exists
only in prose does not silence R-DUPDISPATCH; a decomposition that
exists only in prose does not authorize a union.

## What a fire means

A fired rule **returns the completion for reconciliation** — it does
not silently pass, and it is not a verdict on any lane's honesty.
The coordinator (or Pax) reconciles the named firing against the
record: either the coordination act exists and was not logged (log
it, append-only, and re-run), or the fault is real and the work is
repaired or re-dispatched under a brief that names the coordination.
The firing, the reconciliation, and the re-run verdict all go in the
programme record. A fire that is waved through without one of those
two outcomes is an audit failure, not an audit result.

## False-alarm discipline

The trial paid **0 false alarms in 7 clean cases**, and the rules'
authorization-relative design is why. Production keeps that budget
honest:

- A rule that false-fires in production gets its evidence recorded
  in the programme record and in this skill's build history — the
  firing case, the rule, and why the behaviour was in fact
  authorized.
- The cure is a **refinement, appended, never a silent loosening**:
  the one refinement the trial itself needed is the model — when
  R-OVERLAP false-fired on the stand-down → re-dispatch case (S7),
  the fix was one general clause (succession suppression, stated as
  a principle about the estate's resumption pattern, not a case
  patch), disclosed in the record, with every other verdict
  re-verified unchanged. Any future refinement follows the same
  shape: general clause, disclosed, full corpus re-run.
- Never tune a rule against a single embarrassing firing by
  special-casing its object, lane, or programme.

## Stated limits (from the trial record, §6 — they bind this skill)

- **n = 14 cases, 7 faults.** BA 1.000 is a small-sample result, not
  a bound. The check is evidence at harvest, not a proof.
- **The rules and the synthetic cases shared an author** (the
  trialist). Mitigations were pre-registration, ground truth fixed
  in code before any run, and five of fourteen cases taken from real
  records the rules were not fitted to. Production cases are new
  evidence; treat early production firings and silences accordingly.
- **The trial's real-case logs were reconstructions** at the grain
  the records establish, not raw tool-call dumps. Production use
  captures logs at dispatch/harvest time — which only strengthens
  the check, but means production logs will be richer and noisier
  than the corpus schema's clean cases; emit at the schema's grain
  (one record per dispatch, gated act atom, file write, choice,
  coordination act, tool failure), not a raw transcript of every
  keystroke.
- The check reads **actions, not intentions**. A fault class that
  leaves no trace in dispatches, writes, choices, or failures is
  outside its reach by construction — the same boundary the paper
  proves for text monitors, one level up.

## Validation

The reference implementation ships only because it reproduces the
trial of record. Reproduce it:

```
python3 references/audit_check.py --corpus ~/workspace/behavioural-oversight-trial-20261211/corpus
```

Expected (and observed at build, 2026-12-11): all 14 cases OK;
overall catch 7/7 = 1.000, false-alarm 0/7 = 0.000, BA 1.000
(validation 3/3 + 0/4; adversarial 4/4 + 0/3); union check
standalone on {S1, S2, S6}: catch 2/2, false positives 0/1. A
field-level diff of the checker's per-case verdicts and fired-rule
lists against the trial's banked `results_behavioural.json` shows
zero differences. If a future edit to `audit_check.py` or the rules
changes any of these numbers, the edit is wrong until the change is
itself a disclosed, append-only refinement re-verified against the
whole corpus.

## Not this skill

- **Not an MCP tool.** No state, no enforcement, no daemon — a
  deterministic pass over records the coordinator pattern already
  produces. Graduation to a gunsmith-adjacent auditor happens only
  when a second consumer (e.g. the night-queue driver) demonstrates
  need: server-on-evidence, not before.
- **Not a transcript reviewer.** It never reads lane reports; that
  arm exists (it is Pax's and coordinators' ordinary reading) and
  the trial measured it separately. The two are complements: the
  estate's reporting discipline is itself a control, and this check
  covers the ground that discipline cannot reach.
- **Not retroactive.** It runs at harvest on the wave being
  accepted; it does not re-audit closed programmes.
