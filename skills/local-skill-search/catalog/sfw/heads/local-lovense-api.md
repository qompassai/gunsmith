---
name: local-lovense-api
description: >-
  The Lovense API contract for Strobe (the HYPNOSYNC mod / the original
  Strobe product): the published API families and which one Strobe uses,
  the Game Mode LAN transport behind the plugin's Lovense bridge, pattern
  design, toy discovery, ports-as-config, and the full contract tables in
  references/API-REFERENCE.md. Use when building, reviewing, or debugging
  any Lovense integration for Strobe, or for any question about what the
  Lovense APIs can and cannot do.
---

# Lovense API for Strobe

Use when building, reviewing, or debugging any Lovense integration for
Strobe (the HYPNOSYNC mod / the original Strobe product) — the real
transport behind the plugin's Lovense bridge, pattern design, toy
discovery, or any question about what the Lovense APIs can and cannot do.

Full contract tables, payload examples, and error codes live in
`references/API-REFERENCE.md` (distilled from the official docs via
Azoth's S1 research report, primo `~/strobe-research/s1-lovense-api.md`,
accessed 2026-10-18, plus the platform-API page read 2026-10-19).
Read the reference before writing transport code.

## The surfaces — pick the right one

Lovense publishes several unrelated API families. Strobe uses exactly one.

1. **Standard API — Game Mode (local). STROBE'S PRIMARY ROUTE.**
   The user enables Discover → Game Mode → "Enable LAN" in Lovense
   Remote and types the shown local IP into the game. The game POSTs
   commands directly to the Remote app on the LAN. No Lovense server in
   the path; the docs state no developer token for this route (they also
   never explicitly say "no token" — treat tokenlessness as observed,
   not guaranteed). Ports are user-facing configuration, NEVER
   hard-coded defaults you trust: HTTP 20010 / HTTPS 30010 are current,
   but Lovense has moved them before (34567 era) and staff have said
   they will move again. Ports are config (C2's bridge config already
   carries them).
2. **Standard API — LAN route via QR + callback.** A developer server
   gets a QR code from Lovense (`POST api.lovense-api.com/api/lan/getQrCode`,
   needs the developer token); the user scans it in Remote; Remote then
   POSTs its real connection info (domain, httpPort/httpsPort/wsPort,
   toys, utoken) to your Callback URL, after which commands go direct
   over the LAN (PC Remote: domain `127-0-0-1.lovense.club`, httpsPort
   30010). This is how you DISCOVER ports instead of assuming them.
   NOT adopted for Strobe yet — adopting it means developer-token
   custody + a callback listener; that decision is Pax's, with the Owner.
3. **Standard API — server route. REJECTED for Strobe.** Commands relay
   through `api.lovense-api.com/api/lan/v2/command` with the developer
   token + user uid. Extra internet round trip (latency), token custody,
   and Position/PatternV2 are not even documented on this route.
   Recorded as rejected in the Strobe brief; do not re-propose without
   new evidence.
4. **App Gallery platform API (`/docs/remote/...`). NOT STROBE'S
   SURFACE.** This family — including the App Info page
   (`appGallery.getAppInfoManager()`) — is a client-side JavaScript API
   for web apps hosted INSIDE Lovense Remote's App Gallery. Strobe is a
   BepInEx plugin in a Unity game; nothing in this family applies. It is
   recorded here so nobody re-investigates it: App Info / AppBaseInfo,
   Toy / Toy Info / Command / Feedback Mode, Device (Accelerometer,
   Screen Orientation, Shake, Vibrate), File System / Save Image, and
   Open API (User Authorization, Client API, Server API) are all
   App-Gallery-environment APIs, not HTTP endpoints a game can call.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-lovense-api/SKILL.md (~1964 est. tokens)
- references/API-REFERENCE.md — 7125 bytes
