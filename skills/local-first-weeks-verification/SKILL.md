---
name: local-first-weeks-verification
description: >-
  Run the first-two-weeks verification programme when starting
  an IT role in a small cloud-only healthcare nonprofit: replace
  questionnaire assertions with verified facts in the order an
  auditor would ask — penetration test status and the unnamed
  vendor, named account access, HIPAA officials, the vendor+BAA
  inventory, the cloud resource reality check, MFA coverage,
  break-glass, site census, backup proof by witnessed restore,
  logging spine, integration custody, and the day-14 leadership
  brief. Use when onboarding into an environment described by
  someone else's paperwork. Companion to bacchetta curriculum
  Module 10.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# First Two Weeks — Verification, Not Change — Module 10

## Purpose

You inherit an environment described by a questionnaire that may
contain an impossible date and a blank name. The first job is not
to change anything; it is to replace assertions with verified
facts, in the order an auditor (or an incident) would ask for
them. Every item ends in an artefact filed in the evidence tree
(Module 01). Artefacts: `templates/vendor-baa-inventory.md`,
`templates/leadership-brief.md`.

## Day one

- **Penetration test status.** Ask in this order: did the last
  scheduled test happen? Where is the report? If not: when is it
  scheduled, with whom? Record answers verbatim with names and
  dates — date discrepancies get resolved today, in writing, with
  the correction and its source documented (never silently
  rewritten).
- **The unnamed vendor.** If the paperwork names no pen-test
  firm, get the name, the SOW/contract, and the BAA status from
  the hiring manager or finance. If nobody can produce them, that
  *is* the finding: open the Module 03 vendor-selection path and
  put the gap in the risk register.
- **Your own access.** Named (not shared) accounts for the
  identity tenant, cloud portal, network consoles, and each SaaS;
  MFA registered for yourself. If you are handed a shared admin
  password, changing that pattern is week-one work — politely and
  immediately.
- **HIPAA officials.** Who is the Security Official and who is
  the Privacy Official — named humans, in writing. If it is you,
  get that in writing too; the role carries the Module 02 duty.
- **Anything on fire?** Open incidents, outages, expiring
  contracts/certs, the EMR build's current milestone. A 15-minute
  standup question, not a project.

## Week one — inventories

- **Vendor + BAA inventory** (`templates/vendor-baa-inventory.md`):
  one row per vendor — cloud/identity provider, pen-test firm,
  EMR developer, grant-app vendor, each SaaS (accounting, payment
  issuance, expenses), network vendor, ISPs, any MSP. Columns:
  service, data touched, BAA/contract status, renewal date, named
  contact. Every "unknown" is a task with a date.
- **Cloud reality check.** Export the resource inventory
  (Resource Graph) and reconcile against the questionnaire's
  list; identify what vague line items actually are (resource
  type changes the baseline). **Any resource nobody can explain
  is unowned risk** — it gets an owner or a register row.
- **MFA coverage report.** Per-user registration and enforcement
  from the identity tenant's reporting; list every account
  without MFA, every admin without a separate admin account,
  every guest. Produce the number, not an impression (Module 06).
- **Break-glass check.** Two emergency-access accounts exist,
  are excluded from access policies, are alarmed, and their
  credentials are sealed somewhere findable by exactly the right
  people. If they don't exist, creating them is your first change
  ticket.
- **Site census.** Every site: gateway model, OS/network
  versions, firmware currency, who else has admin, cloud
  management on or off, config backups happening and where they
  go (Module 08).

## Week two — posture proofs

- **Backup posture, proven.** Per-database point-in-time restore
  retention; per-account soft delete/versioning; key-vault purge
  protection. Then **one witnessed test restore** of a
  non-production copy — a backup never restored is a hypothesis.
- **Logging spine.** Is there a central log workspace, and are
  the database, storage, key vault, functions, and VPN gateway
  actually sending diagnostics to it? Who reads the security
  alerts today? If the answer is "no one," the fix is a mailbox
  plus a calendar entry, this week.
- **The API integrations.** Locate each connection (Module 07
  register): who connected it, with whose account, where the
  tokens/secrets live. Anything in a spreadsheet or a person's
  mailbox moves to the key vault and is rotated.
- **Risk assessment kickoff.** Charter drafted (Module 02),
  leadership meeting booked, evidence requests sent (last pen
  test, policies, training records, any prior assessments).
- **Application reviews.** Named contacts at both counterparties;
  evidence-pack expectations sent to the EMR developer; the HMIS
  applicability question (Module 09) opened with the CoC/finance.
- **Calendar built.** Module 01's calendar instantiated with
  real dates and owners: assessment milestones, pen-test path,
  next annual pen-test slot, the early reviews, quarterly access
  reviews, the monthly firmware window.

## Day 14 — what "done" looks like

A one-page brief to leadership (`templates/leadership-brief.md`):
(1) verified environment facts vs the questionnaire, with every
discrepancy resolved or escalated; (2) the top five risks as you
currently see them, each tied to a curriculum module; (3) the
90-day calendar. That brief is the first artefact of the tenure
and the seed of the risk register.

## Gates

- Every day-one question has a verbatim, attributed answer on
  file — including the uncomfortable ones.
- Every inventory "unknown" is a dated task, not a blank.
- At least one restore has been witnessed; at least one alert
  mailbox is read by a named human.
- The day-14 brief exists and leadership has seen it.
