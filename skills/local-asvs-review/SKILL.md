---
name: local-asvs-review
description: >-
  Plan and commission an external application security review
  against OWASP ASVS: set the target level (L2 for healthcare
  data, L3 selectively for authentication, access control,
  cryptography and audit logging), make the developer's evidence
  pack and self-assessment an entry criterion, run the review
  method mix (design review, authenticated dynamic testing,
  code review of auth/session/crypto paths, hosting configuration
  review), and operate a go-live gate on the findings. Use for
  pre-go-live EMR reviews and point-in-time reviews of
  client-data applications. Companion to bacchetta curriculum
  Module 04.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Application Security Reviews (OWASP ASVS) — Module 04

## Purpose

An external review should *verify*, not *discover*: the counterparty
arrives with a target level, a self-assessment, and an evidence
pack, and the reviewer tests whether the claims hold. ASVS gives
the testable requirements (14 chapters, V1–V14) and the levels:

- **L1** — black-box verifiable baseline; low-sensitivity apps.
- **L2** — the tier ASVS names for applications processing
  sensitive data, explicitly including healthcare information;
  requires code-assisted review.
- **L3** — highest assurance for sensitive medical data,
  high-value transactions, safety-critical functions.

## Setting the target

- **EMR-class (ePHI, custom build):** contract **L2 verified
  across all chapters, with L3 requirements adopted selectively**
  for V2 authentication, V4 access control, V6 cryptography, and
  V7 error handling/logging — the chapters whose failure becomes
  a breach headline. Pure L3 buys diminishing returns at real
  cost for a small organisation; L2-with-L3-hotspots is the
  defensible middle. Get the level agreed by leadership and
  written to the developer **at build time**, not at review time.
- **Client-data / grant applications:** **L2**, with V11
  business-logic scrutiny — award amounts, eligibility edits,
  approval workflows; fraud lives in business logic.
- HIPAA crosswalk the reviewer must test explicitly for ePHI apps:
  unique user IDs, automatic logoff, person/entity authentication
  (164.312(d)), audit controls (164.312(b) — every ePHI read/write
  attributable to a person), integrity controls (164.312(c)),
  transmission security (164.312(e)(1) — TLS everywhere, including
  service-to-service).

## Entry criteria (no pack, no review)

`templates/asvs-evidence-pack.md`: architecture and data-flow
diagrams, ASVS self-assessment (EMR), admin/user role matrix, API
inventory, dependency inventory/SBOM, secrets-handling description,
logging spec, prior test reports, hosting description tied to the
platform baselines. Reviewer selected and BAA signed before the
pack changes hands.

## Method mix

1. Documentation/design review against the pack.
2. Authenticated dynamic testing per role — including
   cross-tenant/cross-client access attempts. **IDOR on client
   records is the test** for multi-client applications.
3. Code review of auth, session, and crypto paths (EMR; grant app
   where code access exists).
4. Hosting configuration review, using the platform baseline
   checklist as the script.
5. Business-logic abuse cases for financial-adjacent apps: award
   amount tampering, duplicate awards, ghost clients, eligibility
   override without second approval, full-list exports, audit-trail
   gaps on edits/deletes, segregation of duties between case
   worker and approver. Test the seams into payment systems: can a
   compromised app account mint a payment?

## Data rules and the gate

- Test tenants / synthetic data only. If production access is
  unavoidable, Module 03 ROE applies: no real client records
  exfiltrated; proof by screenshot/hash.
- Findings are severity-rated **with ASVS requirement IDs** and
  flow into the risk register.
- Severity rates the finding, not today's cost of exploiting it.
  Exploit difficulty may sequence remediation; it never retires
  or downgrades a finding's validity. Assess exploitability
  against an adaptive attacker with an iteration budget —
  including model-in-the-loop tooling that adapts an exploit at
  runtime (the Dynamic Weird Machine result: an adaptive exploit
  defeated a bug a hardcoded exploit failed on every run), so
  "too hard to exploit" is not a safe deprioritisation ground. A
  finding deprioritised on difficulty grounds carries that
  reasoning explicitly in its register row, so it can be
  revisited as attacker capability moves.
- **Go-live gate (EMR):** no open Critical/High; a dated plan for
  Mediums; leadership-signed gate decision
  (`templates/review-gate-decision.md`) filed in the evidence tree
  and reflected in the risk-assessment delta.
- Retest/fix verification is included in the engagement; the ASVS
  checklist becomes the regression suite for future major
  releases.
- Rate confidentiality impact with the client-safety lens where
  data concerns vulnerable people: a leak of location or
  programme-participation data can endanger clients, not only
  embarrass the organisation.

## Gates

- No review starts without the evidence pack and a signed BAA.
- No go-live with an open Critical/High or an unsigned gate
  decision.
- Every finding carries an ASVS ID and a register row.
