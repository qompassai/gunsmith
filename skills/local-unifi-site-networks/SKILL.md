---
name: local-unifi-site-networks
description: >-
  Design and run a five-site network on UniFi Dream Machine
  Pro/Pro Max gateways: a non-overlapping subnet plan, zone-based
  firewall segmentation that isolates IoT/guest from clinical
  traffic, per-site IPsec tunnels to Azure, an explicit
  site-to-site decision, and the firmware/configuration
  discipline (staged updates, off-box backups, change log) that
  survives a one-person IT shop. Use when baselining a site,
  planning segmentation or VPN changes, or running the monthly
  firmware window. Companion to bacchetta curriculum Module 08.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Site Networking — UniFi (Five Sites) — Module 08

## Purpose

Each site's UDM Pro/Max is router, firewall, and controller in
one box — and a single point of failure. This skill applies one
identical, documented design at every site so behaviour is
boring, auditable, and recoverable. The checklist artefact is
`templates/unifi-site-checklist.md`.

## Know the platform's ceiling

- Zone-Based Firewall (UniFi Network 9.x, gateway firmware 4.1+)
  groups networks into zones (Internal, External, Gateway, VPN,
  DMZ, Hotspot) with a zone-to-zone policy matrix. **Migrating to
  ZBF is effectively one-way** (reversal = restore a
  pre-migration backup): plan it per site, never click it.
- IDS/IPS with 55,000+ signatures; VPN via Site Magic (SD-WAN
  mesh), IPsec, OpenVPN; remote access via WireGuard, Teleport,
  Identity Endpoint.
- The ceiling, honestly: logging is shallow next to a SIEM
  (export what you can; lean on cloud-side logging); every
  enabled UniFi app (Protect, Access…) expands attack surface —
  **disable every app a site does not use**; mitigate the single
  point of failure with a cold spare or next-day replacement
  plan, off-box config backups, and a UPS.

## Subnet plan (write it once, centrally)

One non-overlapping block per site, same VLAN pattern inside
each (staff / clinical systems / printers+scanners / IoT+building
/ guest / management). Example: HQ 10.51.0.0/16, satellites
10.52–10.55.0.0/16. Overlap is the classic site-to-site VPN
failure; non-overlap is what makes routing boring.

## Zone policy (the segmentation that matters clinically)

- **Staff/clinical** → Azure VPN zone allowed (the ePHI path);
  → Internet allowed; → Guest/IoT denied.
- **Printers/scanners** — reachable from staff; scanners reach
  only the upload path (they feed cloud storage via the app);
  printers initiate nothing outward.
- **IoT/building** (HVAC, TVs, cameras) — Internet-only, **denied
  to all internal zones**. A compromised camera must not see a
  workstation.
- **Guest** — Internet-only, client isolation on,
  bandwidth-limited; never a path to anything internal.
- **Management** — the only zone that can reach device admin
  interfaces; admin via identity-backed UniFi accounts where
  possible, unique local admin as break-glass only, MFA on the
  Ubiquiti account.

Wi-Fi: WPA2/WPA3-Enterprise is the ideal (RADIUS against the
identity tenant via NPS or cloud RADIUS — a budget decision);
minimum is WPA3-personal with a per-site rotated passphrase for
staff, a separate guest SSID on the guest VLAN, and client
isolation on guest/IoT SSIDs. Verify segmentation from a test
device on each SSID — a policy matrix nobody has probed is a
claim, not a control.

## VPN topology

- **To Azure:** one IPsec tunnel per site to the cloud VPN
  gateway — five independent tunnels so a site outage never
  cascades; documented shared crypto profile; **per-site
  pre-shared keys**, rotated annually and on staff change. Route
  only the cloud address space over the tunnel; general internet
  egress stays local with IPS on.
- **Between sites:** decide explicitly. If sites have no business
  need to reach each other (everything lives in the cloud),
  **don't build site-to-site at all** — a flat five-site LAN is
  five times the blast radius. If built (Site Magic is the
  low-effort option), restrict flows by zone policy anyway.
  Record the decision in the network map either way.
- **Remote access:** WireGuard/Identity Endpoint tied to
  identity, never a shared L2TP secret. Remote admin of the
  gateways via the vendor cloud with MFA — and an explicit,
  recorded decision on whether cloud management stays enabled;
  if enabled, MFA + strong password + login alerts are
  non-negotiable.

## Firmware & configuration discipline

- **Staged updates:** monthly window; HQ first, one satellite
  second, the fleet after a soak week. Never auto-update the
  whole fleet the night a version drops; never Early Access
  channels in production.
- **Backups:** scheduled controller backups exported off-box
  (they are effectively a credential — protect them so); a
  restore onto a spare/reset unit tested once a year.
- **Change control lite:** one log line per change (date, site,
  what, why, rollback) — SRA evidence and your future debugging
  aid (`templates/unifi-site-checklist.md` carries the log).
- **Monitoring:** tunnel-down and device-offline alerts to a
  mailbox/phone someone reads; a monthly glance at IPS alerts
  and top blocked categories per site.
- **Physical:** locked room/rack, UPS, console port treated as
  admin access. The sites are clinics — assume public proximity.

## Gates

- Zero subnet overlap across sites and cloud VNets; the plan is
  written down once, centrally.
- Zone matrix implemented identically at all sites and probed
  from a test device.
- Per-site tunnels up and monitored; keys inventoried for
  rotation; the site-to-site decision is recorded.
- Firmware window and off-box backups running; a restore has
  been tested within the year.
