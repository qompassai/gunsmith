---
name: local-penetration-test-programme
description: >-
  Run a penetration test engagement end to end for a small
  cloud-only healthcare nonprofit: vendor selection and hygiene,
  scoping that targets identity/Azure configuration/perimeter
  rather than a generic network test, the statement of work,
  signed rules of engagement, execution discipline, findings into
  the risk register with severity SLAs, and retest to a closure
  letter. Use when commissioning, scoping, or closing out a pen
  test cycle. Companion to bacchetta curriculum Module 03.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Penetration Test Programme — Module 03

## Purpose

A pen test proves exploitability; a vulnerability scan lists
possibilities; the risk assessment decides what matters. This
skill runs the engagement so its evidence lands in the risk
register (Module 02) and its scope is fed by the register's
high-risk assets — neither document is complete without the other.
Method frame: NIST SP 800-115 (planning → execution →
post-execution) and PTES engagement phases.

## Procedure

1. **Vendor.** The firm is a business associate if it may encounter
   ePHI: **BAA before SOW**. Require named testers and
   certifications (OSCP/GPEN or equivalent), a sample report,
   liability insurance, and a straight answer on manual testing
   vs scanner-with-a-logo. If the incumbent vendor is unknown or
   none is engaged, run a small competitive selection on those
   criteria. Artefact: `templates/pentest-sow.md`.
2. **Scope for a cloud-only org** (a generic external test wastes
   the budget — there are no on-prem servers):
   - External perimeter: public IPs of all sites, public Azure
     endpoints.
   - Azure tenant **configuration review**: SQL firewall rules,
     Blob public access, Function auth levels, Key Vault access.
   - Identity attack paths: password-spray resilience, legacy
     auth, privileged-role escalation, guest accounts.
   - Social engineering / phishing simulation, with HR/leadership
     agreement and care rules (no patient-impact lures).
   - One representative site LAN + HQ (tests segmentation from
     inside).
   - App-layer depth is coordinated with the Module 04 reviews —
     do not double-pay. Physical testing is a year-2 option.
     **Denial of service is always excluded.**
3. **Rules of engagement** (`templates/rules-of-engagement.md`),
   signed before any packet flies: testing windows avoiding
   clinical peaks and grant deadlines; prohibitions (no DoS; no
   exfiltrating real ePHI beyond minimum proof — screenshots/
   hashes, no bulk download; no altering production data);
   emergency stop contacts both sides; tester source IPs
   (whitelisted so you test controls, with any unannounced
   detection-testing element agreed separately); report handling —
   the report is one of your most sensitive documents: encrypted
   delivery, named recipients, retention in the evidence tree.
4. **Evidence freeze at T-2 weeks**
   (`templates/evidence-freeze-checklist.md`): asset inventory
   snapshot, network diagrams, in-scope resource list. Staff
   notified on a need-to-know basis only.
5. **Execution.** Daily check-ins. A critical finding (e.g. an
   internet-reachable path to ePHI) is phoned in during the test
   and triggers immediate containment — require this in the SOW;
   nothing waits for the PDF.
6. **Findings lifecycle.** Every finding → risk register row with
   CVSS **and** a business-impact note (CVSS alone misranks: a
   medium on a client-data app can outrank a high on a test VM).
   Remediation SLAs, leadership-approved: Critical 14 days, High
   30, Medium 90, Low next cycle. Tracked on the Module 01
   calendar.
7. **Retest and closure.** Retest of criticals/highs is a line
   item in the SOW, not a new purchase order. Closure requires the
   firm's retest letter, filed with the report, plus a closure
   memo (`templates/closure-memo.md`). Next cycle explicitly diffs
   against this report — repeat findings are a governance failure.

## Gates

- No SOW without BAA, named testers, retest line item, and the
  phone-in-criticals clause.
- No testing without signed ROE.
- No closure without retest letter + register rows for every
  finding + closure memo filed (six-year retention).
