---
name: local-p3-production
description: "Run an estate production unit — a goal, tracked item, lane, or adoption — with the micro.P3.express discipline adapted to estate machinery: name the decider and the hats before work starts, state explicit done-criteria on a unit card BEFORE execution, work in a short cycle with a peer-reviewed go/no-go at each cycle start, close deliverables only against their stated criteria with gate records as evidence, and finish with an explicit closure act that says what shipped, what was culled, and what was banked. Use when starting, scoping, reviewing, or closing any production unit for NTRanch/Qompass titles or estate tooling: opening a lane, running a decision walk item, closing a tranche, or writing up a completed unit. Names and tightens the existing goal/tracked-item/gate machinery; replaces nothing and adds no bookkeeping beyond the unit card."
metadata:
  content_label: sfw
---

# Estate Micro-Production — the unit discipline

## Purpose

The estate's production grammar — goals, tracked items, decision
walks, gate records — grew organically and works, but two things
were loose: units often started before their done-criteria were
stated, and units ended by drifting quiet rather than by a closure
act that says what happened to every part of the scope. This skill
adapts **micro.P3.express** (the micro flavour of P3.express, by
OMIMO) to close exactly those two gaps. It names and tightens what
exists: the goal system stays the goal system, tracked items stay
tracked items, gate records stay the evidence. The only new
artefact is the **unit card** (template in
`references/unit-card-template.md`), and it lives inside the unit's
own record — no new standing files.

The mapping is deliberate about scale. micro.P3.express is built
for teams of roughly one to seven people; the estate's team is one
Owner plus agent lanes, which is that shape. The full P3.express
(33 activities, monthly cycles) is oversized here and is not used;
where this skill says "cycle", it means the estate's natural cycle
for the unit — a session, a day, or a week for a stretched unit —
chosen on the card at initiation.

## Attribution

