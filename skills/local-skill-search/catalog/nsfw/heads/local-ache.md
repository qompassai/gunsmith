---
name: local-ache
description: >-
  Operate or develop ache, NTRanch's unified haptics MCP server:
  Lovense local, embedded Buttplug, opt-in Lovense Server API and
  XToys webhook routes, and TCode devices behind one gated tool
  surface of 16 tools. Use when calling ache's tools
  (lovense_status, lovense_arm, lovense_function, lovense_pattern,
  lovense_preset, lovense_stop, ache_devices, ache_program_*,
  ache_score_start, ache_pairing), when configuring the server
  (ACHE_MCP_CONFIG, the 42 TOML options), when building or testing
  it, or whenever its safety contract is in question: master-off by
  default, the pure decide() gate, over-ceiling refusal (never
  clamping), synchronous stop, and the heartbeat watchdog.
  Trigger keywords: ache, haptics MCP, lovense_arm, decide() gate,
  intensity ceiling, over_ceiling, send_stop_strict, Buttplug,
  XToys webhook, TCode, ache.rumble/v1, ache.game/v1, game event
  haptics, character haptic profiles, threshold_stop, ACHE_SERVER,
  ACHE_COMPANION_ASSETS, census a new haptics device, device
  onboarding, Class E marking, XToys bring-up.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Ache — unified haptics, gated

Ache is NTRanch's unified haptics MCP server (repo `NTRanch/ache`,
server name `ache`, Registry name `io.github.NTRanch/ache`): one
stdio MCP server, one gated tool surface, and every output — on
every provider — passing the single pure `decide()` gate before
anything reaches a device. Tagline of record: *More than scratches
your "itch"*. Licensed Apache-2.0.

Providers behind the seam (a provider changes the transport, never
the authority):

- **Lovense local** — the Lovense Standard API **local Game Mode**
  route to the Lovense Remote app (`transport = "real"` with a
  configured `host`/`port`, or `"mock"` fixture toys, the default).
- **Embedded Buttplug** — an in-process Buttplug server (BLE and
  USB-serial managers only; no Intiface instance, no listening
  websocket manager). On by default.
- **Lovense Server API** — the cloud route, relayed through
  Lovense's cloud with a developer token. **Opt-in, off by
  default.**
- **XToys webhook** — toys in a user's XToys session, driven
  through the XToys webhook relay by the reference script in the
  repo's `xtoys/` directory. **Opt-in, off by default.** Devices
  are declared in config (the webhook cannot enumerate) and exist
  only when the script's probe confirms them live.
- **TCode** — multi-axis devices (SR6 / OSR2 / SSR1) over UDP or
  serial, driven as axis frames **through the program engine
  only**. Off by default.

One input direction exists: `ache.rumble/v1` (`[rumble]`, off by
default) — pre-registered external sources stream heavy/light
motor values, and the router turns them into ordinary function
intents that pass the same `decide()` gate at the session tick.
Unregistered sources are refused by name; a source silent for
more than 500 ms decays to zero.

Protocol: modern MCP era only (`2026-07-28`); a legacy
`initialize` is refused with `-32022`. Newline-delimited JSON-RPC
on stdio.

## Safety law — invariants, not guidelines

These are structural. Do not operate ache casually around them,
do not look for a way past them, and never present one as
optional:

1. **Master off by default.** A fresh server is disarmed. Output
   is possible only after the explicit `lovense_arm` call — never
   as a side effect of connecting, discovering, pairing, loading
   a program, or a previous session. Arming itself starts no
   output, and refuses without a configured target.
2. **One pure `decide()` gate.** Every output on every provider
   passes through `decide()` in `mcp/src/decide.rs` exactly once.
   It is pure (no I/O, no clock), validates and plans the intent,
   and constructs the wire body itself — providers execute only
   gate-approved plans and never see a raw intent. **A deny is
   final**: no tool schema carries an override parameter, and a
   denied intent is never retried in altered form on the user's
   behalf.
3. **Over-ceiling is REFUSED, never clamped.** Any requested
   strength above the configured `intensity_ceiling` (default
   20, unified 0..=20 scale) is refused outright with
   `over_ceiling` and nothing is sent — a function strength, and
   every value inside a pattern (one over-ceiling value refuses
   the whole pattern). Inside the ceiling, a target's own
   narrower range still clamps (Lovense Pump and Depth top out at
   3; a device's reported range), and every allow reports the
   effective values actually sent. Nothing is silently changed.
4. **Synchronous stop.** `lovense_stop` (and
   `ache_program_stop` for a running program) zeroes every device
   on every provider *before the call answers*, via
   `send_stop_strict`, and latches the master off — recovery is
   always a fresh explicit arm. Stop is callable in any state —
   disarmed, unconfigured, mid-pattern — and is never gated.
   `lovense_disarm` has the same synchronous-zero semantics.
5. **Heartbeat watchdog.** While output is active, every tool
   call is a heartbeat. Silence past `watchdog_secs` (default
   5 s, configurable 1..=60) zeroes output on every provider and
   latches the master off; a poller checks every 200 ms, so the
   watchdog fires even if no further request ever arrives. When
   you run output, keep calling tools inside the window — or
   expect a trip, by design.
6. **No resume.** A watchdog trip, a session drop, and shutdown
   each zero output and latch off. A reconnect resumes nothing.
7. **Bounded durations only.** Tool-surface durations run 1..=3600 s; the gate's own unit is milliseconds (1..=3_600_000 ms), and a game `pulse` may shape its duration in milliseconds (`duration_ms`). Zero — indefinite output — does not exist at any surface.
   Indefinite output does not exist in this server, on any
   provider; no tool can emit the wire's `timeSec: 0`.
8. **Capabilities bind.** Devices report capabilities as data
   (each with its maximum on the unified scale, or `null` when
   reported but unmapped). Asking a device for a feature it does
   not offer — or a Lovense preset aimed at a Buttplug device —
   is a typed `capability_unsupported` refusal, never a silent
   no-op. A capability outside the gate's vocabulary (an
   electrical modality above all) is carried unmapped and refused
   by name; it is never folded into a motor modality.
9. **No credentials in config, ever.** Config names
   password-store *paths* only; values are loaded from the store
   at runtime, in memory only. A literal credential key in the
   config is an unknown key and refuses the whole config. A
   locked or missing store degrades to a typed
   `secret_unavailable` result — never a panic, never a retry
   loop.
10. **Android is the same server.** The Android companion runs
    the identical server in-process (the `embedded` session in
    `mcp/src/lib.rs`), and its in-app **Arm / Disarm** calls the
    same `lovense_arm` / `lovense_disarm` with the same
    synchronous stop. There is no weaker mobile path.

**The one honest weakening — XToys stop.** On the XToys route the
zero crosses a third-party cloud rel
<!-- head truncated at 6000 body chars — the full text is one step deeper -->

## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-ache/SKILL.md (~7723 est. tokens)
