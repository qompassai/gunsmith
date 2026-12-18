---
name: local-integration-custody
description: >-
  Custody third-party API integrations as standing credentials
  with a blast radius: inventory each integration, answer the
  five custody questions (what connects, what credential, what
  scope, where secrets live, who can revoke and how fast), apply
  business-associate analysis, and run per-integration baselines
  for QuickBooks Online (coarse OAuth scope, refresh-token
  custody), Online Check Writer (dual control over money
  movement), and Expensify (shared partner secret). Use when
  onboarding, auditing, or revoking a SaaS integration.
  Companion to bacchetta curriculum Module 07.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Integration API Custody — Module 07

## Purpose

Every integration is a standing credential with a blast radius.
This skill keeps each one inventoried, scoped, custodied,
monitored, and revocable in minutes. The register artefact is
`templates/integration-register.md`; one row per integration,
reviewed quarterly with the access reviews. **Any integration
nobody can explain gets disconnected until somebody can.**

## The five questions (per integration, filed)

1. **What connects to what?** Name both endpoints and the
   connecting identity; draw it on the SRA data-flow map.
2. **What credential?** OAuth tokens, API key, or — a finding —
   a person's username/password.
3. **What scope?** The narrowest the vendor offers; where the
   scope is coarse, compensating controls go in the register row.
4. **Where do secrets live?** Key Vault — never code, config
   files, spreadsheets, or a mailbox.
5. **Who can revoke, and how fast?** A written revocation runbook
   per integration, tested once live.

BAA analysis per vendor: an integration carrying ePHI — or
client-identifying grant data — makes the vendor a business
associate needing a BAA or equivalent terms. Verify per vendor;
never assume a consumer click-through covers you.

## QuickBooks Online (Intuit)

- OAuth 2.0 authorization-code flow. Access token 1 hour;
  **refresh token 100 days, rotating on use, 5-year cap** — the
  refresh token is a long-lived skeleton key and is the artefact
  to protect.
- The Accounting API is essentially **one coarse scope**
  (`com.intuit.quickbooks.accounting`) — full read/write to the
  company file; there is no read-only accounting scope. The
  Payments scope is separate: never grant it unless the
  integration genuinely processes payments.
- Compensate around the coarse scope: connect via a **dedicated
  QBO user** at the minimum workable role (not the primary admin)
  so QBO's audit log attributes API actions to that identity;
  the connecting function holds the refresh token **only in Key
  Vault** via managed identity; log token use; alert on use from
  unexpected contexts and on re-consent/scope-change events.
- Revocation means all three: disconnect in QBO, revoke at
  Intuit, rotate. Revoking in one place may leave a valid
  refresh token.
- Fleet tooling: the `quickbooks` connector (Intuit's official
  MCP) exposes the data plane and per-tool scope status
  (`status --for-command <tool>`) — use its scope reporting as
  evidence for the register's scope column.

## Online Check Writer (money movement — highest blast radius)

- First establish the facts (the module deliberately asserts
  none): integration shape (API? file exchange? human web app?),
  auth model, IP allow-listing, roles, approval workflows — from
  the vendor's documentation and the contract.
- Regardless of shape: **dual control** — whoever creates a
  payment never releases it; enforced in vendor roles if offered,
  procedurally if not. Dedicated account for any API connection;
  credentials in Key Vault. Positive-pay / bank reconciliation at
  least weekly, agreed with finance, so fraudulent issuance is
  detected in days. **Alert on new payees and amount outliers** —
  new-payee creation is the fraud event, not the check itself.
- Contract review classifies the data (payee names/addresses,
  bank details) and the terms follow.

## Expensify

- The partner API pattern is a **shared secret**
  (`partnerUserID`/`partnerUserSecret`) with broad authority —
  verify the current auth model and whether the actual use is the
  API, a card feed, or a QBO↔Expensify connector (the third is
  another integration to inventory, with its own consent grant).
- The partner secret lives in Key Vault; anyone who has seen it
  is effectively an expense-system admin — rotate on staff
  changes. Prefer scheduled exports to a controlled location over
  always-on API access from multiple systems.
- Expense data is employee PII and may reference client visits:
  include Expensify in the vendor inventory, retention, and
  offboarding — verify SaaS access dies with the identity
  account; SaaS accounts often outlive the IdP account.

## Gates

- Every integration has all five questions answered and filed;
  every secret is in Key Vault; every revocation runbook has one
  live test on record.
- QBO: payments scope absent unless justified in writing;
  dedicated connecting user; refresh token custody proven.
- Money movement: dual control demonstrably live; new-payee
  alerting on; reconciliation cadence agreed with finance.
- BAA/contract status resolved per vendor — "TO VERIFY" older
  than one quarter is an escalation, not a status.