This skill adapts the method of **micro.P3.express / P3.express**
by OMIMO (https://p3.express, https://omimo.org), used and
distributed under the Creative Commons Attribution 4.0 International
licence (CC BY 4.0). The method's concepts — the production-unit
shape, the four hats, the cycle rhythm of initiation → management →
closure → post-project, peer-reviewed go/no-go decisions, and
closure against stated criteria — are OMIMO's. All text in this
skill is estate-authored; the mapping onto goals, tracked items,
lanes, and gate records is the estate's own. Short functional
phrases from the source (activity names such as "focused
communication") are used with this attribution.

## The unit

A **production unit** is any bounded piece of estate work with one
decider and a finish line: a goal, a tracked item, a dispatched
lane, a decision-walk item, an adoption, a tranche of a larger
programme. If it has no finish line, it is not a unit — it is a
programme, and programmes are run as a sequence of units under one
goal.

One unit, one card. The card is written **before** work starts —
that ordering is the whole discipline. A card written after the
work is a summary, not a card, and summaries already exist (the
record). The card carries:

- **Decider** — the one person who makes the unit's go/no-go calls.
  In this estate that is almost always the Owner; a lane never
  decides its own go.
- **Hats** — who carries each of the four concern-sets (below). One
  person may wear several hats; the card says so explicitly rather
  than letting a concern go unworn by default.
- **Why** — the reason the unit exists, in one or two lines, and
  the consumer it serves.
- **Done-criteria** — the explicit, checkable conditions that must
  hold for the unit to close as *shipped*. Written before work
  starts; each criterion names the evidence that will prove it
  (a gate result, a record section, a hash, an Owner verdict).
- **Scope edges** — what is explicitly NOT in this unit: held,
  not-run, and out-of-scope items are named at initiation, not
  discovered at closure.
- **Cycle** — the rhythm the unit runs on, and where its record
  lives.

## The four hats, as checks

The source method distributes four sets of concerns as "hats".
Estate mapping — the hats are not job titles; they are four
questions that must have a named carrier on every unit:

- **Direction hat** (the source's project-manager concern): the way
  of work — coordination, sequencing, the record's clarity. Carrier:
  Pax for agent-run units; the Owner for hand-run work.
- **Investment hat**: return on the spend — lane-days, GPU hours,
  Owner attention — against what the unit returns. Carrier: the
  Owner, advised by Pax's cost statement in the walk item.
- **Maker hat**: the output is viable and meets the applicable
  standards — gates, Tiger Style, licence discipline, the verifier
  clause. Carrier: the executing lane, gated by Pax.
- **User hat**: the consumer's actual need — for a title, the
  player; for tooling, the future lane or the Owner's hand.
  Carrier: named on the card; for title work this is where the
  Owner's eye/ear verdicts live.

At initiation, run the card past all four hats. At closure, run it
past them again — a deliverable is closed only when the maker hat
confirms it is really built, the investment hat confirms it matches
what the unit was for, and the user hat confirms it serves the
consumer's need. A unit closed on the maker hat alone is how
"built but wrong" happens.

## The rhythm, mapped

| Source activity group | Estate act |
|---|---|
| Initiation: name decider + hats, set up the repository, build the common understanding | Open the goal / tracked item / lane brief; write the unit card (decider, hats, why, done-criteria, scope edges, cycle); the unit's record directory is its repository |
| Initiation peer review + go/no-go | The decision walk: Pax presents cost + evidence + recommendation, the Owner rules. A lane brief is not a go — the ruling is |
| Focused communication at initiation | The dispatch itself: one brief, self-contained, naming the card's criteria as the lane's acceptance conditions |
| Cycle initiation (revise the understanding, peer-review, go/no-go again) | Each new session/day on a multi-cycle unit re-reads the card first; criteria that no longer fit are revised **on the card, dated**, never silently — and a scope change is a new walk item, not an edit |
| Daily management: follow-up items, close completed deliverables | Lane supervision and tracked-item progress; a deliverable moves to closed only through the closure check below, never by the worker's say-so |
| Cycle closure: measure + report, satisfaction, capture lessons, consider hat rotation | The lane report and Pax's gate read-back: gate numbers against the card's criteria, the Owner's verdict where the user hat requires it, lessons into the record (and AGENTS.md / memory when they generalise) |
| Project closure: double-check + hand over, satisfaction, closure peer review, archive | The closure act (next section), then the record is final; the goal/tracked item is closed in the same act, not left to drift |
| Post-project: evaluate benefits, generate new ideas | The follow-on check: did the unit return what the investment hat predicted? New units it suggests are named as candidates — they enter through the walk, not by momentum |

Two standing estate rules slot straight into this rhythm and are
not restated here: the verifier clause (every claimed gate ships a
positive control; a clean result without its control is
UNVERIFIED) and investigate-and-reproduce first. The card's
done-criteria are where those rules become per-unit concrete.

## The closure act

A unit is not done when the work stops; it is done when the
closure act is written into its record. The act has exactly three
lists, and every line of the original scope lands in one of them:

1. **Shipped** — each done-criterion, marked met, with its evidence
   pointer (gate result, file, hash, verdict). A criterion with no
   evidence is not shipped; it moves to one of the other lists or
   the unit stays open.
2. **Culled** — scope deliberately not done: ruled down, failed its
   gate, or superseded. Each cull names the reason and, where the
   estate's rule 13 applies, the correction is written into the
   record that carried the original claim.
3. **Banked** — work product that did not ship but is kept with a
   named future use: a seat, a shape, a contingent candidate with
   its trigger. Banked without a named trigger is hoarding; name
   the trigger or cull it.

Then: held / not-run items are restated with their blockers (an
environmental shortfall is recorded as environmental, never
waived), the Owner's outstanding acts are listed as Owner acts —
not absorbed into the unit's success — and the goal or tracked
item is closed, with its outcome matching the three lists. If the
three lists do not account for the whole card, the unit is not
closed.

## What this skill does not do

- It does not replace goals, tracked items, decision walks, or any
  gate. If this skill and a standing rule conflict, the standing
  rule wins and the conflict is worth a line in the record.
- It does not add status theatre: no new dashboards, no weekly
  reports nobody commissioned. The card and the closure act are the
  whole footprint.
- It does not soften a gate. A criterion the evidence contradicts
  is corrected in the record, not renegotiated at closure.
- It is not for one-line tasks. If the work fits in a single tool
  call, the card is overhead; the discipline is for units with a
  finish line far enough away to drift from.

## Worked example

`references/worked-example-polyhaven.md` writes up one real unit
from 2026-12-06 — the Poly Haven sourcing-step adoption — in this
shape: the card as it would have been written at initiation, and
the closure act traced criterion-by-criterion to the evidence in
its lane record
(`~/workspace/polyhaven-sourcing-20261206/RECORD.md`).

## Provenance

Commissioned by the Owner 2026-12-06 (awesome batch 6, rank 6:
ADAPT, ~1 lane-day) under the repo-review verdict for P3.express
(`~/workspace/repo-review-20261206/REPORT-BATCH6.md` rank 6;
`batch6-partB.md` §5). Method source read firsthand 2026-12-06:
the micro.P3.express manual (OMIMO, CC BY 4.0) and the P3.express
manual's activity list. Lane record:
`~/workspace/p3-production-20261206/RECORD.md`.
