---
name: local-opentoonz-host
description: >-
  Run OpenToonz as a hosted engine for the estate: the host driver of record
  renders on the DISPLAY route by default (driver-managed private Xvfb,
  QT_QPA_PLATFORM=xcb, flock-serialised), with the legacy offscreen route only
  behind an explicit flag. Use when rendering a .tnz scene through the hosted
  route, when a hosted OpenToonz render comes back empty or segfaults, when
  landing a driver change, or when scoping an OpenToonz adaptation item.
  Trigger keywords: OpenToonz host, toonz_driver, tcomposer hosted render,
  offscreen segfault, Xvfb xcb render route, opentoonz adaptation.
origin_lane: qompass
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# OpenToonz Host — the hosted route

SFW tooling (origin_lane: qompass, content_label: sfw). OpenToonz mechanisms
are **hosted, not transplanted** — see §5. Records of record:
`~/workspace/opentoonz-host-followon-20261201/RECORD.md` (attribution) and
`LANDING-RECORD.md` in the same directory (the cure, landed 2026-12-01);
adaptation context in `~/workspace/opentoonz-adaptation-20261201/`
(`INVENTORY.md` ITEM1–17, `HOST-TRIAL-RECORD.md`, `HOST-FIX-RECORD.md`).

## 1. Driver of record

- Primo: `~/.local/share/pax/opentoonz-host-trial-20261201/driver/toonz_driver.py`
  — post-F13 sha256 `761d6d76587f6c727e8a7881ef494fee1b6264a7b37fd1c095ffabe02ac67f65`
  (`ardor-toonz-driver-spec/1` trial minimum; post-cure driver was
  `03cbf3ff…`, preserved on primo as `toonz_driver.py.pre-f13`). Pre-cure driver preserved on
  primo at `~/.local/share/pax/opentoonz-host-cure-20261201/toonz_driver.py.pre-cure`
  (sha256 `9e0802b7…`).
- Byte-identical mirror: `~/workspace/opentoonz-adaptation-20261201/host-trial-driver/toonz_driver.py`.
  After any install, verify the two copies hash-identical.
- Host binary is manifest-pinned and re-hashed by the driver at every
  invocation (Arch `tcomposer` sha256 `b211de0c…`, OpenToonz 1.8.0).
- Driver discipline carried over byte-for-byte from the pre-cure driver:
  argv discipline, destination-must-not-exist pre-flight, binary re-hash,
  census counting. Provenance records `platform` and `display` per render.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-opentoonz-host/SKILL.md (~2283 est. tokens)
- references/SOURCES.md — 1092 bytes
