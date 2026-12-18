---
name: local-hipaa-risk-assessment
description: >-
  Run a HIPAA Security Rule risk analysis end to end on the NIST
  SP 800-30 Rev. 1 method for a small cloud-only healthcare
  nonprofit: charter, asset inventory built from systems of record,
  data-flow map, threat/vulnerability analysis, the risk register
  with full causal chains, and the risk management plan. Use when
  starting, refreshing, or delta-reviewing a security risk
  assessment, or when a register row needs a defensible likelihood/
  impact derivation. Companion to bacchetta curriculum Module 02.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# HIPAA Risk Assessment (SP 800-30) — Module 02

## Purpose

45 CFR 164.308(a)(1)(ii)(A) requires an accurate and thorough
assessment of risks to all ePHI; (a)(1)(ii)(B) requires managing
them down. Failure to conduct one is the most-cited deficiency in
OCR settlements. This skill produces the two artefacts OCR asks
for — the risk analysis and the risk management plan — with every
risk traced as a causal chain, not asserted as an opinion.

## Method — SP 800-30's four steps

1. **Prepare.** Charter (`templates/risk-assessment-charter.md`):
   purpose, scope = **all ePHI, every location, every vendor
   system**, assumptions, information sources, risk model.
   Semi-quantitative approach; 5×5 likelihood/impact scales
   (SP 800-30 Appendices G/H). Leadership signs the charter.
2. **Build the asset inventory from systems of record**
   (`templates/asset-inventory.md`) — portal/Resource Graph
   exports, identity tenant export, network controller exports,
   vendor consoles — then reconcile against finance's vendor list.
   Interviews supplement exports; they never substitute for them.
   Per asset: owner, data classification, ePHI in/out flows,
   existing safeguards, vendor/BAA status. The flows become the
   **data-flow map** — draw it in the same pass.
3. **Conduct.** Per asset class: threat sources (ransomware
   affiliates and initial-access brokers, phishing-led credential
   theft, insiders, lost endpoints, vendor compromise,
   misconfiguration/outage) → threat events → vulnerabilities and
   predisposing conditions. Ingest as evidence: the latest pen
   test report, Defender for Cloud secure score, identity
   protection risk reports, firmware currency, developer
   known-issues. Likelihood is two-part (initiation × success
   given current safeguards). Impact weighs breach-notification
   duties, OCR exposure, funder consequences, and client safety.
4. **Register and plan.** Every row of `templates/risk-register.md`
   traces threat source → event → vulnerability → likelihood →
   impact → risk level → response (mitigate / accept / transfer /
   avoid) → owner → due date. The risk management plan
   (`templates/risk-management-plan.md`) is the register's
   High/Critical subset with dates and sign-offs: **"accept"
   requires a named leadership signature**; a High without a
   response plan and a date is an unfinished analysis.
5. **Communicate and maintain.** Leadership briefing from the
   register; register shared with system owners. Quarterly
   register review; full refresh annually and on major change
   (an EMR go-live is a major change — plan the delta at charter
   time). Retention six years (45 CFR 164.316(b)(2)(i)).

## Tooling notes

- The ONC/OCR SRA Tool is acceptable scaffolding for a first pass;
  its output alone reads as checkbox-grade. Pair it with the
  SP 800-30 register so the analysis shows its reasoning.
- The bacchetta MCP's `bacchetta_curriculum_risks` tool reads a
  register instance and reports counts/rows by level and status —
  use it for the quarterly review pack.
- Build artefacts the pending Security Rule NPRM would require
  anyway (written asset inventory, network map, annual pen test):
  comply with the current rule, aim the paperwork at the stricter
  draft.

## Gates

- Scope statement names all ePHI, all sites, all vendors — a
  narrower scope is the classic deficient analysis.
- Every register row carries the full causal chain; a row that is
  only "threat — High" is rejected at review.
- Every High/Critical has an owner, a date, and a response class;
  every acceptance has a signature.
- Inventory reconciles to at least two independent sources
  (system-of-record exports + finance vendor list); unexplained
  resources are register rows, not footnotes.
