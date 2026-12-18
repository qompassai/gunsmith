---
name: local-slipway
description: >-
  Operate slipway, the deterministic release MCP for the Owner's
  own Android apps: 15 tools in class order — read
  (slipway_status, toolchain, inspect, verify, release_check,
  certify, bundle_check), execute (build, install, device_open,
  device_verify, device_close, drive_app), consequential (sign,
  release) gated by the signed-authority chain, every action on
  the slipway.receipt log. Use when building, verifying, signing,
  or preparing a release of an estate Android app, or checking
  certification verdicts. Trigger keywords: slipway, release
  MCP, slipway_sign, slipway_release, certify, not_certified,
  receipt log, signed-authority.
origin_lane: qompass
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Slipway — release build/install/sign/bundle/certify

Source of record: primo `~/.GH/Qompass/slipway` (main
`b624da15`, verified 2026-12-02). Census: SERVERS.md §slipway.
**Version drift on record:** the tree's Cargo/`server.json`
read **0.2.0** (dev register) while SERVERS.md records 1.0.0
landed + published (18/0 at cut, main `0932abc` at that time).
Name the surface for every version claim; do not float the
1.0.0 production number onto the dev-register tree.

## Posture

- **Own apps only, nothing else.** Slipway never sees
  reference artifacts: the methodology firewall keeps fathom
  (which censuses) and slipway (which ships) separate; the
  study document is the only bridge (workflow SB-1).
- **Class order is the safety shape.** Read-class tools land
  and gate first; execute-class runs builds/devices;
  consequential-class (`slipway_sign`, `slipway_release`) is
  gated by the signed-authority chain from its first day.
- **Every action appends to the `slipway.receipt` log.** A
  release claim without its receipt lines is unverified.
- **No build is authorized by program documents alone** —
  stages run on the Owner's word. Store submission stays a
  human act; the release bundle is the deliverable.
- Launch is config-gated: `slipway --config <path>`, ≥1
  project required.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-slipway/SKILL.md (~752 est. tokens)
