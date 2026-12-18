# Weekly two-pass review — the skill-review loop's home

**Provenance.** The canonical shape of record is
`~/workspace/custom-skills/local-memory-curation/references/TWO-PASS-REVIEW.md`
(adopted under D-1065, Owner 2026-11-06, from §8.2 of the estate's
Harness2 review). That shape names two loops — memory curation and
skill review — but when D-1065 landed, only memory curation had an
editable instruction file; the platform skill loop has none. This
file closes that gap (Owner: "fix the gap curatively", 2026-11-07):
the skill-review loop now runs as the Pax-owned weekly cron
`skill-two-pass-review`, governed by this instantiation of the shape,
with `skill-trust.py audit` (D-1068) as its instrument of record.

**Loop records.** The canonical skill tree `~/workspace/custom-skills/`,
the outcome log `../outcomes.jsonl`, and the friction/bloch records
filed since the last cycle. Inputs are what accumulated since the
last cycle — not a fresh trawl of the estate.

## Pass 1 — Drift (skill records)

- **Conflicting rules** — two skills (or a skill and a standing file)
  whose instructions cannot both be followed as written. Cite both.
- **Bloated skills** — SKILL.md material past its trigger's need:
  length, duplicated content, sections nothing routes to.
- **Broken pointers** — references to files, tools, decisions, or
  paths that moved, were renamed, or no longer exist.
- **Evidence gaps** — the audit's GAP lines: skills with recorded
  outcomes but no frontmatter evidence block, and skills whose block
  exists but whose log has outgrown it.
- **Maturity drift** — the audit's DRIFT lines: declared maturity that
  no longer matches the log-computed tier, in either direction.

A finding names the artifacts at both ends or it is not a finding.

## Pass 2 — Friction

Inputs: D-1064 friction records and bloch candidates filed in the
window, failed runs that touched skills, and the audit's excluded
bookkeeping (weakly verified outcomes that moved nothing — a pattern
of exclusions is itself a signal). **Group by cause before
proposing**; ungrouped signals are recorded as ungrouped.

### Cause taxonomy (fixed vocabulary)

Every friction signal is grouped under exactly one cause from this
fixed table before any proposal is drafted. A signal that matches
no cause is recorded as `unclassified` and routed to human review —
it is never force-fit. The deterministic attributor in the
SKILLTIDE build (`attribute2`) applies this same table over
harvested cases; its output is a draft grouping for this pass,
never a disposition.

| Cause | Routed to | Meaning |
|---|---|---|
| routing-error | skill-entry | the wrong skill (or wrong section) was engaged |
| contract-gap | skill-contract | a tool/command contract the skill relies on is missing or wrong |
| workflow-gap | skill-workflow | the procedure's order, checks, or state claims are wrong or stale |
| missing-check | skill-workflow | a verification step the procedure needs does not exist |
| script-defect | skill-script | code the skill ships is defective |
| tool-service-defect | platform-engineering | the estate tool beneath the skill failed |
| capability-gap | platform-engineering | the capability does not exist; not a skill edit |
| unclassified | human-review | no cause matched; a human groups it |

Causes routed to platform-engineering are NOT skill proposals: they
leave this cycle as tooling commissions or gap records, the way the
originals programme's fathom tooling-gap commissions already work
by hand.

### Backflow from the previous cycle

Before new proposals are made, the cycle reports, for each proposal
APPLIED in the previous cycle: **resolved** (follow-up uses under
the proposal's named watch conditions recurred without the problem,
on reviewer/independent evidence), **unresolved** (the problem
recurred on strong evidence — the proposal re-enters this cycle as
a discrepancy case), or **pending** (no strong follow-up evidence
yet; weak follow-ups are noted and decide nothing). A cycle record
with no backflow section is incomplete.

## Proposals — capped at three per cycle

Each proposal carries its cause group, evidence (signal count +
pointers), the specific change, and the expected effect. **Zero
proposals is a valid cycle outcome** (the NO_ENTRY discipline): a
review that must produce a lesson will eventually invent one. A
fourth real cause is named in the cycle record as deferred-by-cap,
with its evidence.

## Application boundary

Per the canonical shape's §8.3 tier, by file type, not confidence:

- **Auto-apply** only pointer-class fixes in skill files:
  broken-pointer repairs, reference updates after a rename,
  typo-level corrections.
- **Proposals only, never auto-applied:** evidence-block additions
  and maturity promotions (declared state is human-gated, D-1068),
  and — without exception — anything touching guardrails, permission
  boundaries, or safety policy.

## Review of the cycle's own changes

The cycle runs as a scheduled agent; its record and proposals are
delivered to the main chat, where the Pax/Owner gate is the
different-agent review the canonical shape requires. The cycle
record states this each cycle.

## Cycle record

Filed at `~/workspace/skill-reviews/cycle-<YYYY-MM-DD>.md`:

1. Passes run (drift findings count, friction signals by cause
   group).
2. Proposals (≤3), each with evidence and disposition.
3. Auto-applied fixes, listed by file.
4. NO_ENTRY lines for any pass that found nothing it could back
   with evidence.
