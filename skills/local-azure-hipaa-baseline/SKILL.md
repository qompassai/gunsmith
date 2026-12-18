---
name: local-azure-hipaa-baseline
description: >-
  Verify an Azure tenant against the HIPAA baseline, service by
  service: BAA in-scope verification, Azure SQL (Serverless), Blob
  Storage, Functions (Flex Consumption), VPN Gateway, Key Vault,
  resource-group governance with Azure Policy and Defender for
  Cloud, and the web front end (App Service / Static Web Apps).
  Use when baselining a tenant, preparing SRA evidence, reviewing
  a new Azure service before it touches ePHI, or running the
  monthly monitoring report. Companion to bacchetta curriculum
  Module 05.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Azure Platform Baseline — Module 05

## Purpose

Microsoft's BAA covers the *service*; the *configuration* is the
organisation's — nearly every cloud healthcare breach is a
configuration story. This skill verifies the configuration,
service by service, and files the evidence. The checklist artefact
is `templates/azure-baseline-checklist.md`.

## First: BAA scope

The BAA is incorporated by reference in the Microsoft Product
Terms / Data Protection Addendum and applies **only to services
Microsoft lists as in-scope** (Service Trust Portal, Azure
Compliance Offerings appendices). Preview features, free tiers,
and some marketplace items are out of scope. Discipline: before
any new service or feature touches ePHI, check the current
in-scope list and **file the dated check**
(`templates/baa-inscope-verification.md`).

## Per-service verification

- **SQL Database (Serverless).** TDE on; decide Microsoft-managed
  vs customer-managed keys. **Public network access disabled**,
  private endpoint only, no broad firewall ranges (the
  `0.0.0.0–255.255.255.255` "allow Azure services" rule is the
  classic finding). Entra authentication with Entra admin set;
  SQL logins inventoried and minimised. Auditing to Log
  Analytics; Defender for SQL alerts on. PITR retention set;
  geo-redundancy decision documented; **a restore has been
  tested**. TLS 1.2 minimum. Note auto-pause behaviour as an
  availability input to the SRA.
- **Blob Storage (treat every container as ePHI until classified
  otherwise).** Account-level `allowBlobPublicAccess = false`;
  containers private; SAS only short-lived and narrowly scoped.
  Private endpoints; firewall default-deny. Soft delete +
  versioning + point-in-time restore on. Diagnostic logging of
  read/write/delete; alert on anonymous or unusual-volume reads.
  Lifecycle/retention aligned to records policy; legal hold where
  grant rules require.
- **Functions (Flex Consumption).** VNet integration on; backends
  reached via private endpoints. **Managed identity for every
  Azure call** — no connection strings or storage keys in app
  settings; secrets via Key Vault references. HTTP triggers never
  `anonymous` for data-bearing functions. Application Insights
  logging **scrubbed of PHI** (logs are the classic accidental
  ePHI store — verify no request bodies are logged). Deployment
  from CI with reviewed code; local publishing rights restricted.
  Hunt orphaned pilot function apps still holding live
  credentials.
- **VPN Gateway.** IKEv2 with strong crypto; route-based SKU
  sized for the site count. Point-to-site (if any): Entra
  authentication integrated with Conditional Access, not shared
  certificates alone. Diagnostics to Log Analytics; **tunnel-down
  alerting** (a dead tunnel at a clinic is an availability
  incident). Topology documented in the SRA network map.
- **Key Vault.** RBAC mode, not legacy access policies;
  least-privilege assignments; no human standing access to
  production secrets beyond named admins. Soft delete **and purge
  protection** on. Private endpoint; public access disabled.
  Logging of every secret/key operation; alert on `SecretGet` by
  unusual principals. Rotation policy documented; expiry alerts
  on. One vault per environment — never dev+prod together.
- **Resource groups / management plane.** Naming and tagging
  standard including `data-classification` and `owner` tags (this
  is the SRA inventory backbone — Resource Graph queries). Azure
  Policy assignments that *deny* the misconfigurations above
  (public blob access, missing private endpoints, missing TDE);
  Defender for Cloud regulatory-compliance dashboard (HIPAA
  initiative) as the continuous evidence feed. Management locks
  on production; no standing Owner/Contributor beyond named
  admins; PIM where licensed. Cost alerts per group — a runaway
  bill is also an anomaly signal.
- **Web front end.** First establish what the resource actually
  is (App Service vs Static Web App — baselines differ). App
  Service: HTTPS-only, TLS 1.2+, managed identity to backends,
  VNet integration + private endpoints, FTPS disabled, logs
  shipped off-box, deployment slots with reviewed promotion.
  Static Web Apps: Entra auth configured, backend via linked
  Functions under the Functions baseline, **no secrets in
  front-end code** (anything shipped to a browser is public).

## Monitoring spine

One Log Analytics workspace; Defender for Cloud enabled on SQL,
Storage, Functions/App Service, Key Vault; alerts routed to a
mailbox someone reads; a monthly one-page report (secure-score
trend, top alerts, policy violations) to leadership — filed as
Module 01 calendar evidence and SRA "maintain" input.

## Gates

- Every in-use service has a dated BAA in-scope verification on
  file.
- No storage account permits public blob access; no SQL server is
  publicly reachable; no data-bearing function trigger is
  anonymous; no production secret sits outside Key Vault.
- A restore test is witnessed and filed at least annually.
- Every checklist failure becomes a risk register row with an
  owner and a date — a checklist that only records passes is not
  evidence.
