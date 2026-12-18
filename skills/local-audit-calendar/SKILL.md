---
name: local-audit-calendar
description: >-
  Run the audit & assessment calendar for a small cloud-only
  healthcare nonprofit: keep every dated external obligation
  (annual penetration test, HIPAA risk assessment, application
  security reviews, OCR readiness) owned, scheduled, evidenced and
  impossible to silently lapse. Use when building or reviewing the
  obligation calendar, preparing an assessment cycle, assembling an
  evidence tree, or closing an obligation with a memo. Companion to
  bacchetta curriculum Module 01.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Audit Calendar — Module 01

## Purpose

Obligations fail by silence, not by refusal: a due date passes, a
vendor goes unnamed, a report is never filed. This skill runs the
calendar that prevents that — every obligation has a driver (law,
contract, funder, policy), an owner, a cadence, an evidence trail,
and a next date that someone is watching.

## The obligation set (this environment)

| Obligation | Driver | Cadence |
|---|---|---|
| Penetration test | Risk management, 45 CFR 164.308(a)(1)(ii)(B); internal policy | Annual |
| HIPAA risk assessment (risk analysis) | Law, 45 CFR 164.308(a)(1)(ii)(A) — Required | Annual refresh + on major change |
| EMR security review | Pre-go-live assurance | Once pre-go-live, then on major release |
| Grant-app security review | Funder expectations; HMIS-adjacent sensitivity | Once, then periodic |
| OCR audit/investigation readiness | Regulator's standing process | Standing |

## Procedure

1. **Instantiate the calendar** from `templates/audit-calendar.md`
   (bacchetta `docs/curriculum/templates/`): one row per obligation
   with driver, owner, cadence, last completed, next due, status,
   evidence link. A row with an unknown in any column is itself a
   tracked finding, never a blank.
2. **Resolve unknowns in writing.** A stale date is recorded as
   stated, then corrected with its source; a missing vendor name is
   chased through whoever owns the contract/finance relationship.
   Never silently rewrite a date or a name in a produced document —
   auditors reward a documented correction and punish a quietly
   rewritten history.
3. **Run each cycle on its timeline.** Pen test: T-8 weeks vendor/
   SOW/BAA/scope confirmed → T-2 weeks evidence freeze (use
   `templates/evidence-freeze-checklist.md`) → test week with daily
   check-ins and immediate containment of criticals → T+2 weeks
   report → findings into the risk register → T+30/60/90 remediation
   → retest → closure memo (`templates/closure-memo.md`).
4. **Maintain the evidence tree.** One directory per obligation per
   cycle: charter/scope → report → remediation tracker → closure
   memo. Retention: six years from creation or last effective date
   (45 CFR 164.316(b)(2)(i)) — state it in the document policy.
5. **Review quarterly.** Calendar review is a standing agenda item:
   overdue rows, rows due inside 90 days, and register Highs without
   dates are escalated to leadership in the same meeting.

## Gates

- No obligation row lacks an owner or a next date.
- No cycle is "complete" without its closure memo filed.
- Every date correction carries its source; every unknown carries a
  named chaser and a chase date.
- The bacchetta MCP's `bacchetta_curriculum_obligations` tool
  reads the calendar instance and reports overdue/due-soon rows —
  run it at each quarterly review and file the output.

## Artefacts

`audit-calendar.md` (instance) · `evidence-freeze-checklist.md` ·
`closure-memo.md` · the evidence tree itself.
