---
name: local-entra-identity-baseline
description: >-
  Build and verify an Entra ID identity baseline for a small
  cloud-only healthcare nonprofit: the Conditional Access policy
  set (legacy-auth block, MFA for admins and all users, device
  trust, risk policies), break-glass discipline, privileged-access
  hygiene (separate admin accounts, PIM or compensating review),
  joiner/mover/leaver lifecycle, guest and service-principal
  inventories, and quarterly access reviews — all proven with
  reports, not impressions. Use when baselining a tenant,
  auditing MFA coverage, or preparing identity evidence for a
  risk assessment. Companion to bacchetta curriculum Module 06.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Entra ID & Identity Baseline — Module 06

## Purpose

In a cloud-only organisation, identity is the perimeter: every
other control eventually asks Entra "who is this and should
they?" This skill makes that evaluation trustworthy and proves it
with exports and reports. The checklist artefact is
`templates/entra-baseline-checklist.md`.

## Licence reality first

Verify the tenant's actual SKUs before designing: Conditional
Access needs **Entra ID P1** (in Microsoft 365 Business
Premium/E3/E5); risk-based policies and PIM need **P2**. Write
every licence gap into the risk register with either a budget ask
or named compensating controls — a gap recorded is governance; a
gap discovered by an auditor is a finding.

## The baseline policy set

Roll out in **report-only mode**, watch a week of sign-in logs,
then enforce. Security Defaults and CA are alternatives — if CA
is in use, Security Defaults must be off, and the tenant must
never sit in a gap between the two.

| # | Policy | Control | Licence |
|---|---|---|---|
| CA-01 | Block legacy authentication (all users excl. break-glass) | Block — legacy clients bypass MFA | P1 |
| CA-02 | Require MFA — admin roles | MFA, phishing-resistant strength preferred (passkey/FIDO2, CBA) | P1 |
| CA-03 | Require MFA — all users, all cloud apps (excl. break-glass) | MFA | P1 |
| CA-04 | Admin device trust | Compliant or hybrid-joined device for admin roles | P1 + Intune |
| CA-05 | Block unknown/unmanaged device platforms | Block | P1 |
| CA-06 | Sign-in risk | High risk → block or MFA + password change | P2 |
| CA-07 | User risk | High user risk → secure password reset with MFA | P2 |
| CA-08 | Admin portal MFA | MFA for Microsoft admin portals | P1 |

## Break-glass discipline

Two cloud-only `.onmicrosoft.com` emergency-access accounts,
permanent Global Admin, phishing-resistant credentials stored
sealed/offline, **excluded from every CA policy** (a CA
misconfiguration must not be able to lock you out of the tenant),
and **alarmed** — any sign-in pages the IT lead. Test quarterly;
an untested break-glass account is a hope, not a control.

## Privileged access

- Separate admin accounts: daily accounts hold no roles; admin
  accounts do no email or web.
- PIM (P2): eligible-not-active assignments, approval + MFA on
  activation, time-boxed. Without P2: a small permanent-admin
  list reviewed monthly, gap in the register.
- No standing Global Admins beyond break-glass plus one named
  human pair.

## Lifecycle & hygiene (where small orgs actually fail)

- **Joiner/mover/leaver:** creation tied to HR notice; role
  changes re-approved; **leaver disablement same day** —
  terminated-employee access is a recurring OCR settlement theme.
- **Authentication methods:** phishing-resistant for admins,
  Authenticator for all; SMS disabled for admins (SIM-swap).
  Drive the registration campaign report to 100%.
- **Guests:** quarterly inventory; every guest has a sponsor and
  an expiry. Stale vendor guests are a quiet backdoor.
- **Service principals / app registrations:** inventory them; an
  over-privileged app with a never-expiring secret is an admin
  you forgot. Prefer certificates or managed identities; expiry
  alerts on all secrets.
- **Access reviews:** quarterly for groups/roles with ePHI-system
  access; reviewers are the data owners, not IT alone. Output
  filed as SRA evidence.

## Verification, not vibes

- MFA registration report: registered / capable / enforced, per
  user — produce the number.
- Sign-in logs filtered to legacy client apps: must be **zero**
  after CA-01.
- CA policy export (Graph PowerShell) filed quarterly and diffed
  against this baseline.
- Risky users/sign-ins reviewed weekly (P2) or by documented
  compensating manual review.

## Gates

- Legacy-auth sign-ins = 0; MFA registration = 100% of active
  users.
- Break-glass pair exists, is CA-excluded, alarmed, and tested
  within the quarter.
- Permanent Global Admin list is the named minimum; guest and
  service-principal inventories are current within the quarter.
- Licence gaps are register rows, not surprises.
